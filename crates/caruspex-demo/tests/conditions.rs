//! The built-in cars with one fault each: the codes, the freeze frame and the
//! measured values tell the same story.

use caruspex_demo::pack::builtin_checked;
use caruspex_demo::{DemoClock, DemoOptions, DemoTransport};
use caruspex_link::Transport;

struct Car {
    adapter: DemoTransport,
    clock: DemoClock,
}

impl Car {
    fn new(id: &str, at: f64) -> Car {
        let clock = DemoClock::new(at);
        let mut options = DemoOptions::with_clock(&clock);
        options.pack = Some(builtin_checked(id).expect(id).expect(id));
        options.transmission_ecu = false;
        let mut car = Car {
            adapter: DemoTransport::new(options),
            clock,
        };
        assert_eq!(car.adapter.pack_error(), None);
        for command in ["ATZ", "ATE0", "ATS0", "ATSP6"] {
            car.send(command);
        }
        car
    }

    fn send(&mut self, command: &str) -> String {
        self.adapter.write(format!("{command}\r").as_bytes());
        String::from_utf8_lossy(&self.adapter.read(0))
            .trim_end_matches('>')
            .trim()
            .to_string()
    }

    /// The first two data bytes of a mode 01 value.
    fn raw(&mut self, pid: &str) -> (f64, f64) {
        let reply = self.send(&format!("01{pid}"));
        let data = reply
            .strip_prefix(&format!("41{pid}"))
            .unwrap_or_else(|| panic!("{pid}: {reply}"));
        let byte = |i: usize| {
            data.get(i..i + 2)
                .map_or(0.0, |h| f64::from(u8::from_str_radix(h, 16).expect("hex")))
        };
        (byte(0), byte(2))
    }

    fn trims(&mut self) -> f64 {
        (self.raw("06").0 + self.raw("07").0) * 0.78125 - 200.0
    }

    fn volts(&mut self) -> f64 {
        let (a, b) = self.raw("42");
        (a * 256.0 + b) / 1000.0
    }

    /// What the adapter measures at the socket.
    fn socket(&mut self) -> f64 {
        let reply = self.send("ATRV");
        reply.trim_end_matches('V').parse().expect("volts")
    }
}

/// Warm and standing at a traffic light in the second round.
const WARM_IDLE: f64 = 5.0 + 1310.0;
/// Warm on the motorway.
const MOTORWAY: f64 = 5.0 + 45.0 + 600.0;

#[test]
fn every_car_stores_the_code_of_its_fault() {
    for (id, reply) in [
        ("demo-car-healthy", "4300"),
        ("demo-car-vacuum-leak", "43010171"),
        ("demo-car-misfire", "43010303"),
        ("demo-car-worn-catalyst", "43010420"),
        ("demo-car-weak-battery", "43010562"),
        ("demo-car-stuck-thermostat", "43010128"),
    ] {
        let mut car = Car::new(id, WARM_IDLE);
        assert!(
            car.send("03").starts_with(reply),
            "{id}: {}",
            car.send("03")
        );
        let lamp = car.raw("01").0;
        assert_eq!(lamp, if id == "demo-car-healthy" { 0.0 } else { 129.0 });
        if id != "demo-car-healthy" {
            let frozen = car.send("020200");
            assert!(frozen.contains(&reply[4..]), "{id}: {frozen}");
            // Cleared, it comes back on the next drive.
            car.send("04");
            assert!(car.send("03").starts_with("4300"), "{id}");
            car.clock.advance(1600.0);
            assert!(car.send("03").starts_with(reply), "{id}");
        }
    }
}

#[test]
fn the_measured_values_fit_the_code() {
    let mut leak = Car::new("demo-car-vacuum-leak", WARM_IDLE);
    let mut healthy = Car::new("demo-car-healthy", WARM_IDLE);
    assert!(leak.trims() > 15.0);
    assert!(healthy.trims().abs() < 6.0);
    leak.clock.set(MOTORWAY);
    assert!(leak.trims() < 9.0);

    let mut stuck = Car::new("demo-car-stuck-thermostat", MOTORWAY);
    healthy.clock.set(MOTORWAY);
    assert!(stuck.raw("05").0 - 40.0 < 80.0);
    assert!(healthy.raw("05").0 - 40.0 > 84.0);

    // While the starter turns.
    let mut weak = Car::new("demo-car-weak-battery", 4.3);
    healthy.clock.set(4.3);
    assert!(weak.volts() < 9.0);
    assert!(healthy.volts() > 9.6);
}

#[test]
fn the_new_values_agree_with_the_old_ones() {
    let mut car = Car::new("demo-car", MOTORWAY);
    // Fuel by mass (9D) and by volume (5E).
    let (a, b) = car.raw("9D");
    let grams = (a * 256.0 + b) * 0.02;
    let (a, b) = car.raw("5E");
    let litres = (a * 256.0 + b) * 0.05;
    assert!((grams * 3600.0 / 745.0 - litres).abs() < 0.2);
    // Both coolant sensors: engine and radiator outlet.
    let reply = car.send("0167");
    assert!(reply.starts_with("416703"), "{reply}");
    // More than nothing in the exhaust.
    let (a, b) = car.raw("9E");
    assert!((a * 256.0 + b) * 0.2 > 20.0);
}

/// The lowest voltage of the battery test: 12 s, one reading every 40 ms.
fn battery_test(car: &mut Car) -> f64 {
    let mut lowest = f64::MAX;
    for _ in 0..300 {
        car.clock.advance(0.04);
        lowest = lowest.min(car.socket());
    }
    lowest
}

#[test]
fn the_battery_test_catches_a_start() {
    let mut healthy = Car::new("demo-car-healthy", MOTORWAY);
    // The gauge of the page and the steps before read more slowly.
    for _ in 0..40 {
        healthy.clock.advance(0.2);
        assert!(healthy.socket() > 13.0);
    }
    let dip = battery_test(&mut healthy);
    assert!((9.6..11.0).contains(&dip), "{dip}");
    assert!(healthy.socket() > 13.0);

    // The next step measures the running engine, and the test can be repeated.
    for _ in 0..30 {
        healthy.clock.advance(0.2);
        assert!(healthy.socket() > 13.0);
    }
    assert!(battery_test(&mut healthy) < 11.0);

    let mut weak = Car::new("demo-car-weak-battery", MOTORWAY);
    assert!(battery_test(&mut weak) < 8.5);

    // Anyone who reads other values as well is not testing the battery.
    healthy.send("010C");
    for _ in 0..100 {
        healthy.clock.advance(0.04);
        healthy.send("010C");
        assert!(healthy.socket() > 13.0);
    }
}

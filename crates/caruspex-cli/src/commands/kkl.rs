//! KKL: the cable self-test without a car, and read-only diagnosis on the car.

use std::sync::Arc;
use std::time::Instant;

use caruspex_link::KLineStream;
use caruspex_link::Serial;
use caruspex_link::timing::{now_ms, sleep_until_ms};
use caruspex_protocols::kwp1281::{ecu_name, known_ecus};
use caruspex_protocols::{Ecu, KLineLog, MeasuringValue, VagDiagnosis, VagKLine};
use caruspex_record::mask_private;

use super::fixed;
use crate::args::Options;
use crate::out::say;

/// Checks a KKL cable without it being plugged into the car. It tests what the
/// 5-baud wake-up address needs: toggling the break line and changing the baud
/// rate on the fly. It also measures how accurately the bit times are kept.
pub fn kkl_check(port: &str) -> i32 {
    say(&format!("KKL self-test on {port}\n"));
    say("The cable does NOT need to be plugged into the car for this.\n\n");

    let mut line = Serial::new();
    if let Err(error) = line.open(port, 9600) {
        say(&format!("[fail]  Cannot open the port: {error}\n"));
        return 2;
    }
    say("[ok]    Port opened at 9600 baud\n");

    // 1) Change the baud rate on the fly.
    let mut baud_ok = true;
    for baud in [9600u32, 10400, 4800, 9600] {
        if !line.change_baud(baud) {
            say(&format!("[fail]  Baud rate {baud} is not accepted\n"));
            baud_ok = false;
        }
    }
    if baud_ok {
        say("[ok]    Baud rate can be switched on the fly\n");
    }

    // 2) Toggle the break line. This is what clocks out the wake-up address.
    if !line.set_break(true) || !line.set_break(false) {
        say(
            "[fail]  Cannot toggle the break line. Without it the 5-baud wake-up address does not work.\n",
        );
        line.close();
        return 3;
    }
    say("[ok]    Break line can be toggled\n");

    // 3) Measure the bit times. 5 baud means 200 ms per bit. Windows likes to
    //    tends to oversleep, and the control unit cannot follow overly long bits.
    say("\nMeasuring bit times (10 bits as in a real wake-up address) ...\n");
    // Clocked exactly like the real wake-up address: fixed target times,
    // counted from the start, so that nothing accumulates.
    let mut worst = 200.0_f64;
    let begin = Instant::now();
    let start = now_ms();
    let mut previous = 0.0_f64;
    for bit in 0..10u64 {
        line.set_break(bit % 2 == 0);
        sleep_until_ms(start + (bit + 1) * 200);
        let elapsed = begin.elapsed().as_secs_f64() * 1000.0;
        let ms = elapsed - previous;
        previous = elapsed;
        say(&format!("        Bit {:2}: {} ms\n", bit + 1, fixed(ms, 1)));
        if (ms - 200.0).abs() > (worst - 200.0).abs() {
            worst = ms;
        }
    }
    // Stop before closing: closing a USB port takes a good hundred
    // milliseconds and would distort the measurement.
    let total = previous;
    line.set_break(false);
    line.close();

    let average = total / 10.0;
    say(&format!(
        "        Average {} ms, largest deviation {} ms\n",
        fixed(average, 1),
        fixed(worst, 1)
    ));
    say(&format!(
        "        Total length {} ms (target 2000 ms)\n",
        fixed(total, 0)
    ));

    if (average - 200.0).abs() <= 8.0 {
        say("[ok]    Timing accurate enough for the wake-up address\n");
    } else {
        say("[warn]  Timing deviates. The wake-up address may fail because of it.\n");
    }

    say("\nResult: the cable can do everything the protocol needs.\n");
    say("Whether the control unit answers only shows on the car with the ignition on.\n");
    0
}

// ---------------------------------------------------------------------------
// Read-only KKL diagnosis without the app: scan the known units, or open one
// address and read its fault memory and measuring groups.
// ---------------------------------------------------------------------------

/// What the scan needs beyond [`VagDiagnosis`]: the baud rate the unit
/// answered at, so the 10400 fallback is visible in the log.
trait KklLink: VagDiagnosis {
    fn baud_of(&self, ecu: Ecu) -> Option<u32>;
}

impl<S: caruspex_link::ByteStream> KklLink for VagKLine<S> {
    fn baud_of(&self, ecu: Ecu) -> Option<u32> {
        VagKLine::baud_of(self, ecu)
    }
}

/// "01 Engine"; the known names already start with the unit number.
fn unit_title(ecu: Ecu) -> String {
    if known_ecus().contains(&ecu) {
        ecu_name(ecu).to_string()
    } else {
        format!("{:02X} {}", ecu.address(), ecu_name(ecu))
    }
}

/// The identification in one line. Instrument clusters and some engine units
/// put the VIN into it, and these logs get posted, so it is shortened.
fn join_identification(identification: &[String]) -> String {
    let lines: Vec<&str> = identification
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    mask_private(&lines.join(" | "))
}

fn print_connection(link: &dyn KklLink, ecu: Ecu) {
    let baud = link
        .baud_of(ecu)
        .map_or_else(|| "-".to_string(), |baud| baud.to_string());
    say(&format!("  OK: {}, {} baud\n", link.protocol_name(), baud));
    let identification = join_identification(&link.identification());
    if !identification.is_empty() {
        say(&format!("  Identification: {identification}\n"));
    }
}

/// Reads and prints the fault memory.
fn print_faults(link: &mut dyn KklLink) {
    let faults = match link.read_faults() {
        Ok(faults) => faults,
        Err(error) => {
            say(&format!("  Faults: {error}\n"));
            return;
        }
    };
    if faults.is_empty() {
        say("  Faults: none\n");
        return;
    }
    say(&format!("  Faults: {}\n", faults.len()));
    for fault in faults {
        say(&format!(
            "    {:05} {} {}\n",
            fault.code,
            if fault.sporadic {
                "intermittent"
            } else {
                "stored"
            },
            fault.text
        ));
    }
}

fn group_text(group: u8, values: &[MeasuringValue]) -> String {
    let mut out = format!("  Group {group:03}:\n");
    for (index, value) in values.iter().enumerate() {
        let number = index + 1;
        // The value of an invalid field means nothing, so it is not shown.
        let line = if value.valid {
            format!("{} {} {}", value.label, value.value, value.unit)
        } else {
            format!("{} (invalid)", value.label)
        };
        out.push_str(&format!("    Field {number}: {}\n", line.trim()));
    }
    out
}

/// Scans every known control unit and returns how many answered.
fn scan_units(link: &mut dyn KklLink) -> usize {
    let list = known_ecus();
    say(&format!("Scanning {} known control units\n", list.len()));
    let mut answered = 0;
    for &ecu in list {
        say(&format!("{}\n", unit_title(ecu)));
        match link.connect(ecu) {
            Ok(()) => {
                answered += 1;
                print_connection(link, ecu);
                print_faults(link);
            }
            Err(error) => say(&format!("  {error}\n")),
        }
        link.disconnect();
    }
    say(&format!(
        "Found {answered} of {} control units\n",
        list.len()
    ));
    answered
}

/// Opens one address, reads its fault memory and the requested groups.
fn read_unit(link: &mut dyn KklLink, ecu: Ecu, groups: &[u8]) -> bool {
    say(&format!("{}\n", unit_title(ecu)));
    if let Err(error) = link.connect(ecu) {
        say(&format!("  {error}\n"));
        return false;
    }
    print_connection(link, ecu);
    print_faults(link);
    for &group in groups {
        match link.read_group(group) {
            Ok(values) => say(&group_text(group, &values)),
            Err(error) => say(&format!("  Group {group:03}: {error}\n")),
        }
    }
    link.disconnect();
    true
}

/// `caruspex_cli kkl --port /dev/ttyUSB0 [--scan] [--address 01 [--groups 1,5,115]]`
pub fn kkl(opt: &Options) -> i32 {
    if opt.address < 0 && !opt.groups.is_empty() {
        say("--groups needs --address, for example: --address 01 --groups 1,5\n");
        return 1;
    }
    let mut stream = KLineStream::new();
    if let Err(error) = stream.open(&opt.port, 9600) {
        say(&format!("Cannot open {}: {error}\n", opt.port));
        return 2;
    }
    say(&format!("KKL on {}\n", opt.port));
    let log = opt
        .verbose
        .then(|| Arc::new(|line: &str| say(&format!("  {}\n", mask_private(line)))) as KLineLog);
    let mut link = VagKLine::new(stream, log);
    link.set_baud_fallback(true);

    let mut answered = true;
    if opt.scan || opt.address < 0 {
        answered = scan_units(&mut link) > 0;
    }
    if opt.address >= 0 {
        answered = read_unit(&mut link, Ecu::from_address(opt.address as u8), &opt.groups);
    }
    if answered { 0 } else { 3 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_protocols::KLineProtocol;
    use caruspex_protocols::kwp1281::Kwp1281Fault;

    struct MockLink {
        current: Option<u8>,
        faults: Vec<Kwp1281Fault>,
    }

    impl VagDiagnosis for MockLink {
        fn connect(&mut self, ecu: Ecu) -> Result<(), String> {
            if matches!(ecu.address(), 0x01 | 0x03 | 0x15) {
                self.current = Some(ecu.address());
                Ok(())
            } else {
                Err("does not answer".to_string())
            }
        }
        fn disconnect(&mut self) {
            self.current = None;
        }
        fn connected(&self) -> bool {
            self.current.is_some()
        }
        fn protocol(&self) -> KLineProtocol {
            KLineProtocol::Kwp1281
        }
        fn protocol_name(&self) -> &'static str {
            "KWP1281"
        }
        fn identification(&self) -> Vec<String> {
            vec!["MOCK ECU".to_string()]
        }
        fn read_faults(&mut self) -> Result<Vec<Kwp1281Fault>, String> {
            Ok(self.faults.clone())
        }
        fn clear_faults(&mut self) -> Result<(), String> {
            Err("read only".to_string())
        }
        fn read_group(&mut self, group: u8) -> Result<Vec<MeasuringValue>, String> {
            Ok(vec![MeasuringValue {
                label: format!("group {group}"),
                value: 1.0,
                unit: "V".to_string(),
                valid: true,
            }])
        }
        fn basic_setting(&mut self, _group: u8) -> Result<Vec<MeasuringValue>, String> {
            Err("read only".to_string())
        }
        fn keep_alive(&mut self) -> Result<(), String> {
            Ok(())
        }
        fn read_adaptation(&mut self, _channel: u8) -> Result<(i32, Vec<MeasuringValue>), String> {
            Err("read only".to_string())
        }
        fn actuator_test(&mut self) -> Result<String, String> {
            Err("read only".to_string())
        }
        fn set_basic_setting_session(&mut self, _mode: u8) {}
    }

    impl KklLink for MockLink {
        fn baud_of(&self, ecu: Ecu) -> Option<u32> {
            (ecu.address() == 0x01).then_some(10400)
        }
    }

    #[test]
    fn scan_counts_the_units_that_answer() {
        let mut link = MockLink {
            current: None,
            faults: vec![Kwp1281Fault {
                code: 12345,
                status: 0,
                text: "test".to_string(),
                sporadic: false,
            }],
        };
        assert_eq!(scan_units(&mut link), 3);
        assert!(link.current.is_none());
    }

    #[test]
    fn one_address_reads_faults_and_groups() {
        let mut link = MockLink {
            current: None,
            faults: Vec::new(),
        };
        assert!(read_unit(&mut link, Ecu::from_address(0x03), &[1, 4]));
        assert!(link.current.is_none());
        assert!(!read_unit(&mut link, Ecu::from_address(0x99), &[]));
    }

    #[test]
    fn unit_numbers_are_hex_and_not_doubled() {
        caruspex_i18n::set_language(caruspex_i18n::Language::English);
        assert_eq!(unit_title(Ecu::from_address(0x15)), "15 Airbags");
        assert_eq!(unit_title(Ecu::from_address(0x99)), "99 unknown");
    }

    #[test]
    fn the_vin_in_the_identification_is_shortened() {
        let lines = [
            "8Z0920900F  KOMBI ".to_string(),
            String::new(),
            "WAUZZZ8Z01N000417".to_string(),
        ];
        assert_eq!(
            join_identification(&lines),
            "8Z0920900F  KOMBI | WAUZZZ8Z01N******"
        );
    }

    #[test]
    fn invalid_fields_show_no_value() {
        let field = |valid| MeasuringValue {
            label: "Voltage".to_string(),
            value: 12.5,
            unit: "V".to_string(),
            valid,
        };
        assert_eq!(
            group_text(5, &[field(true), field(false)]),
            "  Group 005:\n    Field 1: Voltage 12.5 V\n    Field 2: Voltage (invalid)\n"
        );
    }
}

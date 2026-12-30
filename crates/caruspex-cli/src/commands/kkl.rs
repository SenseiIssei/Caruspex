//! KKL: the cable self-test without a car, and read-only diagnosis on the car.

use std::sync::Arc;
use std::time::Instant;

use caruspex_link::kline_timed::BIT_LIMIT_US;
use caruspex_link::timing::{now_ms, sleep_until_ms};
use caruspex_link::{KLineStream, LogFn, Serial};
use caruspex_net::{CanLink, ElmCanLink, StnKLine, Tp20, open_can_interface};
use caruspex_protocols::kwp1281::{ecu_name, known_ecus};
use caruspex_protocols::{
    Ecu, KLineLog, MeasuringValue, VagDiagnosis, VagKLine, VagTp20, second_round_baud,
};
use caruspex_record::mask_private;

use super::fixed;
use crate::args::Options;
use crate::out::say;
use crate::{find_baud, make_transport, open_serial};

/// Checks a KKL cable without it being plugged into the car. It tests what the
/// 5-baud wake-up address needs: toggling the break line and changing the baud
/// rate on the fly. It also measures how accurately the bit times are kept.
pub(crate) fn kkl_check(port: &str) -> i32 {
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

    // One late edge does not show in the average.
    let steady =
        (average - 200.0).abs() <= 8.0 && (worst - 200.0).abs() * 1000.0 <= BIT_LIMIT_US as f64;
    if steady {
        say("[ok]    Timing accurate enough for the wake-up address\n");
    } else {
        say("[warn]  Timing deviates. The wake-up address may fail because of it.\n");
    }

    let (result, code) = check_result(baud_ok, steady);
    say(&format!("\nResult: {result}\n"));
    say("Whether the control unit answers only shows on the car with the ignition on.\n");
    code
}

/// What the self-test says at the end, and its exit code.
fn check_result(baud_ok: bool, steady: bool) -> (&'static str, i32) {
    if !baud_ok {
        (
            "the cable does not take every baud rate the protocol needs.",
            3,
        )
    } else if !steady {
        (
            "the cable works, but the bit times are uneven. Close other programs and run the test again.",
            0,
        )
    } else {
        ("the cable can do everything the protocol needs.", 0)
    }
}

// ---------------------------------------------------------------------------
// Read-only diagnosis of VAG units without the app, over a KKL cable or over
// TP 2.0 on CAN: scan the known units, or open one address and read its fault
// memory and measuring groups.
// ---------------------------------------------------------------------------

/// What the scan needs beyond [`VagDiagnosis`]: the baud rate the unit
/// answered at, so the 10400 fallback is visible in the log. CAN has none.
trait KklLink: VagDiagnosis {
    fn baud_of(&self, ecu: Ecu) -> Option<u32>;
}

impl<S: caruspex_link::ByteStream> KklLink for VagKLine<S> {
    fn baud_of(&self, ecu: Ecu) -> Option<u32> {
        VagKLine::baud_of(self, ecu)
    }
}

impl<L: caruspex_link::MessageLink> KklLink for VagTp20<L> {
    fn baud_of(&self, _ecu: Ecu) -> Option<u32> {
        None
    }
}

/// "01 Engine"; the known names already start with the unit number.
fn unit_title(ecu: Ecu) -> String {
    if ecu_name(ecu).starts_with(|c: char| c.is_ascii_digit()) {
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
        .map_or_else(String::new, |baud| format!(", {baud} baud"));
    say(&format!("  OK: {}{baud}\n", link.protocol_name()));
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
            "    {} {} {}\n",
            fault.full_code(),
            if fault.sporadic {
                "intermittent"
            } else {
                "stored"
            },
            fault.text
        ));
    }
}

/// A measuring value with at most three decimals and no zeros at the end;
/// 2.5418791208791207 g/s says no more than 2.542 (issue 69).
fn short_value(value: f64) -> String {
    let text = fixed(value, 3);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    let text = if text == "-0" { "0" } else { text };
    text.to_string()
}

fn group_text(group: u8, values: &[MeasuringValue]) -> String {
    let mut out = format!("  Group {group:03}:\n");
    for (index, value) in values.iter().enumerate() {
        let number = index + 1;
        // The value of an invalid field means nothing, so it is not shown.
        let line = if value.valid {
            format!(
                "{} {} {}",
                value.label,
                short_value(value.value),
                value.unit
            )
        } else {
            format!("{} (invalid)", value.label)
        };
        out.push_str(&format!("    Field {number}: {}\n", line.trim()));
    }
    out
}

/// Wakes `ecu`, prints what it says and signs off; true if it answered.
fn scan_unit(link: &mut dyn KklLink, ecu: Ecu) -> bool {
    let answered = match link.connect(ecu) {
        Ok(()) => {
            print_connection(link, ecu);
            print_faults(link);
            true
        }
        Err(error) => {
            say(&format!("  {error}\n"));
            false
        }
    };
    link.disconnect();
    answered
}

/// Scans the control units of `list` and returns how many answered.
fn scan_units(link: &mut dyn KklLink, list: &[Ecu]) -> usize {
    say(&format!("Scanning {} known control units\n", list.len()));
    let mut answered = 0;
    let mut silent = Vec::new();
    for &ecu in list {
        say(&format!("{}\n", unit_title(ecu)));
        if scan_unit(link, ecu) {
            answered += 1;
        } else if let Some(baud) = second_round_baud(ecu) {
            silent.push((ecu, baud));
        }
        if link.lost() {
            break;
        }
    }
    // Only when the car answered at all: with the ignition off or a wrong
    // cable a second round would only cost time. By now the unit has
    // rested while the others were asked.
    if answered > 0 && !link.lost() {
        for (ecu, baud) in silent {
            if !link.try_first_at(ecu, baud) {
                continue;
            }
            say(&format!("{}, again at {baud} baud\n", unit_title(ecu)));
            if scan_unit(link, ecu) {
                answered += 1;
            }
            if link.lost() {
                break;
            }
        }
    }
    say(&format!(
        "Found {answered} of {} control units\n",
        list.len()
    ));
    if link.lost() {
        say("The connection to the adapter is gone, so not every unit was asked.\n");
    }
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

/// What --scan, --address and --groups ask for; the exit code.
fn run_units(link: &mut dyn KklLink, opt: &Options, list: &[Ecu]) -> i32 {
    let mut answered = true;
    if opt.scan || opt.address < 0 {
        answered = scan_units(link, list) > 0 && !link.lost();
    }
    if opt.address >= 0 {
        answered = read_unit(link, Ecu::from_address(opt.address as u8), &opt.groups);
    }
    if answered { 0 } else { 3 }
}

fn groups_without_address(opt: &Options) -> bool {
    let missing = opt.address < 0 && !opt.groups.is_empty();
    if missing {
        say("--groups needs --address, for example: --address 01 --groups 1,5\n");
    }
    missing
}

fn verbose_log(opt: &Options) -> Option<KLineLog> {
    opt.verbose
        .then(|| Arc::new(crate::out::verbose_log(opt.include_vin, false)) as KLineLog)
}

/// `caruspex_cli kkl --port /dev/ttyUSB0 [--scan] [--address 01 [--groups 1,5,115]]`
pub(crate) fn kkl(opt: &Options) -> i32 {
    if groups_without_address(opt) {
        return 1;
    }
    let mut stream = KLineStream::new();
    if let Err(error) = stream.open(&opt.port, 9600) {
        say(&format!("Cannot open {}: {error}\n", opt.port));
        return 2;
    }
    say(&format!("KKL on {}\n", opt.port));
    let mut link = VagKLine::new(stream, verbose_log(opt));
    link.set_baud_fallback(true);
    run_units(&mut link, opt, known_ecus())
}

/// `caruspex_cli kline --port COM3 [--scan] [--address 17]`: the same units
/// through an OBDLink.
pub(crate) fn kline(opt: &Options) -> i32 {
    if groups_without_address(opt) {
        return 1;
    }
    let baud = if opt.tcp.is_empty() && !opt.baud_given {
        find_baud(&opt.port).unwrap_or(opt.baud)
    } else {
        opt.baud
    };
    let log = verbose_log(opt).map(|log| Box::new(move |m: &str| log(m)) as LogFn);
    let line = make_transport(&opt.tcp, &opt.port, baud).and_then(|port| StnKLine::open(port, log));
    let line = match line {
        Ok(line) => line,
        Err(error) => {
            say(&format!("Connection failed: {error}\n"));
            return 2;
        }
    };
    let mut link = VagKLine::new(line, verbose_log(opt));
    link.set_baud_fallback(true);
    run_units(&mut link, opt, known_ecus())
}

/// The CAN interface of `--can`, else the ELM327 or STN adapter of `--port`
/// or `--tcp` in raw mode.
fn open_tp20_link(opt: &Options, log: Option<LogFn>) -> Result<Box<dyn CanLink>, String> {
    if !opt.can_spec.is_empty() {
        let interface = open_can_interface(&opt.can_spec, &open_serial)?;
        return Ok(Box::new(interface.shared_link()));
    }
    let baud = if opt.tcp.is_empty() && !opt.baud_given {
        find_baud(&opt.port).unwrap_or(opt.baud)
    } else {
        opt.baud
    };
    let port = make_transport(&opt.tcp, &opt.port, baud)?;
    Ok(Box::new(ElmCanLink::open(port, log)?))
}

/// `caruspex_cli tp20 --port /dev/ttyUSB0 [--scan] [--address 19 [--groups 1,2]]`
pub(crate) fn tp20(opt: &Options) -> i32 {
    if groups_without_address(opt) {
        return 1;
    }
    // The lines of the adapter and the frames, next to the ones of KWP2000.
    let frame_log = || verbose_log(opt).map(|log| Box::new(move |m: &str| log(m)) as LogFn);
    let link = match open_tp20_link(opt, frame_log()) {
        Ok(link) => link,
        Err(error) => {
            say(&format!("Connection failed: {error}\n"));
            return 2;
        }
    };
    say(&format!("TP 2.0 on {}\n", link.name()));
    let mut tp20 = Tp20::new(link);
    if let Some(log) = frame_log() {
        tp20.set_log(log);
    }
    let mut link = VagTp20::new(tp20, verbose_log(opt));
    // The gateway is there on every car with TP 2.0, so it comes first.
    let list: Vec<Ecu> = std::iter::once(Ecu::Gateway)
        .chain(known_ecus().iter().copied())
        .collect();
    run_units(&mut link, opt, &list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use caruspex_protocols::KLineProtocol;
    use caruspex_protocols::kwp1281::Kwp1281Fault;

    #[test]
    fn a_cable_that_failed_a_part_is_not_called_good() {
        let good = "can do everything";
        assert!(check_result(true, true).0.contains(good));
        assert_eq!(check_result(true, true).1, 0);
        assert!(!check_result(true, false).0.contains(good));
        for steady in [true, false] {
            let (text, code) = check_result(false, steady);
            assert!(!text.contains(good));
            assert_eq!(code, 3);
        }
    }

    struct MockLink {
        current: Option<u8>,
        faults: Vec<Kwp1281Fault>,
        /// The units fitted.
        present: Vec<u8>,
        /// Fitted, but silent at the first wake-up (issue 133).
        deaf_once: Vec<u8>,
        /// Every wake-up, in order.
        tries: Vec<u8>,
        /// The units asked for a second try, with the baud rate.
        retried: Vec<(u8, u32)>,
        /// The cable comes off after so many wake-ups.
        cable_off: Option<usize>,
    }

    impl MockLink {
        fn new(faults: Vec<Kwp1281Fault>) -> Self {
            Self {
                current: None,
                faults,
                present: vec![0x01, 0x03, 0x08, 0x15],
                deaf_once: Vec::new(),
                tries: Vec::new(),
                retried: Vec::new(),
                cable_off: None,
            }
        }
    }

    impl VagDiagnosis for MockLink {
        fn lost(&mut self) -> bool {
            self.cable_off.is_some_and(|n| self.tries.len() >= n)
        }
        fn connect(&mut self, ecu: Ecu) -> Result<(), String> {
            let address = ecu.address();
            self.tries.push(address);
            let deaf = self.tries.iter().filter(|&&a| a == address).count() == 1
                && self.deaf_once.contains(&address);
            if self.present.contains(&address) && !deaf {
                self.current = Some(address);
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
        fn read_adaptation(&mut self, _channel: u8) -> Result<i32, String> {
            Err("read only".to_string())
        }
        fn actuator_test(&mut self) -> Result<String, String> {
            Err("read only".to_string())
        }
        fn try_first_at(&mut self, ecu: Ecu, baud: u32) -> bool {
            self.retried.push((ecu.address(), baud));
            true
        }
    }

    impl KklLink for MockLink {
        fn baud_of(&self, ecu: Ecu) -> Option<u32> {
            (ecu.address() == 0x01).then_some(10400)
        }
    }

    #[test]
    fn scan_counts_the_units_that_answer() {
        let mut link = MockLink::new(vec![Kwp1281Fault {
            code: 12345,
            status: 0,
            detail: 0,
            text: "test".to_string(),
            sporadic: false,
        }]);
        assert_eq!(scan_units(&mut link, known_ecus()), 4);
        assert!(link.current.is_none());
        // Every unit once, no second round: nobody was silent who is there.
        assert_eq!(link.tries.len(), known_ecus().len());
        assert!(link.retried.is_empty());
    }

    #[test]
    fn a_scan_ends_when_the_cable_comes_off() {
        let mut link = MockLink::new(Vec::new());
        link.deaf_once = vec![0x03];
        link.cable_off = Some(5);
        scan_units(&mut link, known_ecus());
        assert_eq!(link.tries.len(), 5);
        assert!(link.retried.is_empty());

        // In the second round as well: one of the three is asked, then stop.
        let mut link = MockLink::new(Vec::new());
        link.deaf_once = vec![0x01, 0x03, 0x08];
        link.cable_off = Some(known_ecus().len() + 1);
        scan_units(&mut link, known_ecus());
        assert_eq!(link.tries.len(), known_ecus().len() + 1);
    }

    /// Issues 133 and 69: engine, ABS and Climatronic silent at the first
    /// wake-up, found in the second round after the others, each at the baud
    /// rate it is known to talk at.
    #[test]
    fn engine_abs_and_climatronic_get_a_second_try_at_the_end() {
        let mut link = MockLink::new(Vec::new());
        link.deaf_once = vec![0x01, 0x03, 0x08];
        assert_eq!(scan_units(&mut link, known_ecus()), 4);
        assert_eq!(link.retried, [(0x01, 10400), (0x03, 10400), (0x08, 4800)]);
        assert_eq!(link.tries.len(), known_ecus().len() + 3);
        assert_eq!(link.tries[known_ecus().len()..], [0x01, 0x03, 0x08]);
    }

    /// A unit that is not fitted costs one wake-up: the other units get no
    /// second try, and these three only when the car answered at all.
    #[test]
    fn units_that_are_not_fitted_cost_no_extra_wake_up() {
        let mut link = MockLink::new(Vec::new());
        link.present = vec![0x15];
        assert_eq!(scan_units(&mut link, known_ecus()), 1);
        // Only these three, the seven other absent units not.
        assert_eq!(link.retried, [(0x01, 10400), (0x03, 10400), (0x08, 4800)]);
        assert_eq!(link.tries.len(), known_ecus().len() + 3);

        let mut silent_car = MockLink::new(Vec::new());
        silent_car.present.clear();
        assert_eq!(scan_units(&mut silent_car, known_ecus()), 0);
        assert!(silent_car.retried.is_empty());
        assert_eq!(silent_car.tries.len(), known_ecus().len());
    }

    #[test]
    fn one_address_reads_faults_and_groups() {
        let mut link = MockLink::new(Vec::new());
        assert!(read_unit(&mut link, Ecu::from_address(0x03), &[1, 4]));
        assert!(link.current.is_none());
        assert!(!read_unit(&mut link, Ecu::from_address(0x99), &[]));
    }

    #[test]
    fn unit_numbers_are_hex_and_not_doubled() {
        caruspex_i18n::set_language(caruspex_i18n::Language::English);
        assert_eq!(unit_title(Ecu::from_address(0x15)), "15 Airbags");
        assert_eq!(unit_title(Ecu::Gateway), "19 Gateway");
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
            "8Z0920900F  KOMBI | WAUZZZ8Z01*******"
        );
    }

    #[test]
    fn values_are_printed_with_three_decimals_at_most() {
        // Issue 69: the air mass of an A6 C5 at idle.
        assert_eq!(short_value(2.541_879_120_879_120_7), "2.542");
        assert_eq!(short_value(800.0), "800");
        assert_eq!(short_value(0.455), "0.455");
        assert_eq!(short_value(-0.0001), "0");
        assert_eq!(short_value(-12.5), "-12.5");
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

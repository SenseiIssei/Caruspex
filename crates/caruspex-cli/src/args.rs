//! Command line of caruspex_cli, parsed by hand: the syntax and the messages
//! are the ones scripts already rely on.

/// The help text, byte for byte the one of the C++ version.
pub(crate) const USAGE: &str = include_str!("usage.txt");

/// What `std::stoi` accepts: optional white space, a sign, digits (up to the
/// first character that is none); anything else, or a value outside `i32`,
/// is an error.
pub(crate) fn stoi(text: &str) -> Option<i32> {
    let (value, _) = strto(text, 10)?;
    i32::try_from(value).ok()
}

/// `std::stol`-style parse with the number of bytes used. Base 16 accepts a
/// "0x" prefix. `None` if there is no digit at all or the value overflows.
pub(crate) fn strto(text: &str, radix: u32) -> Option<(i64, usize)> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C) {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    if radix == 16
        && i + 2 < bytes.len()
        && bytes[i] == b'0'
        && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X')
        && bytes[i + 2].is_ascii_hexdigit()
    {
        i += 2;
    }
    let first = i;
    let mut value: i64 = 0;
    while i < bytes.len() {
        let Some(d) = (bytes[i] as char).to_digit(radix) else {
            break;
        };
        value = value
            .checked_mul(i64::from(radix))?
            .checked_add(i64::from(d))?;
        i += 1;
    }
    if i == first {
        return None;
    }
    Some((if negative { -value } else { value }, i))
}

#[derive(Debug)]
pub(crate) struct Options {
    pub tcp: String,
    pub port: String,
    pub baud: i32,
    /// --baud was given; otherwise the usual rates are tried.
    pub baud_given: bool,
    pub seconds: i32,
    /// --seconds was given; `report` has a shorter default.
    pub seconds_given: bool,
    pub verbose: bool,
    pub demo: bool,
    pub demo_pack: String,
    pub demo_variants: Vec<String>,
    pub demo_seed: String,
    /// --port was given.
    pub port_given: bool,
    /// The demo clock options (demo_clock.rs).
    pub demo_clock_args: crate::demo_clock::DemoClockArgs,
    pub pack_out: String,
    pub include_vin: bool,
    pub force: bool,
    /// --accept-pack-problems: run a demo pack that has repairable problems,
    /// with the repairs applied.
    pub accept_pack_problems: bool,
    pub json: bool,
    pub fast_timing: bool,
    /// The car must never be asked over CAN.
    pub no_can: bool,
    pub uds_ids: String,
    /// `uds --did E54D,2540`: data identifiers to read (service 22).
    pub dids: String,
    pub record_path: String,
    pub replay_path: String,
    pub enet: String,
    pub can_spec: String,
    pub pack: String,
    pub csv_path: String,
    /// j1939: bit rate in kbit/s, 0 tries 250 and 500.
    pub rate: i32,
    /// j1939: clear the faults after reading them.
    pub clear: bool,
    /// --yes: clear without asking, for scripts.
    pub yes: bool,
    /// `--help` after a command: print the usage text and do nothing else.
    pub help: bool,
    /// kkl: scan all known control units.
    pub scan: bool,
    /// kkl: one control unit, hex address, -1 for none.
    pub address: i32,
    /// kkl: measuring groups to read from `address` (decimal).
    pub groups: Vec<u8>,
    /// report: language code of the report.
    pub lang: String,
    /// log: the values to write, hex numbers of mode 01 or `all`.
    pub pids: String,
    /// log: milliseconds between two lines.
    pub every: i32,
    /// report: the PDF file, log: the CSV file; the one argument without a
    /// dash.
    pub output: String,
}

impl Options {
    /// Reads everything after the command. The error is the complete text to
    /// print (with the usage text where the C++ version prints it).
    pub(crate) fn parse(argv: &[String]) -> Result<Options, String> {
        let mut o = Options {
            tcp: String::new(),
            port: "COM3".to_string(),
            baud: 38400,
            baud_given: false,
            seconds: 15,
            seconds_given: false,
            verbose: false,
            demo: false,
            demo_pack: String::new(),
            demo_variants: Vec::new(),
            demo_seed: String::new(),
            port_given: false,
            demo_clock_args: crate::demo_clock::DemoClockArgs::default(),
            pack_out: String::new(),
            include_vin: false,
            force: false,
            accept_pack_problems: false,
            json: false,
            fast_timing: false,
            no_can: false,
            uds_ids: String::new(),
            dids: String::new(),
            record_path: String::new(),
            replay_path: String::new(),
            enet: String::new(),
            can_spec: String::new(),
            pack: String::new(),
            csv_path: String::new(),
            rate: 0,
            clear: false,
            yes: false,
            scan: false,
            help: false,
            address: -1,
            groups: Vec::new(),
            lang: String::new(),
            pids: String::new(),
            every: 1000,
            output: String::new(),
        };
        let mut i = 2;
        while i < argv.len() {
            let arg = argv[i].as_str();
            let has_value = i + 1 < argv.len();
            let number = |text: &str| -> Result<i32, String> {
                stoi(text).ok_or_else(|| format!("Not a number after {arg}\n"))
            };
            let hex_address = |text: &str| -> Result<i32, String> {
                strto(text, 16)
                    .and_then(|(value, _)| i32::try_from(value).ok())
                    .filter(|value| (0..=255).contains(value))
                    .ok_or_else(|| format!("Not a hex address after {arg}\n"))
            };
            let group_list = |text: &str| -> Result<Vec<u8>, String> {
                text.split(',')
                    .map(|part| {
                        stoi(part.trim())
                            .and_then(|value| u8::try_from(value).ok())
                            .ok_or_else(|| format!("Not a number after {arg}\n"))
                    })
                    .collect()
            };
            match arg {
                "--tcp" if has_value => {
                    i += 1;
                    o.tcp = argv[i].clone();
                }
                "--enet" if has_value => {
                    i += 1;
                    o.enet = argv[i].clone();
                }
                "--can" if has_value => {
                    i += 1;
                    o.can_spec = argv[i].clone();
                }
                "--port" if has_value => {
                    i += 1;
                    o.port = argv[i].clone();
                    o.port_given = true;
                }
                "--baud" if has_value => {
                    i += 1;
                    o.baud = number(&argv[i])?;
                    o.baud_given = true;
                }
                "--seconds" if has_value => {
                    i += 1;
                    o.seconds = number(&argv[i])?;
                    o.seconds_given = true;
                }
                "--ids" if has_value => {
                    i += 1;
                    o.uds_ids = argv[i].clone();
                }
                "--did" if has_value => {
                    i += 1;
                    o.dids = argv[i].clone();
                }
                "--record" if has_value => {
                    i += 1;
                    o.record_path = argv[i].clone();
                }
                "--replay" if has_value => {
                    o.demo_clock_args.replay_count += 1;
                    i += 1;
                    o.replay_path = argv[i].clone();
                }
                "--fast-timing" => o.fast_timing = true,
                "--no-can" => o.no_can = true,
                "--pack" if has_value => {
                    i += 1;
                    o.pack = argv[i].clone();
                }
                "--csv" if has_value => {
                    i += 1;
                    o.csv_path = argv[i].clone();
                }
                "--rate" if has_value => {
                    i += 1;
                    o.rate = number(&argv[i])?;
                }
                "--lang" if has_value => {
                    i += 1;
                    o.lang = argv[i].clone();
                }
                "--pids" if has_value => {
                    i += 1;
                    o.pids = argv[i].clone();
                }
                "--every" if has_value => {
                    i += 1;
                    o.every = number(&argv[i])?;
                }
                "--clear" => o.clear = true,
                "--yes" => o.yes = true,
                "--scan" => o.scan = true,
                "--address" if has_value => {
                    i += 1;
                    o.address = hex_address(&argv[i])?;
                }
                "--groups" if has_value => {
                    i += 1;
                    o.groups = group_list(&argv[i])?;
                }
                "--demo" => {
                    o.demo = true;
                    o.demo_clock_args.demo_count += 1;
                }
                "--demo-clock" => o.demo_clock_args.demo_clock = true,
                "--demo-config" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_config = Some(argv[i].clone());
                }
                "--demo-vehicle" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_vehicle = Some(argv[i].clone());
                    o.demo_clock_args.demo_vehicle_count += 1;
                }
                "--demo-start-date" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_start_date = Some(argv[i].clone());
                }
                "--demo-rate" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_rate = Some(argv[i].clone());
                }
                "--demo-script" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_script = Some(argv[i].clone());
                }
                "--demo-preset" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_preset = Some(argv[i].clone());
                }
                "--demo-sim-latency" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_sim_latency = Some(argv[i].clone());
                }
                "--demo-group-latency" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_group_latency = Some(argv[i].clone());
                }
                "--demo-app-processing" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_app_processing = Some(argv[i].clone());
                }
                "--demo-idle" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_idle = Some(argv[i].clone());
                }
                "--demo-cost-profile" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_cost_profile = Some(argv[i].clone());
                }
                "--demo-record-costs" if has_value => {
                    i += 1;
                    o.demo_clock_args.demo_record_costs = Some(argv[i].clone());
                }
                "--demo-log-scheduling" => o.demo_clock_args.demo_log_scheduling = true,
                "--replay-pacing" if has_value => {
                    i += 1;
                    o.demo_clock_args.replay_pacing = Some(argv[i].clone());
                }
                "--accept-pack-problems" => o.accept_pack_problems = true,
                "--demo-pack" if has_value => {
                    o.demo_clock_args.demo_pack_count += 1;
                    i += 1;
                    o.demo_pack = argv[i].to_string();
                    o.demo = true;
                }
                "--demo-variant" if has_value => {
                    i += 1;
                    o.demo_variants.push(argv[i].to_string());
                }
                "--demo-seed" if has_value => {
                    i += 1;
                    o.demo_seed = argv[i].to_string();
                }
                "-o" | "--out" if has_value => {
                    i += 1;
                    o.pack_out = argv[i].to_string();
                }
                "--include-vin" => o.include_vin = true,
                "--force" => o.force = true,
                "--json" => o.json = true,
                "-v" => o.verbose = true,
                "--help" | "-h" => o.help = true,
                // The output file of `report` and `log`; main refuses it for the
                // other commands with the usual message.
                _ if o.output.is_empty() && !arg.is_empty() && !arg.starts_with('-') => {
                    o.output = arg.to_string();
                }
                _ => return Err(format!("Unknown option: {arg}\n\n{USAGE}")),
            }
            i += 1;
        }
        if o.seconds < 0 {
            o.seconds = 0;
        }
        if o.every < 0 {
            o.every = 0;
        }
        Ok(o)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn stoi_follows_the_c_library() {
        assert_eq!(stoi("12"), Some(12));
        assert_eq!(stoi("  -7x"), Some(-7));
        assert_eq!(stoi("abc"), None);
        assert_eq!(stoi(""), None);
        assert_eq!(stoi("99999999999"), None);
    }

    #[test]
    fn hex_prefix_is_skipped() {
        assert_eq!(strto("0x1F", 16), Some((31, 4)));
        assert_eq!(strto("1F", 16), Some((31, 2)));
        assert_eq!(strto("0", 16), Some((0, 1)));
    }

    #[test]
    fn options_and_defaults() {
        let o = Options::parse(&args(&[
            "cli",
            "read",
            "--demo",
            "--json",
            "--seconds",
            "-3",
        ]))
        .unwrap();
        assert!(o.demo && o.json);
        assert_eq!(o.seconds, 0);
        assert_eq!(o.port, "COM3");
        assert_eq!(o.baud, 38400);
    }

    #[test]
    fn help_works_after_a_command() {
        for word in ["--help", "-h"] {
            assert!(Options::parse(&args(&["cli", "kkl", word])).unwrap().help);
        }
        assert!(
            !Options::parse(&args(&["cli", "kkl", "--scan"]))
                .unwrap()
                .help
        );
    }

    #[test]
    fn kkl_options_are_parsed() {
        let o = Options::parse(&args(&[
            "cli",
            "kkl",
            "--port",
            "/dev/ttyUSB0",
            "--address",
            "0x03",
            "--groups",
            "1,4",
        ]))
        .unwrap();
        assert_eq!(o.port, "/dev/ttyUSB0");
        assert_eq!(o.address, 3);
        assert_eq!(o.groups, [1, 4]);
        assert!(!o.scan);
        let o = Options::parse(&args(&["cli", "kkl", "--scan"])).unwrap();
        assert!(o.scan);
        assert_eq!(o.address, -1);
        let e = Options::parse(&args(&["cli", "kkl", "--address", "0x100"])).unwrap_err();
        assert_eq!(e, "Not a hex address after --address\n");
        let e = Options::parse(&args(&["cli", "kkl", "--groups", "1,x"])).unwrap_err();
        assert_eq!(e, "Not a number after --groups\n");
    }

    #[test]
    fn unknown_option_and_missing_value() {
        let e = Options::parse(&args(&["cli", "read", "--bogus"])).unwrap_err();
        assert!(e.starts_with("Unknown option: --bogus\n\nUsage: caruspex_cli"));
        // An option that needs a value but is last is unknown, as before.
        let e = Options::parse(&args(&["cli", "read", "--tcp"])).unwrap_err();
        assert!(e.starts_with("Unknown option: --tcp\n"));
        let e = Options::parse(&args(&["cli", "read", "--baud", "x"])).unwrap_err();
        assert_eq!(e, "Not a number after --baud\n");
    }

    #[test]
    fn report_takes_a_file_and_a_language() {
        let o = Options::parse(&args(&[
            "cli", "report", "--demo", "out.pdf", "--lang", "de",
        ]))
        .unwrap();
        assert_eq!(o.output, "out.pdf");
        assert_eq!(o.lang, "de");
        assert!(!o.seconds_given);
        // A second file name is an unknown option, as before.
        let e = Options::parse(&args(&["cli", "report", "a.pdf", "b.pdf"])).unwrap_err();
        assert!(e.starts_with("Unknown option: b.pdf\n"));
    }
}

#[cfg(test)]
mod demo_variant_arg_tests {
    use super::*;

    #[test]
    fn parses_demo_variant_flags() {
        let argv = vec![
            "caruspex_cli".to_string(),
            "read".to_string(),
            "--demo-pack".to_string(),
            "tank-sim-random-van".to_string(),
            "--demo-variant".to_string(),
            "low_noise".to_string(),
            "--demo-variant".to_string(),
            "extra".to_string(),
        ];
        let parsed = Options::parse(&argv).expect("parse args");
        assert!(parsed.demo);
        assert_eq!(parsed.demo_pack, "tank-sim-random-van");
        assert_eq!(parsed.demo_variants, vec!["low_noise", "extra"]);
    }

    #[test]
    fn unknown_demo_variant_is_rejected_by_demo_transport() {
        let loaded = caruspex_demo::VehiclePack::load_with("tank-sim-random-van", false)
            .expect("load tank-sim-random-van");
        let ok_opts = caruspex_demo::DemoOptions {
            pack: Some(std::sync::Arc::new(loaded.pack.clone())),
            variants: vec!["low_noise".to_string()],
            seed: Some(caruspex_demo::DemoSeed::Fixed(42)),
            ..Default::default()
        };
        let ok_demo = caruspex_demo::DemoTransport::new(ok_opts);
        assert!(
            ok_demo.pack_error().is_none(),
            "unexpected pack_error: {:?}",
            ok_demo.pack_error()
        );

        let bad_opts = caruspex_demo::DemoOptions {
            pack: Some(std::sync::Arc::new(loaded.pack)),
            variants: vec!["no_such_variant".to_string()],
            seed: Some(caruspex_demo::DemoSeed::Fixed(42)),
            ..Default::default()
        };
        let err = caruspex_demo::DemoTransport::new(bad_opts)
            .pack_error()
            .expect("expected error for unknown variant")
            .to_string();
        assert!(err.contains("no_such_variant"), "unexpected error: {err}");
    }
}

//! Console tool for the core. The actual application is the Tauri app.
//!
//!   caruspex_cli ports
//!   caruspex_cli kklcheck --port COM3
//!   caruspex_cli kkl --port /dev/ttyUSB0 --scan
//!   caruspex_cli kkl --port /dev/ttyUSB0 --address 03 --groups 1,4
//!   caruspex_cli kline --port COM3 --baud 115200 --scan   (the same K-line through an OBDLink)
//!   caruspex_cli tp20 --port /dev/ttyUSB0 --address 19   (VAG TP 2.0 through an ELM327)
//!   caruspex_cli read --tcp 127.0.0.1:35000
//!   caruspex_cli read --port COM5 --baud 38400
//!   caruspex_cli health --demo --json
//!   caruspex_cli log --port COM5 --pids 0C,0D,05 drive.csv   (live values as CSV)
//!   caruspex_cli ecus --tcp 127.0.0.1:35000   (per control unit, all live values)
//!   caruspex_cli uds --demo --ids 760,737      (UDS: identification and faults per ECU)
//!   caruspex_cli read --port COM5 --record car.jsonl   (record the session)
//!   caruspex_cli read --replay car.jsonl               (play it back without a car)
//!   caruspex_cli custom --port COM5 --pack hyundai-kona-niro-ev   (maker values)
//!   caruspex_cli j1939 --can pcan:USB1@250000   (trucks: SAE J1939)
//!   caruspex_cli mcp                    (MCP server for AI programs, docs/mcp.md)
//!
//! `caruspex_cli help` lists every command and option.

#![forbid(unsafe_code)]

mod args;
mod commands;
mod demo_clock;
mod demo_script;
mod j1939;
mod mcp;
mod out;
mod problem_report;
mod report;

use std::sync::Arc;
use std::time::Instant;

use caruspex_i18n::{Language, set_language};
use caruspex_link::elm327::{PROTOCOL_ORDER_CAN_FIRST, PROTOCOL_ORDER_KLINE_FIRST};
use caruspex_link::introduction::adapter_at_this_rate;
use caruspex_link::{AdaptiveTiming, Elm327, SerialTransport, TcpTransport, Transport};
use caruspex_net::{
    can_vendor_channels, discover_doip_at, discover_enet_at, j2534_devices, open_can_interface,
    open_network_car, socket_can_interfaces,
};
use caruspex_record::{
    RecordingMeta, RecordingTransport, ReplayPacing, ReplayTransport, recording_summary,
};

use args::{Options, USAGE, stoi};
use out::{ljust, say, say_err, verbose_log};

fn print_ports() {
    let ports = caruspex_link::enumerate_ports();
    if ports.is_empty() {
        say("No COM port found.\n");
        return;
    }
    for p in &ports {
        say(&format!("  {} {}\n", ljust(&p.device, 8), p.description));
        if p.vid != 0 {
            say(&format!(
                "           USB VID_{:04X} PID_{:04X}\n",
                p.vid, p.pid
            ));
        }
        if !p.chip_guess.is_empty() {
            say(&format!("           Chip: {}\n", p.chip_guess));
        }
    }
}

pub(crate) fn make_transport(
    tcp: &str,
    port: &str,
    baud: i32,
) -> Result<Box<dyn Transport>, String> {
    if !tcp.is_empty() {
        let colon = tcp.find(':');
        let host = &tcp[..colon.unwrap_or(tcp.len())];
        let p = match colon {
            None => 35000,
            Some(c) => stoi(&tcp[c + 1..]).ok_or_else(|| format!("Not a number after {host}:"))?,
        };
        let p = u16::try_from(p).map_err(|_| format!("Invalid port: {p}"))?;
        let mut t = TcpTransport::new();
        t.open(host, p)?;
        return Ok(Box::new(t));
    }
    let mut t = SerialTransport::new();
    t.open(port, baud.max(0) as u32)?;
    Ok(Box::new(t))
}

/// The baud rate the adapter on `device` speaks: the usual rates in the
/// order the app tries them, each asked for its identification (ATI). None
/// when no rate gives a readable answer; the caller then keeps the default,
/// so the error text stays the one users know.
pub(crate) fn find_baud(device: &str) -> Option<i32> {
    for baud in [38400u32, 115200, 9600, 500000] {
        let mut t = SerialTransport::new();
        if t.open(device, baud).is_err() {
            return None;
        }
        if adapter_at_this_rate(&mut t) {
            return Some(baud as i32);
        }
    }
    None
}

pub(crate) fn open_serial(device: &str, baud: u32) -> Result<Box<dyn Transport>, String> {
    let mut t = SerialTransport::new();
    t.open(device, baud)?;
    Ok(Box::new(t))
}

fn command_interfaces() {
    let devices = j2534_devices();
    for d in &devices {
        say(&format!(
            "j2534:{}   {}{}\n",
            d.library,
            d.name,
            if !d.usable {
                "  (32-bit driver, not usable)"
            } else if d.bridged {
                "  (32-bit driver, through caruspex-j2534-bridge)"
            } else {
                ""
            }
        ));
    }
    let vendors = can_vendor_channels();
    for c in &vendors {
        say(&format!("{}   {}\n", c.spec, c.label));
    }
    let sockets = socket_can_interfaces();
    for n in &sockets {
        say(&format!("socketcan:{n}\n"));
    }
    if devices.is_empty() && vendors.is_empty() && sockets.is_empty() {
        say("No CAN interface found. Sticks on a serial port: stick:<port>.\n");
    }
}

/// `host`: one address to ask instead of the whole network, empty for all.
fn command_enet(host: &str) -> i32 {
    let only = if host.is_empty() {
        None
    } else {
        match host.parse::<std::net::Ipv4Addr>() {
            Ok(address) => Some(address),
            Err(_) => {
                say(&format!("Not an IPv4 address: {host}\n"));
                return 1;
            }
        }
    };
    let mut error = String::new();
    let cars = match discover_enet_at(only, 3000) {
        Ok(c) => c,
        Err(e) => {
            error = e;
            Vec::new()
        }
    };
    let entities = match discover_doip_at(only, 3000) {
        Ok(c) => c,
        Err(e) => {
            error = e;
            Vec::new()
        }
    };
    if cars.is_empty() && entities.is_empty() {
        say(&format!(
            "No car answered on the network{}{}.\n",
            if error.is_empty() { "" } else { ": " },
            error
        ));
        return 2;
    }
    for car in &cars {
        say(&format!(
            "ENET  {} VIN {} MAC {}\n",
            ljust(&car.address, 16),
            ljust(if car.vin.is_empty() { "?" } else { &car.vin }, 17),
            car.mac
        ));
    }
    for e in &entities {
        say(&format!(
            "DoIP  {} VIN {} address {:04X}\n",
            ljust(&e.address, 16),
            ljust(if e.vin.is_empty() { "?" } else { &e.vin }, 17),
            e.logical_address.map_or(0xFFFF, u32::from)
        ));
    }
    0
}

/// Asks before the fault memory of a real car is cleared, before anything is
/// opened. On stderr, so that --json stays readable. No answer is a no.
fn clearing_wanted() -> bool {
    say_err(
        "Clear the fault memory of this car? The freeze frames and the readiness go with it,\n\
         read and write down the codes first. [y/N] ",
    );
    let mut answer = String::new();
    let _ = std::io::stdin().read_line(&mut answer);
    matches!(answer.trim().to_lowercase().as_str(), "y" | "yes")
}

fn run(argv: &[String]) -> i32 {
    // The console tool speaks English, including the texts that come from the core.
    set_language(Language::English);

    let command = argv.get(1).cloned().unwrap_or_else(|| "ports".to_string());
    // Its own options, and an output that belongs to the protocol.
    if command == "mcp" {
        return mcp::run(&argv[2..]);
    }
    let opt = match Options::parse(argv) {
        Ok(o) => o,
        Err(text) => {
            say(&text);
            return 1;
        }
    };
    if opt.help {
        say(USAGE);
        return 0;
    }
    if let Err(error) = demo_clock::check_command(&command, &opt) {
        say_err(&format!("{error}\n"));
        return 2;
    }
    let as_json = opt.json;
    // These ways lead over CAN (ENET ends on the car's CAN, too): nothing is
    // opened.
    if opt.no_can
        && (!opt.can_spec.is_empty()
            || !opt.enet.is_empty()
            || ["tp20", "j1939", "enet"].contains(&command.as_str()))
    {
        say("--no-can does not go together with --can, --enet, tp20, j1939 or enet.\n");
        return 1;
    }
    // Only `report` and `log` take a file name and `enet` an address;
    // elsewhere it stays an unknown option.
    if ![
        "report",
        "log",
        "enet",
        "pack-from-recording",
        "read-report",
    ]
    .contains(&command.as_str())
        && !opt.output.is_empty()
    {
        say(&format!("Unknown option: {}\n\n{USAGE}", opt.output));
        return 1;
    }

    let clears = command == "clear" || (command == "j1939" && opt.clear);
    // The demo car and a recording have nothing to lose.
    if clears && !opt.yes && !opt.demo && opt.replay_path.is_empty() && !clearing_wanted() {
        return commands::fail(
            as_json,
            "Nothing was cleared. Answer y, or add --yes in a script.",
            1,
        );
    }

    match command.as_str() {
        "help" | "--help" | "-h" => {
            say(USAGE);
            return 0;
        }
        "version" | "--version" => {
            say(&format!("caruspex_cli {}\n", env!("CARGO_PKG_VERSION")));
            return 0;
        }
        "ports" => {
            print_ports();
            return 0;
        }
        "interfaces" => {
            command_interfaces();
            return 0;
        }
        "enet" => return command_enet(&opt.output),
        "kklcheck" => return commands::kkl_check(&opt.port),
        "kkl" => return commands::kkl(&opt),
        "tp20" => return commands::tp20(&opt),
        "kline" => return commands::kline(&opt),
        "j1939" => return j1939::command(&opt),
        "pack-from-recording" => return pack_from_recording(&opt),
        "read-report" => return read_report(&opt),
        _ => {}
    }
    const KNOWN: [&str; 15] = [
        "read", "clear", "live", "info", "vin", "freeze", "health", "probe", "ecus", "uds",
        "custom", "report", "log", "lifetime", "pids",
    ];
    if !KNOWN.contains(&command.as_str()) {
        say(&format!("Unknown command: {command}\n\n{USAGE}"));
        return 1;
    }

    let mut report_language = Language::English;
    if command == "report" {
        if opt.output.is_empty() {
            return commands::fail(
                as_json,
                "report needs the name of the PDF file, for example: caruspex_cli report --demo report.pdf",
                1,
            );
        }
        match report::report_language(&opt.lang) {
            Ok((language, note)) => {
                if let Some(note) = note {
                    say_err(&format!("{note}\n"));
                }
                report_language = language;
            }
            Err(error) => return commands::fail(as_json, &error, 1),
        }
        // Before connecting: fault kinds, readiness names and the texts of
        // the health check come from the core in this language.
        set_language(report_language);
    }

    // The CSV on the standard output stays free of every other text.
    let csv_only = command == "log" && opt.output.is_empty() || command == "pids" && !as_json;
    let quiet = as_json || csv_only;
    let fail = |message: &str, code: i32| {
        if csv_only {
            say_err(&format!("{message}\n"));
            code
        } else {
            commands::fail(as_json, message, code)
        }
    };
    let mut log_pids = commands::LogPids::Usual;
    if command == "log" {
        match commands::parse_log_pids(&opt.pids) {
            Ok(list) => log_pids = list,
            Err(error) => return fail(&error, 1),
        }
        // Never over an earlier drive; said before the slow connecting.
        if !csv_only && std::path::Path::new(&opt.output).exists() {
            return fail(&format!("{} already exists.", opt.output), 1);
        }
    }

    let mut uds_list = Vec::new();
    if (command == "uds" || command == "custom") && !opt.uds_ids.is_empty() {
        // Without --ids the list is chosen after connecting, by the VIN.
        match commands::parse_uds_ids(&opt.uds_ids) {
            Ok(list) => uds_list = list,
            Err(error) => return commands::fail(as_json, &error, 1),
        }
    }
    let mut dids = Vec::new();
    if !opt.dids.is_empty() {
        if command != "uds" {
            return commands::fail(as_json, "--did belongs to uds", 1);
        }
        match commands::parse_dids(&opt.dids) {
            Ok(list) => dids = list,
            Err(error) => return commands::fail(as_json, &error, 1),
        }
        if uds_list.is_empty() {
            return commands::fail(
                as_json,
                "--did needs --ids with the units to ask, for example --ids b07",
                1,
            );
        }
    }
    let mut custom = None;
    if command == "custom"
        && opt.csv_path.is_empty()
        && let Some(query) = commands::obdb_query(&opt.pack)
    {
        // Only a list, no adapter needed.
        return commands::list_obdb_packs(query, as_json);
    }
    if command == "custom" {
        match commands::load_custom_pids(&opt.pack, &opt.csv_path, opt.demo) {
            Ok((mut pids, title, warnings)) => {
                let left_out = if opt.csv_path.is_empty() {
                    commands::leave_out_alarm_values(&mut pids, &opt.pack, &uds_list)
                } else {
                    Vec::new()
                };
                for line in commands::unclear_references(&pids) {
                    say_err(&format!("{line}\n"));
                }
                custom = Some((pids, title, warnings, left_out));
            }
            Err((error, warnings)) => {
                for w in &warnings {
                    say_err(&format!("{w}\n"));
                }
                return commands::fail(as_json, &error, 1);
            }
        }
    }

    let mut protocol_order = if opt.demo {
        PROTOCOL_ORDER_CAN_FIRST.to_string()
    } else {
        PROTOCOL_ORDER_KLINE_FIRST.to_string()
    };
    if !opt.can_spec.is_empty() {
        protocol_order = "67".to_string();
    }
    // Behind ENET and DoIP it is always CAN 11/500: the front end says OK
    // to every other protocol, and asking them all again costs half a minute
    // when nothing answers OBD.
    if !opt.enet.is_empty() {
        protocol_order = "6".to_string();
    }
    // What the car said about itself on the network.
    let mut network_vin = String::new();
    let demo_clock = match demo_clock::resolve(&opt, false) {
        Ok(c) => c,
        Err(error) => return fail(&error, 2),
    };
    demo_clock::set_cli_clock(demo_clock.as_ref().map(|c| c.clock.clone()));
    let mut simulation = demo_script::CliSimulation::default();
    let has_script = demo_clock.as_ref().is_some_and(|dc| dc.script.is_some());
    let transport: Result<Box<dyn Transport>, String> = if let Some(dc) = &demo_clock {
        match &dc.vehicle {
            demo_clock::CliVehicle::Replay { path } => {
                let replay = ReplayTransport::with_virtual_clock(
                    path,
                    Arc::new(demo_clock::CliReplayClock(dc.clock.clone())),
                    Arc::new(std::sync::atomic::AtomicBool::new(false)),
                );
                if !replay.is_open() {
                    return fail(replay.error(), 2);
                }
                if !quiet {
                    say(&format!("{}\n", recording_summary(&replay.info())));
                }
                protocol_order = replay.protocol_order(&protocol_order);
                if has_script {
                    let shared = caruspex_record::SharedReplayTransport::new(replay);
                    simulation.replay = Some(shared.clone());
                    Ok(Box::new(shared))
                } else {
                    Ok(Box::new(replay))
                }
            }
            vehicle => {
                let mut options = caruspex_demo::DemoOptions {
                    virtual_clock: Some(dc.clock.clone()),
                    ..Default::default()
                };
                match vehicle {
                    demo_clock::CliVehicle::Truck => {
                        options.vehicle = caruspex_demo::DemoVehicle::Truck;
                    }
                    demo_clock::CliVehicle::Pack { pack, seed } => {
                        protocol_order = pack.protocol().number().to_string();
                        options.pack = Some(std::sync::Arc::clone(pack));
                        options.seed = Some(caruspex_demo::DemoSeed::Fixed(*seed));
                    }
                    _ => {}
                }
                if has_script {
                    options.service = simulation.service.clone();
                }
                let demo = caruspex_demo::DemoTransport::new(options);
                if let Some(error) = demo.seed_error() {
                    return fail(error, 2);
                }
                if has_script {
                    let shared = caruspex_demo::SharedDemoTransport::new(demo);
                    simulation.vehicle = Some(shared.clone());
                    Ok(Box::new(shared))
                } else {
                    Ok(Box::new(demo))
                }
            }
        }
    } else if !opt.replay_path.is_empty() {
        let replay = ReplayTransport::new(&opt.replay_path, ReplayPacing::Fast);
        if !replay.is_open() {
            return fail(replay.error(), 2);
        }
        if !quiet {
            say(&format!("{}\n", recording_summary(&replay.info())));
        }
        // The recorded protocol first, so the replay does not have to step
        // through the ones the car never answered on.
        protocol_order = replay.protocol_order(&protocol_order);
        Ok(Box::new(replay))
    } else if opt.demo {
        // Ten minutes after ignition on: the engine is warm and the demo car
        // is out on its drive cycle, so the live values say something.
        let origin = Instant::now();
        let mut options = caruspex_demo::DemoOptions {
            clock: Some(Arc::new(move || 600.0 + origin.elapsed().as_secs_f64())),
            ..Default::default()
        };
        if !opt.demo_pack.is_empty() {
            // A pack with problems is refused unless the user insists with
            // --accept-pack-problems or CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1,
            // and only when every problem has a repair.
            let accept = opt.accept_pack_problems
                || std::env::var("CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS")
                    .is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
            match caruspex_demo::VehiclePack::load_with(&opt.demo_pack, accept) {
                Ok(loaded) => {
                    for problem in &loaded.problems {
                        eprintln!("demo pack repaired: {problem}");
                    }
                    for warning in &loaded.warnings {
                        eprintln!("demo pack warning: {}: {}", warning.path, warning.message);
                    }
                    protocol_order = loaded.pack.protocol().number().to_string();
                    options.pack = Some(std::sync::Arc::new(loaded.pack));
                }
                Err(error) => return fail(&error, 2),
            }
        }
        if !opt.demo_variants.is_empty() {
            options.variants = opt.demo_variants.clone();
        }
        if !opt.demo_seed.is_empty() {
            match caruspex_demo::DemoSeed::parse(&opt.demo_seed) {
                Ok(seed) => options.seed = Some(seed),
                Err(error) => return fail(&error, 2),
            }
        }
        let demo = caruspex_demo::DemoTransport::new(options);
        if let Some(error) = demo.pack_error() {
            return fail(error, 2);
        }
        if demo.pack_chosen()
            && let Some(seed) = demo.resolved_seed()
        {
            eprintln!("demo pack seed {seed}");
        }
        Ok(Box::new(demo))
    } else if !opt.can_spec.is_empty() {
        open_can_interface(&opt.can_spec, &open_serial).map(|t| Box::new(t) as Box<dyn Transport>)
    } else if !opt.enet.is_empty() {
        open_network_car(&opt.enet).map(|car| {
            network_vin = car.vin;
            Box::new(car.transport) as Box<dyn Transport>
        })
    } else {
        let baud = if opt.tcp.is_empty() && !opt.baud_given {
            find_baud(&opt.port).unwrap_or(opt.baud)
        } else {
            opt.baud
        };
        make_transport(&opt.tcp, &opt.port, baud)
    };
    let mut transport = match transport {
        Ok(t) => t,
        Err(error) => return fail(&format!("Connection failed: {error}"), 2),
    };

    let mut recording_path = None;
    if !opt.record_path.is_empty() {
        let wrapped =
            RecordingTransport::new(transport, &opt.record_path, RecordingMeta::default());
        if !wrapped.is_recording() {
            return fail(wrapped.error(), 2);
        }
        recording_path = Some(wrapped.path().to_string());
        transport = wrapped;
    }

    if let Some(dc) = &demo_clock
        && (dc.script.is_some() || dc.record_costs.is_some())
    {
        let retained = if has_script {
            let retained = demo_script::RetainedTransport::new(transport);
            transport = Box::new(retained.clone());
            Some(retained)
        } else {
            None
        };
        demo_script::install(demo_script::CliHarness::new(
            dc.clock.clone(),
            dc.script.clone(),
            simulation,
            retained,
            protocol_order.clone(),
            dc.record_costs.clone(),
        ));
    }

    let mut elm = Elm327::new();
    if let Some(dc) = &demo_clock {
        let clock = dc.clock.clone();
        elm.set_virtual_clock(Arc::new(move || clock.now_ns()));
    }
    elm.set_can_allowed(!opt.no_can);
    if opt.fast_timing {
        elm.set_adaptive_timing(AdaptiveTiming::Aggressive);
    }
    if opt.verbose {
        // With --json or CSV the log goes to stderr so stdout stays parseable.
        elm.set_log(Box::new(verbose_log(opt.include_vin, quiet)));
    }
    if let Err(error) = elm.connect(transport, &protocol_order) {
        let error = match elm.lost_reason() {
            Some(reason) => format!("{error}\n{reason}"),
            None => error,
        };
        return fail(&error, 3);
    }
    if !quiet {
        say(&format!("Adapter    : {}\n", elm.version()));
        if elm.is_stn() {
            say(&format!("STN chip   : {}\n", elm.stn_id()));
        }
        say(&format!("Connection : {}\n", elm.transport_name()));
        say(&format!("Protocol   : {}\n", elm.protocol_text()));
        if elm.adaptive_timing_level() > 0 {
            say(&format!(
                "Timing     : ATAT{}\n",
                elm.adaptive_timing_level()
            ));
        }
        if let Some(path) = &recording_path {
            say(&format!("Recording  : {path}\n"));
        }
        if elm.without_obd() {
            say("Note       : no control unit answers OBD here; uds still reaches the units\n");
        }
        say("\n");
    }

    commands::set_network_vin(&network_vin);
    // Nothing to read over OBD on this car: say so instead of an empty
    // answer, a wrong "no faults" or a long wait for nothing.
    const OBD_ONLY: [&str; 10] = [
        "read", "clear", "live", "log", "pids", "freeze", "ecus", "health", "report", "lifetime",
    ];
    if elm.without_obd() && OBD_ONLY.contains(&command.as_str()) {
        let text = commands::no_obd_text(&command);
        elm.disconnect();
        return fail(&text, 4);
    }

    let result = match command.as_str() {
        "read" => commands::read(&mut elm, as_json),
        "vin" => commands::vin(&mut elm, as_json),
        "freeze" => commands::freeze(&mut elm, as_json),
        "health" => commands::health(&mut elm, as_json, opt.seconds),
        "probe" => commands::probe(&mut elm, as_json),
        "lifetime" => commands::lifetime(&mut elm, as_json),
        "clear" => commands::clear(&mut elm, as_json),
        "live" => commands::live(&mut elm, as_json),
        "log" => {
            let seconds = opt.seconds_given.then_some(opt.seconds);
            let every = std::time::Duration::from_millis(opt.every as u64);
            if csv_only {
                commands::log(&mut elm, &mut std::io::stdout(), &log_pids, seconds, every)
            } else {
                match std::fs::File::create_new(&opt.output) {
                    Ok(mut file) => {
                        say(&format!(
                            "Writing {}, Ctrl+C ends it at any time ...\n",
                            opt.output
                        ));
                        commands::log(&mut elm, &mut file, &log_pids, seconds, every)
                    }
                    Err(error) => fail(&format!("Cannot create {}: {error}", opt.output), 1),
                }
            }
        }
        "pids" => commands::pids(&mut elm, as_json),
        "info" => commands::info(&mut elm, as_json),
        "uds" if !dids.is_empty() => {
            commands::uds_did(&mut elm, &uds_list, &dids, &opt.pack, as_json)
        }
        "uds" => commands::uds(&mut elm, uds_list, as_json, &network_vin),
        "custom" => {
            let (pids, title, warnings, left_out) = custom.unwrap_or_default();
            commands::custom(&mut elm, &pids, &title, &warnings, &left_out, as_json)
        }
        "ecus" => commands::ecus(&mut elm, as_json),
        "report" => {
            // A short live series by default: the report is about the
            // stored state, the series only feeds the health check.
            let seconds = if opt.seconds_given { opt.seconds } else { 5 };
            report::run(&mut elm, &opt.output, seconds, as_json, report_language)
        }
        _ => 0,
    };

    if let Some(reason) = elm.lost_reason() {
        say_err(&format!("{reason}\n"));
    }
    elm.disconnect();
    result
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let code = run(&argv);
    out::flush();
    std::process::exit(code);
}

/// The path a file name stands for: the canonical path, or for a file that
/// does not exist yet, the canonical folder plus the file name.
fn resolved_path(path: &str) -> std::path::PathBuf {
    let p = std::path::Path::new(path);
    if let Ok(c) = std::fs::canonicalize(p) {
        return c;
    }
    let parent = match p.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
        _ => std::path::PathBuf::from("."),
    };
    match (std::fs::canonicalize(&parent), p.file_name()) {
        (Ok(dir), Some(name)) => dir.join(name),
        _ => p.to_path_buf(),
    }
}

/// Writes the pack beside its place and renames it, so a failed write does
/// not leave a half-written pack.
fn write_pack_file(out: &str, json: &str) -> std::io::Result<()> {
    let target = std::path::Path::new(out);
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "pack".to_string());
    let tmp = target.with_file_name(format!(".{name}.tmp-{}", std::process::id()));
    std::fs::write(&tmp, json)?;
    if let Err(error) = std::fs::rename(&tmp, target) {
        // Windows does not rename over an existing file.
        if target.exists() && std::fs::remove_file(target).is_ok() {
            if let Err(error) = std::fs::rename(&tmp, target) {
                let _ = std::fs::remove_file(&tmp);
                return Err(error);
            }
            return Ok(());
        }
        let _ = std::fs::remove_file(&tmp);
        return Err(error);
    }
    Ok(())
}

/// Not over the input, and over another file only with --force.
fn may_write(out: &str, opt: &args::Options, input: &str) -> Result<(), String> {
    if resolved_path(out) == resolved_path(&opt.output) {
        return Err(format!("{out} is {input} is not written over it\n"));
    }
    if std::path::Path::new(out).exists() && !opt.force {
        return Err(format!(
            "{out} exists already; --force replaces it, or -o names another file\n"
        ));
    }
    Ok(())
}

/// The largest text a report is looked for in: an issue has 64 KB.
const LARGEST_TEXT: u64 = 1024 * 1024;

fn read_report(opt: &args::Options) -> i32 {
    use std::io::Read as _;
    if opt.output.is_empty() {
        say("read-report needs the file with the report or with the text of the issue\n");
        return 1;
    }
    let mut bytes = Vec::new();
    let read = std::fs::File::open(&opt.output)
        .and_then(|file| file.take(LARGEST_TEXT).read_to_end(&mut bytes));
    if let Err(error) = read {
        say(&format!("{}: {error}\n", opt.output));
        return 2;
    }
    let Some(report) = problem_report::find(&String::from_utf8_lossy(&bytes)) else {
        say(&format!("{}: no whole problem report in it\n", opt.output));
        return 2;
    };
    if opt.pack_out.is_empty() {
        say(&problem_report::describe(&report));
        return 0;
    }
    let out = &opt.pack_out;
    if let Err(error) = may_write(out, opt, "the report itself; the recording") {
        say(&error);
        return 2;
    }
    let Some((recording, hidden)) = problem_report::recording(&report) else {
        say("The report has no exchange with the adapter\n");
        return 2;
    };
    if let Err(error) = std::fs::write(out, caruspex_record::write_recording(&recording)) {
        say(&format!("{out}: {error}\n"));
        return 2;
    }
    say(&format!(
        "wrote {out}; {hidden} answers are missing, because the report hides them\n"
    ));
    0
}

fn pack_from_recording(opt: &args::Options) -> i32 {
    if opt.output.is_empty() {
        say("pack-from-recording needs a recording file\n");
        return 1;
    }
    let recording = match caruspex_record::load_recording(&opt.output) {
        Ok(recording) => recording,
        Err(error) => {
            say(&format!("{error}\n"));
            return 2;
        }
    };
    let source_text = match std::fs::read(&opt.output) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => {
            say(&format!("{}: {error}\n", opt.output));
            return 2;
        }
    };
    let out = if opt.pack_out.is_empty() {
        format!("{}.pack.json", opt.output)
    } else {
        opt.pack_out.clone()
    };
    if let Err(error) = may_write(&out, opt, "the recording itself; the pack") {
        say(&error);
        return 2;
    }
    let events: Vec<caruspex_demo::pack::DistillEvent> = recording
        .events
        .iter()
        .map(|event| caruspex_demo::pack::DistillEvent {
            t: event.t,
            dir: match event.direction {
                caruspex_record::recording::RecordedDirection::Tx => {
                    caruspex_demo::pack::DistillDir::Tx
                }
                caruspex_record::recording::RecordedDirection::Rx => {
                    caruspex_demo::pack::DistillDir::Rx
                }
                caruspex_record::recording::RecordedDirection::Note => {
                    caruspex_demo::pack::DistillDir::Note
                }
            },
            data: event.data.clone(),
        })
        .collect();
    match caruspex_demo::pack::distill(
        &recording.protocol_id,
        &events,
        caruspex_demo::pack::DistillOptions {
            include_vin: opt.include_vin,
            source_text,
            transport: recording.transport.clone(),
            skipped_lines: recording.skipped_lines,
            truncated: recording.truncated,
        },
    ) {
        Ok((json, summary)) => {
            if let Err(error) = write_pack_file(&out, &json) {
                say(&format!("{out}: {error}\n"));
                return 2;
            }
            say(&format!("{summary}\nwrote {out}\n"));
            0
        }
        Err(error) => {
            say(&format!("{error}\n"));
            2
        }
    }
}

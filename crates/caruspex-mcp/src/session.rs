//! The connection to the car and the tools that use it. All of it lives on
//! one thread, one call after the other.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use caruspex_data::dtc::{brand_family, brand_for_codes};
use caruspex_data::pids::{default_live_pids, find_pid};
use caruspex_link::Elm327;
use caruspex_protocols::obd2::DEFAULT_FREEZE_FRAMES;
use caruspex_protocols::{Fault, LiveValue, Obd2};
use caruspex_vehicles::catalog::{self, CatalogMatch};
use caruspex_vehicles::vin::{VinInfo, decode_vin};
use serde_json::{Map, Value, json};

use crate::Config;
use crate::clean::{Private, file_name, from_car};
use crate::clear::{Pending, uncertain};
use crate::lookup::{self, code_row};
use crate::sources::{
    DEMO, Hardware, RECORDING, RECORDINGS_SHOWN, open_demo, open_recording, recordings,
};
use crate::units::Scan;

/// Fault codes per answer.
pub const CODES: usize = 25;

/// How a tool ended.
#[derive(Debug)]
pub enum Outcome {
    Done(Value),
    /// The tool could not do it; the text says why and what to do.
    Failed(String),
    /// The person has to answer first; `state` belongs to the question.
    Ask {
        message: String,
        schema: Value,
        state: String,
    },
    /// The AI program cannot show a question, and without one this tool does
    /// nothing.
    CannotAsk,
}

/// The answer of the person to an [`Outcome::Ask`].
#[derive(Clone, Debug)]
pub struct Reply {
    pub state: String,
    /// "accept", "decline" or "cancel"
    pub action: String,
    pub content: Value,
}

/// One call with what the program around it can do.
pub struct Call<'a> {
    pub arguments: &'a Map<String, Value>,
    /// The program shows questions to the person.
    pub can_ask: bool,
    pub reply: Option<&'a Reply>,
    /// Tells the program how far the tool is: step, all steps, text.
    pub progress: &'a mut dyn FnMut(usize, usize, &str),
}

impl Call<'_> {
    pub fn text(&self, key: &str) -> &str {
        self.arguments
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
    }
    pub fn yes(&self, key: &str) -> bool {
        self.arguments.get(key) == Some(&Value::Bool(true))
    }
    pub fn number(&self, key: &str) -> Option<usize> {
        let n = self.arguments.get(key)?.as_u64()?;
        usize::try_from(n).ok()
    }
}

/// The car at the other end, as far as its VIN tells.
#[derive(Default)]
pub struct Car {
    pub vin: String,
    pub info: VinInfo,
    pub matched: CatalogMatch,
    pub brand: String,
    /// The brand to look codes up with: another one, or none, for a car that
    /// another maker builds.
    pub code_brand: String,
}

impl Car {
    pub fn from_vin(vin: String) -> Self {
        if vin.is_empty() {
            return Self::default();
        }
        let info = decode_vin(&vin, 0);
        let matched = catalog::match_vin(&info);
        let brand = if matched.brand.is_empty() {
            info.brand.clone()
        } else {
            matched.brand.clone()
        };
        let code_brand = match matched.generation {
            Some(g) => catalog::code_brand(g),
            None => brand_for_codes(&brand, &info.brand_candidates),
        }
        .to_string();
        Self {
            vin,
            info,
            matched,
            brand,
            code_brand,
        }
    }

    /// "Audi A2 (1999 to 2005)", the brand alone, or nothing.
    pub fn name(&self) -> String {
        self.matched
            .generation
            .map_or_else(|| self.brand.clone(), catalog::display_name)
    }

    /// The family of the badge, which decides what can set off the alarm.
    pub fn badge(&self) -> String {
        brand_family(brand_for_codes(
            &self.info.brand,
            &self.info.brand_candidates,
        ))
    }
}

/// An open connection.
pub struct Link {
    pub id: String,
    pub elm: Elm327,
    pub car: Car,
    /// A real car, not the demo car or a recording.
    pub real: bool,
    pub recording: bool,
    pub scan: Option<Scan>,
}

pub struct Session {
    pub config: Config,
    hardware: Box<dyn Hardware>,
    /// Ends a running command of the driver.
    interrupt: Arc<AtomicBool>,
    pub link: Option<Link>,
    pub pending: Option<Pending>,
    /// The open question about the alarm.
    pub alarm: Option<AlarmQuestion>,
    /// When the person last said no to clearing, and to the scan. It belongs
    /// to the server, a new connection does not make it forgotten.
    pub refused_clearing: Option<Instant>,
    pub refused_scan: Option<Instant>,
    /// Backups written so far.
    pub backups: usize,
    /// The command to clear went out and how it ended is not known yet: the
    /// name of the backup.
    pub uncertain: Option<String>,
    /// The answer of this tool says how the clearing ended. `uncertain` still
    /// stays until it goes out: a cancel or the time limit can throw it away.
    pub settled: bool,
    pub private: Private,
}

/// "Is the car unlocked?", asked before a scan that can set off the alarm.
pub struct AlarmQuestion {
    pub state: String,
    pub connection: String,
    pub asked: Instant,
}

impl Session {
    pub fn new(config: Config, hardware: Box<dyn Hardware>, interrupt: Arc<AtomicBool>) -> Self {
        let private = Private::new(config.full_ids);
        Self {
            config,
            hardware,
            interrupt,
            link: None,
            pending: None,
            alarm: None,
            refused_clearing: None,
            refused_scan: None,
            backups: 0,
            uncertain: None,
            settled: false,
            private,
        }
    }

    /// Up when the call was cancelled, took too long, or the server ends.
    pub fn interrupt(&self) -> Arc<AtomicBool> {
        self.interrupt.clone()
    }

    /// Closes the protocol in the adapter and lets go of the port.
    pub fn close(&mut self) {
        if let Some(mut link) = self.link.take() {
            // A raised flag would keep the goodbye to the adapter from being
            // sent.
            let raised = self.interrupt.swap(false, Ordering::Relaxed);
            link.elm.disconnect();
            if raised {
                self.interrupt.store(true, Ordering::Relaxed);
            }
        }
        self.pending = None;
        self.alarm = None;
        self.private = Private::new(self.config.full_ids);
    }

    pub fn run(&mut self, tool: &str, call: &mut Call) -> Outcome {
        let done = match tool {
            "list_adapters" => Ok(self.list_adapters()),
            "connect" => self.connect(call),
            "disconnect" => self.disconnect(call),
            "identify_car" => self.link(call).map(identify),
            "read_fault_codes" => self.obd(call).and_then(|link| read_faults(link, call)),
            "read_live_values" => self.obd(call).and_then(|link| read_live(link, call)),
            "check_readiness" => self.obd(call).and_then(readiness),
            "scan_control_units" => return self.scan(call),
            "get_control_unit" => self.link(call).and_then(|link| {
                let scan = link
                    .scan
                    .as_ref()
                    .ok_or("Nothing was scanned yet. Call scan_control_units first.")?;
                scan.unit(call.text("unit"), call.number("offset").unwrap_or(0))
            }),
            "check_health" => self.health(call),
            "clear_fault_codes" => return self.clear(call),
            _ => Err("There is no such tool.".into()),
        };
        match done {
            Ok(value) => Outcome::Done(value),
            Err(text) => Outcome::Failed(self.with_loss(text)),
        }
    }

    /// Why the person is not asked again right now, if they said no before.
    pub fn rest(&self, refused: Option<Instant>) -> Option<String> {
        let left = self.config.ask_pause.checked_sub(refused?.elapsed())?;
        (left > Duration::ZERO).then(|| {
            format!(
                "The person said no to this a short time ago, so nothing was done and nobody was asked again. If the person wants it after all, it works again in {} minutes.",
                left.as_secs() / 60 + 1
            )
        })
    }

    /// Adds why the way to the adapter is gone, if it is, and closes it.
    pub fn with_loss(&mut self, text: String) -> String {
        let Some(link) = &mut self.link else {
            return text;
        };
        if !link.elm.link_lost() {
            return text;
        }
        let reason = link.elm.lost_reason().unwrap_or_default();
        self.close();
        format!("{text} The connection to the adapter is lost. {reason} Call connect again.")
    }

    fn list_adapters(&mut self) -> Value {
        let row = |id: &str, name: &str, likely: bool| json!({"id": id, "name": from_car(name), "likely": likely});
        let mut list: Vec<Value> = self
            .hardware
            .adapters()
            .iter()
            .map(|a| row(&a.id, &a.name, a.likely))
            .collect();
        let found = list.iter().any(|a| a["likely"] == true);
        list.push(row(DEMO, "Built-in demo car, not a real one", false));
        let known = recordings(&self.config.recordings);
        let hidden = known.len().saturating_sub(RECORDINGS_SHOWN);
        for (name, _) in known.into_iter().take(RECORDINGS_SHOWN) {
            let name = if self.private.full_ids {
                name
            } else {
                file_name(&name)
            };
            list.push(row(
                &format!("{RECORDING}{name}"),
                "Recording of an earlier session",
                false,
            ));
        }
        let mut note = String::new();
        if !found {
            note.push_str("No adapter was recognised. A Bluetooth adapter must be paired in the system first and then appears as a serial port; Bluetooth LE adapters only work in the Caruspex app. A Wi-Fi adapter is not searched, only listed with its address.");
        }
        if hidden > 0 {
            note.push_str(&format!(" {hidden} more recordings are not listed; they open by their name, recording:NAME.jsonl."));
        }
        json!({
            "adapters": list,
            "connected": self.link.is_some(),
            "note": note.trim(),
        })
    }

    fn connect(&mut self, call: &mut Call) -> Result<Value, String> {
        let adapter = call.text("adapter").to_string();
        let no_can = self.config.no_can || call.yes("without_can");
        self.close();
        (call.progress)(0, 3, "Opening the adapter");
        let opened = if adapter == DEMO {
            open_demo()
        } else if let Some(name) = adapter.strip_prefix(RECORDING) {
            open_recording(&self.config.recordings, name)?
        } else {
            self.hardware.open(&adapter, no_can)?
        };
        let recording = adapter.starts_with(RECORDING);
        let real = !recording && adapter != DEMO;

        let mut elm = Elm327::new();
        elm.set_interrupt(self.interrupt.clone());
        elm.set_can_allowed(!no_can);
        (call.progress)(1, 3, "Looking for the car");
        if let Err(error) = elm.connect(opened.transport, &opened.protocol_order) {
            let reason = elm.lost_reason().unwrap_or_default();
            elm.disconnect();
            return Err(format!("{error} {reason}").trim().to_string());
        }
        // On CAN several units may answer; with headers every fault keeps
        // the unit it came from.
        if elm.is_can() {
            elm.set_headers(true);
        }
        (call.progress)(2, 3, "Reading the VIN");
        let mut vin = String::new();
        if !elm.without_obd() {
            vin = Obd2::new(&mut elm).read_vin();
        }
        if vin.is_empty() {
            vin = opened.network_vin;
        }
        if elm.is_can() && real && catalog::vin_never_over_can(&vin) {
            elm.disconnect();
            return Err(format!(
                "{} The connection is closed. Connect again with without_can true.",
                catalog::never_over_can_text()
            ));
        }
        let car = Car::from_vin(vin);
        self.private.set_car(&car.vin, &car.info);
        let link = Link {
            id: random_id(),
            elm,
            car,
            real,
            recording,
            scan: None,
        };
        let note = if link.elm.without_obd() {
            "No unit answers OBD on this connection. scan_control_units still reaches the units."
        } else if link.elm.listen_only() {
            "The car does not answer OBD, only its broadcasts are heard. Most tools will find nothing."
        } else {
            ""
        };
        // A call that was cut off gets no answer, so this is the first chance
        // to say it.
        self.settled = self.uncertain.is_some();
        let note = match &self.uncertain {
            Some(file) => format!("{} {note}", uncertain(file)),
            None => note.to_string(),
        };
        let answer = json!({
            "connection": link.id,
            "source": if link.real { "car" } else if recording { "recording" } else { "demo car, not a real one" },
            "car": link.car.name(),
            "adapter": from_car(link.elm.version()),
            "protocol": from_car(link.elm.protocol_text()),
            "note": note.trim(),
        });
        self.link = Some(link);
        Ok(answer)
    }

    fn disconnect(&mut self, call: &Call) -> Result<Value, String> {
        self.link(call)?;
        self.close();
        Ok(json!({"disconnected": true}))
    }

    /// The open connection, when the call names it.
    pub fn link(&mut self, call: &Call) -> Result<&mut Link, String> {
        match &mut self.link {
            Some(link) if link.id == call.text("connection") => Ok(link),
            _ => Err(
                "This connection does not exist (any more). Call connect and use the id it returns."
                    .into(),
            ),
        }
    }

    /// The same for a tool that needs OBD.
    pub fn obd(&mut self, call: &Call) -> Result<&mut Link, String> {
        let link = self.link(call)?;
        if link.elm.without_obd() {
            return Err("This car does not answer OBD over this connection. Use scan_control_units for the fault codes of every unit.".into());
        }
        Ok(link)
    }
}

/// An id nobody can guess: SipHash with the random keys the system gave the
/// standard library.
pub fn random_id() -> String {
    use std::hash::{BuildHasher, Hasher, RandomState};
    let half = || RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", half(), half())
}

fn identify(link: &mut Link) -> Value {
    let car = &link.car;
    if car.vin.is_empty() {
        return json!({
            "known": false,
            "note": "The car does not report a VIN. Ask the person for brand, model and year, and use find_vehicle.",
        });
    }
    let (info, matched) = (&car.info, &car.matched);
    let year = if matched.year > 0 {
        matched.year
    } else {
        info.model_year
    };
    let mut answer = json!({
        "known": true,
        // Shortened with every other text on the way out (`clean`).
        "vin": car.vin,
        "vin_valid": info.valid,
        "brand": car.brand,
        "maker": info.manufacturer,
        "built_in": info.country,
        "year": (year > 0).then_some(year),
        "year_certain": info.model_year_certain,
        "confidence_percent": matched.confidence,
        "reason": matched.reason,
        "also_possible": matched.alternatives.iter().take(5).map(|g| catalog::display_name(g)).collect::<Vec<_>>(),
        "problems": info.problems,
        "notes": info.notes,
    });
    if let Some(g) = matched.generation {
        answer["catalog"] = lookup::car_row(g, matched.year);
    }
    answer
}

fn fault_row(fault: &Fault, brand: &str) -> Value {
    let mut row = code_row(&fault.code, brand);
    row["state"] = fault.kind.clone().into();
    row["unit"] = fault.ecu.clone().into();
    row
}

fn read_faults(link: &mut Link, call: &mut Call) -> Result<Value, String> {
    let brand = link.car.code_brand.clone();
    let mut obd = Obd2::new(&mut link.elm);
    let status = obd.read_status();
    let faults = obd.read_faults().map_err(|error| {
        format!(
            "The fault memory could not be read, which does not mean there are no faults. {error}"
        )
    })?;
    let offset = call.number("offset").unwrap_or(0);
    let mut frames = Vec::new();
    let mut frames_note = String::new();
    if call.yes("freeze_frames") {
        match obd.read_freeze_frames(DEFAULT_FREEZE_FRAMES) {
            Ok(list) => {
                frames = list
                    .iter()
                    .map(|f| json!({"code": f.dtc, "unit": f.ecu, "values": f.values.iter().map(value_row).collect::<Vec<_>>()}))
                    .collect();
            }
            Err(error) => frames_note = format!("The freeze frames could not be read. {error}"),
        }
    }
    let shown: Vec<Value> = faults
        .iter()
        .skip(offset)
        .take(CODES)
        .map(|f| fault_row(f, &brand))
        .collect();
    Ok(json!({
        "warning_lamp_on": status.valid.then_some(status.mil_on),
        "count": faults.len(),
        "codes": shown,
        "next_offset": (offset + CODES < faults.len()).then_some(offset + CODES),
        "freeze_frames": call.yes("freeze_frames").then_some(frames),
        "freeze_frames_note": frames_note,
    }))
}

fn value_row(v: &LiveValue) -> Value {
    let mut row = json!({"pid": format!("{:02X}", v.pid), "name": v.name});
    if v.text.is_empty() {
        row["value"] = json!((v.value * 100.0).round() / 100.0);
        row["unit"] = v.unit.clone().into();
    } else {
        row["value"] = from_car(&v.text).into();
    }
    if !v.ecu.is_empty() {
        row["from"] = v.ecu.clone().into();
    }
    row
}

fn read_live(link: &mut Link, call: &mut Call) -> Result<Value, String> {
    let mut obd = Obd2::new(&mut link.elm);
    if call.yes("list_available") {
        let list: Vec<Value> = obd
            .supported_pids()
            .iter()
            .filter_map(|&pid| find_pid(pid))
            .map(|spec| json!({"pid": format!("{:02X}", spec.pid), "name": spec.title}))
            .collect();
        return Ok(json!({"available": list}));
    }
    let mut pids = Vec::new();
    for item in call
        .arguments
        .get("pids")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let text = item.as_str().unwrap_or_default().trim();
        let pid = i32::from_str_radix(text, 16)
            .ok()
            .filter(|&pid| pid > 0 && find_pid(pid).is_some())
            .ok_or("Unknown value. pids are two hex digits of mode 01, for example 0C; list_available shows what the car offers.")?;
        pids.push(pid);
    }
    let supported = obd.supported_pids();
    let asked: Vec<i32> = if pids.is_empty() {
        default_live_pids().to_vec()
    } else {
        pids
    };
    let (offered, missing): (Vec<i32>, Vec<i32>) = asked
        .into_iter()
        .partition(|pid| supported.is_empty() || supported.contains(pid));
    let values = obd.read_live_batch(&offered, false);
    if values.is_empty() {
        return Err("The car sent no values. Is the ignition on?".into());
    }
    Ok(json!({
        "values": values.iter().map(value_row).collect::<Vec<_>>(),
        "not_offered_by_the_car": missing.iter().filter_map(|&pid| find_pid(pid)).map(|s| s.title).collect::<Vec<_>>(),
    }))
}

fn readiness(link: &mut Link) -> Result<Value, String> {
    let mut obd = Obd2::new(&mut link.elm);
    let status = obd.read_status();
    if !status.valid {
        return Err("The car did not report its readiness. Is the ignition on?".into());
    }
    // An unsupported value costs a timeout, so only when the car has it.
    let cycle = if obd.supported_pids().contains(&0x41) {
        obd.read_readiness_this_cycle(&status)
    } else {
        Vec::new()
    };
    let tests: Vec<Value> = status
        .readiness
        .iter()
        .map(|r| {
            let drive = cycle.iter().find(|m| m.name == r.name).map(|m| {
                if !m.enabled {
                    "switched off"
                } else if m.complete {
                    "complete"
                } else {
                    "running"
                }
            });
            json!({"test": r.name, "complete": r.ready, "this_drive": drive})
        })
        .collect();
    let open = status.readiness.iter().filter(|r| !r.ready).count();
    Ok(json!({
        "warning_lamp_on": status.mil_on,
        "fault_count": status.fault_count,
        "diesel": status.compression_ignition,
        "tests": tests,
        "incomplete": open,
        "note": if open == 0 { "" } else {
            "Incomplete tests are no defect. The car finishes them while driving; after clearing codes or a flat battery they start again."
        },
    }))
}

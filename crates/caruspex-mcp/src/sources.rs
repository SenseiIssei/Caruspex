//! Where a connection can lead: the adapters of the computer (found and
//! opened by the program around this crate), the demo car and recordings
//! out of released folders.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use caruspex_demo::{DemoOptions, DemoTransport};
use caruspex_link::Transport;
use caruspex_link::elm327::{PROTOCOL_ORDER_CAN_FIRST, PROTOCOL_ORDER_KLINE_FIRST};
use caruspex_record::{ReplayPacing, ReplayTransport};

use crate::clean::file_name;

/// One way to a car, as `list_adapters` shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Adapter {
    /// What `connect` takes, "serial:COM5".
    pub id: String,
    /// "USB-SERIAL CH340 (COM5)"
    pub name: String,
    /// Looks like a diagnostic adapter.
    pub likely: bool,
}

/// A way that is open, before the adapter was asked anything.
pub struct Opened {
    pub transport: Box<dyn Transport>,
    /// The order the driver tries the protocols in.
    pub protocol_order: String,
    /// The VIN the car sent when it was found on the network.
    pub network_vin: String,
}

/// The adapters of this computer.
pub trait Hardware: Send {
    /// Searches now. Only what is in this list (or a Wi-Fi address on the
    /// own network) can be opened.
    fn adapters(&mut self) -> Vec<Adapter>;
    /// Opens one by its id. With `no_can` nothing that ends on a CAN bus.
    fn open(&mut self, id: &str, no_can: bool) -> Result<Opened, String>;
}

/// No adapters at all, for tests.
pub struct NoHardware;

impl Hardware for NoHardware {
    fn adapters(&mut self) -> Vec<Adapter> {
        Vec::new()
    }
    fn open(&mut self, id: &str, _no_can: bool) -> Result<Opened, String> {
        Err(format!("There is no adapter {id}. Call list_adapters."))
    }
}

pub const DEMO: &str = "demo";
pub const RECORDING: &str = "recording:";

/// Recordings listed at most, and the largest one opened: a whole one is
/// held in memory while it plays.
const RECORDINGS_SHOWN: usize = 50;
const RECORDING_BYTES: u64 = 32 << 20;

/// The recordings in the released places. The AI only ever names one of
/// these, no path of its own reaches the file system.
pub fn recordings(released: &[PathBuf]) -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    for place in released {
        let Ok(place) = place.canonicalize() else {
            continue;
        };
        let files: Vec<PathBuf> = if place.is_dir() {
            std::fs::read_dir(&place)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("jsonl"))
                })
                .collect()
        } else {
            vec![place.clone()]
        };
        for file in files {
            // A link inside the folder must not lead out of it.
            let Ok(real) = file.canonicalize() else {
                continue;
            };
            let Some(name) = file.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if real.is_file()
                && real.starts_with(&place)
                && !found.iter().any(|(known, _)| known == name)
            {
                found.push((name.to_string(), real));
            }
        }
    }
    found.sort();
    found.truncate(RECORDINGS_SHOWN);
    found
}

pub fn open_recording(released: &[PathBuf], name: &str) -> Result<Opened, String> {
    let list = recordings(released);
    // A name with a VIN in it was shown shortened and comes back like that.
    let mut fitting = list
        .iter()
        .filter(|(known, _)| known == name || file_name(known) == name);
    let found = fitting.next();
    if fitting.next().is_some() {
        return Err(
            "Several recordings have this shortened name. The person can rename them.".into(),
        );
    }
    let Some((_, path)) = found else {
        return Err(if released.is_empty() {
            "No folder with recordings was released. The person can start the server with --allow-recordings FOLDER.".into()
        } else {
            "There is no such recording in the released folders. Call list_adapters.".into()
        });
    };
    let size = std::fs::metadata(path).map_or(0, |m| m.len());
    if size > RECORDING_BYTES {
        return Err(format!(
            "The recording is too large ({} MB, at most {} MB).",
            size >> 20,
            RECORDING_BYTES >> 20
        ));
    }
    let replay = ReplayTransport::new(&path.to_string_lossy(), ReplayPacing::Fast);
    if !replay.is_open() {
        return Err("The file is not a recording Caruspex can read.".into());
    }
    let protocol_order = replay.protocol_order(PROTOCOL_ORDER_KLINE_FIRST);
    Ok(Opened {
        transport: Box::new(replay),
        protocol_order,
        network_vin: String::new(),
    })
}

/// The demo car ten minutes after ignition on: warm, so that the values say
/// something.
pub fn open_demo() -> Opened {
    let origin = Instant::now();
    Opened {
        transport: Box::new(DemoTransport::new(DemoOptions {
            clock: Some(Arc::new(move || 600.0 + origin.elapsed().as_secs_f64())),
            ..DemoOptions::default()
        })),
        protocol_order: PROTOCOL_ORDER_CAN_FIRST.into(),
        network_vin: String::new(),
    }
}

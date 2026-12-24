//! Clearing fault codes, the one tool that changes something in the car.
//!
//! Two steps. The first reads the codes, saves them and asks the person; it
//! never clears. The second clears, and only when the answer belongs to
//! that question: the right token, once, in time, on the same connection,
//! with the same codes in the memory.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use caruspex_protocols::obd2::DEFAULT_FREEZE_FRAMES;
use caruspex_protocols::{Fault, Obd2};
use serde_json::{Value, json};

use crate::session::{Call, Link, Outcome, Reply, Session, random_id};

/// Codes named in the question; a form is no place for a hundred.
const CODES_SHOWN: usize = 12;

/// A question the person has not answered yet.
pub struct Pending {
    state: String,
    connection: String,
    codes: Vec<String>,
    file: String,
    asked: Instant,
}

fn codes(faults: &[Fault]) -> Vec<String> {
    let mut codes: Vec<String> = faults.iter().map(|f| f.code.clone()).collect();
    codes.sort();
    codes.dedup();
    codes
}

/// The speed the car reports, 0 when it does not.
fn speed(link: &mut Link) -> f64 {
    Obd2::new(&mut link.elm)
        .read_live(0x0D)
        .map_or(0.0, |v| v.value)
}

impl Session {
    pub fn clear(&mut self, call: &mut Call) -> Outcome {
        let done = match call.reply {
            None => self.ask_to_clear(call),
            Some(reply) => self.clear_now(call, reply).map(Outcome::Done),
        };
        done.unwrap_or_else(|text| Outcome::Failed(self.with_loss(text)))
    }

    fn ask_to_clear(&mut self, call: &mut Call) -> Result<Outcome, String> {
        self.pending = None;
        let dir = self
            .config
            .clear_dir
            .clone()
            .ok_or("There is no such tool.")?;
        let private = self.private.clone();
        let link = self.obd(call)?;
        if link.recording {
            return Err("A recording cannot be cleared.".into());
        }
        if !call.can_ask {
            return Ok(Outcome::CannotAsk);
        }
        // The demo car is always on the road.
        if link.real && speed(link) > 0.0 {
            return Err("The car is moving. Nothing was cleared.".into());
        }
        let car = link.car.name();
        let mut obd = Obd2::new(&mut link.elm);
        let faults = obd.read_faults().map_err(|e| {
            format!("The fault memory could not be read, so nothing was cleared. {e}")
        })?;
        if faults.is_empty() {
            return Ok(Outcome::Done(json!({
                "cleared": false,
                "note": "No fault codes are stored, there is nothing to clear.",
            })));
        }
        let frames = obd
            .read_freeze_frames(DEFAULT_FREEZE_FRAMES)
            .unwrap_or_default();
        let backup = private.value(json!({
            "saved": jiff::ZonedDateTime::now().strftime("%Y-%m-%d %H:%M:%S").to_string(),
            "car": car,
            "vin": link.car.vin,
            "codes": faults.iter().map(|f| json!({
                "code": f.code, "state": f.kind, "meaning": f.text, "unit": f.ecu,
            })).collect::<Vec<_>>(),
            "freeze_frames": frames.iter().map(|f| json!({
                "code": f.dtc,
                "unit": f.ecu,
                "values": f.values.iter().map(|v| json!({
                    "name": v.name, "value": v.value, "unit": v.unit, "text": v.text,
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        }));
        let path = save(&dir, &backup)
            .map_err(|e| format!("The codes could not be saved, so nothing was cleared. {e}"))?;

        let list = codes(&faults);
        let mut names = list
            .iter()
            .take(CODES_SHOWN)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        if list.len() > CODES_SHOWN {
            names.push_str(&format!(" and {} more", list.len() - CODES_SHOWN));
        }
        let of_car = if car.is_empty() {
            String::new()
        } else {
            format!(" of the {car}")
        };
        let message = format!(
            "Clear the fault memory{of_car}? {} code(s): {}. Codes, freeze frames and readiness are erased; nothing is repaired, and the car needs some driving before an emissions test. The engine must be off and the ignition on. The codes are saved in {}",
            list.len(),
            private.text(&names),
            path.display()
        );
        let pending = Pending {
            state: random_id(),
            connection: link.id.clone(),
            codes: list,
            // Without the folder, which often names the person.
            file: path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            asked: Instant::now(),
        };
        let state = pending.state.clone();
        self.pending = Some(pending);
        Ok(Outcome::Ask {
            message,
            schema: json!({
                "type": "object",
                "properties": {
                    "clear": {
                        "type": "boolean",
                        "title": "Yes, clear the fault codes",
                        "default": false
                    }
                },
                "required": ["clear"]
            }),
            state,
        })
    }

    fn clear_now(&mut self, call: &Call, reply: &Reply) -> Result<Value, String> {
        // Taken out first: whatever happens, a question counts once.
        let pending = self
            .pending
            .take()
            .filter(|p| p.state == reply.state)
            .ok_or("There is no open question with this state. Nothing was cleared; call the tool again.")?;
        let answer_limit = self.config.answer_limit;
        let link = self.obd(call)?;
        if pending.connection != link.id || pending.asked.elapsed() > answer_limit {
            return Err(
                "The question is too old. Nothing was cleared; call the tool again.".into(),
            );
        }
        if reply.action != "accept" || reply.content["clear"] != true {
            return Ok(json!({
                "cleared": false,
                "note": "The person did not agree. Nothing was cleared. Do not ask again unless the person wants it.",
                "saved_as": pending.file,
            }));
        }
        if link.real && speed(link) > 0.0 {
            return Err("The car is moving. Nothing was cleared.".into());
        }
        let mut obd = Obd2::new(&mut link.elm);
        let now = obd.read_faults().map_err(|e| {
            format!("The fault memory could not be read, so nothing was cleared. {e}")
        })?;
        if codes(&now) != pending.codes {
            return Err("The fault codes changed since the question. Nothing was cleared; call the tool again.".into());
        }
        obd.clear_faults().map_err(|error| {
            if error.is_empty() {
                "The car did not clear the codes, they are still stored. Usually the engine must be off and the ignition on.".to_string()
            } else {
                format!("Clearing failed. {error}")
            }
        })?;
        let left = obd.read_faults();
        Ok(json!({
            "cleared": true,
            "codes_before": pending.codes,
            "codes_now": left.as_ref().map(|f| codes(f)).ok(),
            "saved_as": pending.file,
            "note": if left.is_ok() {
                "A code that is still there or comes back has a cause that is not repaired. Permanent codes go away by themselves after some drives."
            } else {
                "The memory could not be read again afterwards."
            },
        }))
    }
}

/// Writes the backup into a new file, never over an older one.
fn save(dir: &Path, backup: &Value) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let stamp = jiff::ZonedDateTime::now()
        .strftime("%Y%m%d-%H%M%S")
        .to_string();
    for number in 1..100 {
        let path = dir.join(if number == 1 {
            format!("fault-codes-{stamp}.json")
        } else {
            format!("fault-codes-{stamp}-{number}.json")
        });
        match std::fs::File::create_new(&path) {
            Ok(mut file) => {
                let text = serde_json::to_string_pretty(backup).map_err(|e| e.to_string())?;
                return file
                    .write_all(text.as_bytes())
                    .and_then(|()| file.sync_all())
                    .map(|()| path)
                    .map_err(|e| e.to_string());
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("There are too many files of this second.".into())
}

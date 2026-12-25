//! Clearing fault codes, the one tool that changes something in the car.
//!
//! Two steps. The first reads the codes, saves them and asks the person; it
//! never clears. The second clears, and only when the answer belongs to
//! that question: the right token, once, in time, on the same connection,
//! with the same codes in the memory.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Instant;

use caruspex_protocols::obd2::DEFAULT_FREEZE_FRAMES;
use caruspex_protocols::{Fault, Obd2};
use serde_json::{Value, json};

use crate::session::{Call, Link, Outcome, Reply, Session, random_id};

/// Codes named in the question; a form is no place for a hundred.
const CODES_SHOWN: usize = 12;
/// Questions, and with them backups, in one run of the server.
const BACKUPS: usize = 10;
/// Vehicle speed.
const SPEED: i32 = 0x0D;

/// A question the person has not answered yet.
pub struct Pending {
    state: String,
    connection: String,
    codes: Vec<String>,
    file: String,
    /// The car said that it stands; without that the question says so.
    speed_known: bool,
    asked: Instant,
}

/// What to say when the command went out and no answer tells how it ended.
pub fn uncertain(file: &str) -> String {
    format!(
        "It is not certain whether the fault codes were cleared: the command was already on its way to the car. Connect again and read the codes. The codes from before are saved in {file}."
    )
}

fn codes(faults: &[Fault]) -> Vec<String> {
    let mut codes: Vec<String> = faults.iter().map(|f| f.code.clone()).collect();
    codes.sort();
    codes.dedup();
    codes
}

/// Refuses a car that moves. `false` when the car has no speed to tell.
fn stands(link: &mut Link) -> Result<bool, String> {
    // The demo car is always on the road.
    if !link.real {
        return Ok(true);
    }
    let mut obd = Obd2::new(&mut link.elm);
    if !obd.supported_pids().contains(&SPEED) {
        return Ok(false);
    }
    match obd.read_live(SPEED) {
        Some(speed) if speed.value > 0.0 => Err("The car is moving. Nothing was cleared.".into()),
        Some(_) => Ok(true),
        None => Err("The speed of the car could not be read, so nothing was cleared.".into()),
    }
}

impl Session {
    pub fn clear(&mut self, call: &mut Call) -> Outcome {
        if self.over_app(call) {
            return Outcome::Failed("Over the app nothing can be cleared, so nothing was. The person can clear the codes in the app, on its page with the fault codes.".into());
        }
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
        let rest = self.rest(self.refused_clearing);
        let full = self.backups >= BACKUPS;
        let link = self.obd(call)?;
        if link.recording {
            return Err("A recording cannot be cleared.".into());
        }
        if !call.can_ask {
            return Ok(Outcome::CannotAsk);
        }
        if let Some(why) = rest {
            return Err(why);
        }
        if full {
            return Err("This was asked too often. Nothing was cleared; the person has to restart the server first.".into());
        }
        let speed_known = stands(link)?;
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
        // None there and not readable are two things: clearing erases them.
        let (frames, frames_error) = match obd.read_freeze_frames(DEFAULT_FREEZE_FRAMES) {
            Ok(frames) => (frames, None),
            Err(why) => (
                Vec::new(),
                Some(format!("The freeze frames could not be read. {why}")),
            ),
        };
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
            "freeze_frames_error": frames_error,
        }));
        let connection = link.id.clone();
        let path = save(&dir, &backup)
            .map_err(|e| format!("The codes could not be saved, so nothing was cleared. {e}"))?;
        self.backups += 1;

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
        let mut message = format!(
            "Clear the fault memory{of_car}? {} code(s): {}. Codes, freeze frames and readiness are erased; nothing is repaired, and the car needs some driving before an emissions test. The engine must be off and the ignition on. The codes are saved in {}",
            list.len(),
            private.text(&names),
            path.display()
        );
        if frames_error.is_some() {
            message.push_str(
                ". The freeze frames could not be read, they are missing there and will be lost",
            );
        }
        if !speed_known {
            message.push_str(". The car does not tell its speed: make sure that it stands still");
        }
        let pending = Pending {
            state: random_id(),
            connection,
            codes: list,
            // Without the folder, which often names the person.
            file: path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            speed_known,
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
            self.refused_clearing = Some(Instant::now());
            return Ok(json!({
                "cleared": false,
                "note": "The person did not agree. Nothing was cleared. Do not ask again unless the person wants it.",
                "saved_as": pending.file,
            }));
        }
        if !stands(link)? && pending.speed_known {
            return Err("The car no longer tells its speed. Nothing was cleared.".into());
        }
        let mut obd = Obd2::new(&mut link.elm);
        let now = obd.read_faults().map_err(|e| {
            format!("The fault memory could not be read, so nothing was cleared. {e}")
        })?;
        if codes(&now) != pending.codes {
            return Err("The fault codes changed since the question. Nothing was cleared; call the tool again.".into());
        }
        // From here on nobody may say that nothing was cleared, unless the
        // car shows it.
        self.uncertain = Some(pending.file.clone());
        let link = self.obd(call)?;
        let mut obd = Obd2::new(&mut link.elm);
        let cleared = obd.clear_faults();
        let left = obd.read_faults().map(|f| codes(&f));
        if self.interrupt().load(Ordering::Relaxed) {
            // The server says it, with the reason why this was cut off.
            return Err(uncertain(&pending.file));
        }
        self.settled = true;
        let (all_gone, note) = match (&cleared, &left) {
            (Ok(()), Ok(_)) => (
                true,
                "A code that is still there or comes back has a cause that is not repaired. Permanent codes go away by themselves after some drives.".to_string(),
            ),
            (Ok(()), Err(why)) => (
                true,
                format!("The car confirmed it, but the memory could not be read again afterwards. {why}"),
            ),
            (Err(why), Ok(now)) if *now == pending.codes => {
                return Err(format!(
                    "The car did not clear the codes, they are still stored. Usually the engine must be off and the ignition on. {why}"
                ));
            }
            (Err(why), Ok(now)) => (
                now.is_empty(),
                format!("The car did not confirm it properly, but the memory changed. {why}"),
            ),
            (Err(why), Err(_)) => return Err(format!("{} {why}", uncertain(&pending.file))),
        };
        Ok(json!({
            "cleared": all_gone,
            "codes_before": pending.codes,
            "codes_now": left.ok(),
            "saved_as": pending.file,
            "note": note.trim(),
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

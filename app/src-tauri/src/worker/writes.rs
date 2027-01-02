// Writing to the car: the interface names an entry of the fixed list
// (caruspex_link::writes), a saved write or a preview, never an address or a
// value. Everything that decides is in caruspex_protocols::car_write; here
// are the switches in front of it: Profi mode, the entry unlocked in the
// settings, no phone, and a preview good for one click.
use std::path::{Path, PathBuf};

use caruspex_link::writes::{WRITES, WriteId};
use caruspex_protocols::car_write::{
    Check, PREVIEW_SECONDS, Preview, RecordFolder, Stopped, WriteRecord, WriteState, prepare,
    prepare_undo, settle_open,
};
use serde_json::{Value, json};

use super::Worker;
use crate::texts::w;

/// Where the old values are kept: beside the garage.
pub(crate) fn folder(garage: &Path) -> PathBuf {
    garage.with_file_name("writes")
}

/// A phone may stop the app at any moment, also between writing and reading
/// back, so nothing is written there.
const PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));

#[derive(Default)]
pub(super) struct Writes {
    /// Without a folder there is no backup, and nothing is written.
    folder: Option<RecordFolder>,
    /// The preview on screen and its number.
    preview: Option<(u32, Preview)>,
    last_number: u32,
}

impl Writes {
    pub(super) fn keep_in(&mut self, folder: Option<PathBuf>) {
        self.folder = folder.map(RecordFolder::new);
    }

    pub(super) fn forget_preview(&mut self) {
        self.preview = None;
    }

    /// The end of a write is not known, so the adapter may still hold it as
    /// its last command.
    pub(super) fn unfinished(&self) -> bool {
        self.folder.as_ref().is_some_and(RecordFolder::any_open)
    }
}

/// Kilometres and days until the next service.
fn value_row(value: [u8; 4]) -> Value {
    let [km_high, km_low, days_high, days_low] = value;
    json!({
        "km": u16::from_be_bytes([km_high, km_low]),
        "days": u16::from_be_bytes([days_high, days_low]),
    })
}

fn record_row(r: &WriteRecord) -> Value {
    json!({
        "id": r.time,
        "operation": r.write.entry().key,
        "before": value_row(r.before),
        "target": value_row(r.target),
        "after": r.after.map(value_row),
        "newFaults": new_faults(r),
        "state": r.state.key(),
        "undoes": r.undoes,
    })
}

fn new_faults(r: &WriteRecord) -> Vec<&String> {
    r.faults_after
        .iter()
        .filter(|code| !r.faults_before.contains(code))
        .collect()
}

fn check_rows(checks: &[Check]) -> Value {
    checks
        .iter()
        .map(|c| json!({ "kind": c.kind.key(), "ok": c.ok, "text": c.text }))
        .collect()
}

impl Worker {
    /// Why writing is not possible now, `None` if it is.
    fn writing_closed(&self, write: WriteId) -> Option<String> {
        if self.writes.folder.is_none() {
            return Some(w(
                "Es gibt keinen Ordner für die Sicherung.",
                "There is no folder for the backup.",
            ));
        }
        if PHONE {
            return Some(w(
                "Am Telefon schreibt Caruspex nichts ins Auto.",
                "On a phone Caruspex writes nothing to the car.",
            ));
        }
        if !self.settings.pro_mode {
            return Some(w("Nur im Profimodus.", "Only in Profi mode."));
        }
        let key = write.entry().key;
        if !self.settings.unlocked_writes.iter().any(|k| k == key) {
            return Some(w(
                "Diese Funktion ist nicht freigeschaltet.",
                "This function is not unlocked.",
            ));
        }
        None
    }

    /// Everything the interface shows about writing, in one event.
    fn send_writes(&mut self, message: &str, checks: &[Check]) {
        let available = self.elm.can_write() && !PHONE;
        let mut damaged = 0;
        let mut records = Vec::new();
        if let Some(folder) = self.writes.folder.as_ref().filter(|_| available) {
            for entry in WRITES {
                let (list, broken) = folder.list(entry.vin);
                records.extend(list.iter().take(20).map(record_row));
                damaged = broken;
            }
        }
        let preview = self.writes.preview.as_ref().map(|(number, p)| {
            json!({
                "number": number,
                "operation": p.write().entry().key,
                "before": value_row(p.before()),
                "target": value_row(p.target()),
                "undoes": p.undoes(),
                "seconds": PREVIEW_SECONDS,
            })
        });
        self.emit(
            "car_writes",
            json!({
                "available": available,
                "engineOff": self.demo_service.engine_off(),
                "checks": check_rows(checks),
                "preview": preview,
                "message": message,
                "records": records,
                "damaged": damaged,
            }),
        );
    }

    pub(super) fn write_state(&mut self) {
        self.writes.preview = None;
        self.send_writes("", &[]);
    }

    /// The demo car with the engine off and the ignition on, or driving.
    pub(super) fn write_demo_engine(&mut self, off: bool) {
        self.demo_service.set_engine_off(off);
        self.write_state();
    }

    pub(super) fn write_prepare(&mut self, operation: &str) {
        self.writes.preview = None;
        let Some(write) = WriteId::from_key(operation) else {
            return;
        };
        self.preview(write, |worker| prepare(&mut worker.elm, write));
    }

    pub(super) fn write_undo(&mut self, record: u64) {
        self.writes.preview = None;
        let Some((folder, write)) = self
            .writes
            .folder
            .clone()
            .and_then(|folder| folder.load(record).map(|r| (folder, r.write)))
        else {
            self.send_writes(
                &w(
                    "Nichts geschrieben: Die Sicherung fehlt oder ist beschädigt.",
                    "Nothing written: the backup is missing or damaged.",
                ),
                &[],
            );
            return;
        };
        self.preview(write, |worker| {
            prepare_undo(&mut worker.elm, &folder, record)
        });
    }

    fn preview(
        &mut self,
        write: WriteId,
        look: impl FnOnce(&mut Worker) -> Result<Preview, Stopped>,
    ) {
        if let Some(why) = self.writing_closed(write) {
            self.send_writes(&why, &[]);
            return;
        }
        self.stop_live();
        self.busy(true);
        let result = look(self);
        self.busy(false);
        match result {
            Ok(preview) => {
                self.writes.last_number += 1;
                let checks = preview.checks().to_vec();
                self.writes.preview = Some((self.writes.last_number, preview));
                self.send_writes("", &checks);
            }
            Err(stopped) => self.write_stopped(stopped),
        }
    }

    fn write_stopped(&mut self, stopped: Stopped) {
        let (message, checks) = match stopped {
            Stopped::Checks(checks) => (
                w(
                    "Nichts geschrieben: Nicht alle Prüfungen sind bestanden.",
                    "Nothing written: not every check was passed.",
                ),
                checks,
            ),
            Stopped::Because(why) => (why, Vec::new()),
        };
        self.log(message.clone());
        self.send_writes(&message, &checks);
    }

    /// The click on the preview with this number. It counts once.
    pub(super) fn write_confirm(&mut self, number: u32) {
        let Some((_, preview)) = self.writes.preview.take().filter(|(n, _)| *n == number) else {
            self.write_stopped(Stopped::Because(w(
                "Nichts geschrieben: Diese Vorschau gilt nicht mehr. Bitte neu prüfen.",
                "Nothing written: this preview is no longer valid. Please check again.",
            )));
            return;
        };
        // The settings may have changed since the preview.
        if let Some(why) = self.writing_closed(preview.write()) {
            self.write_stopped(Stopped::Because(why));
            return;
        }
        let Some(folder) = self.writes.folder.clone() else {
            return;
        };
        self.stop_live();
        self.busy(true);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let result = preview.confirm(&mut self.elm, &folder, now, env!("CARGO_PKG_VERSION"));
        self.busy(false);
        match result {
            Ok(record) => {
                let message = self.log_write(&record);
                self.send_writes(&message, &[]);
            }
            Err(stopped) => self.write_stopped(stopped),
        }
    }

    /// One line in the log for a write that was sent; returns what came of
    /// it in words.
    fn log_write(&mut self, record: &WriteRecord) -> String {
        let hex = |v: [u8; 4]| format!("{:08X}", u32::from_be_bytes(v));
        let mut message = match record.state {
            WriteState::Done | WriteState::PutBack => w(
                "Geschrieben und zurückgelesen: Im Steuergerät steht der neue Wert.",
                "Written and read back: the control unit holds the new value.",
            ),
            WriteState::NotWritten => w(
                "Nicht geschrieben: Im Steuergerät steht noch der alte Wert.",
                "Not written: the control unit still holds the old value.",
            ),
            WriteState::Different => w(
                "Achtung: Im Steuergerät steht weder der alte noch der neue Wert.",
                "Attention: the control unit holds neither the old nor the new value.",
            ),
            WriteState::Unknown if record.after.is_some() => w(
                "Bisher steht der alte Wert da. Vielleicht schreibt das Steuergerät noch. Beim nächsten Verbinden liest Caruspex nach.",
                "So far the old value is there. The control unit may still be writing. At the next connection Caruspex reads it again.",
            ),
            WriteState::Writing | WriteState::Unknown => w(
                "Unklar, ob geschrieben wurde: Das Steuergerät ließ sich danach nicht lesen. Beim nächsten Verbinden liest Caruspex nach und schreibt dabei nichts.",
                "Unknown whether it was written: the control unit could not be read afterwards. At the next connection Caruspex reads it and writes nothing.",
            ),
        };
        let new: Vec<&str> = new_faults(record).iter().map(|c| c.as_str()).collect();
        if !new.is_empty() {
            message = format!(
                "{message} {} {}",
                w("Neue Fehlercodes:", "New fault codes:"),
                new.join(" ")
            );
        }
        self.log(format!(
            "{} {:03X}: {} -> {} = {}{}. {message}",
            record.write.entry().key,
            record.write.entry().request,
            hex(record.before),
            hex(record.target),
            record.after.map_or("?".to_string(), hex),
            record
                .refused
                .map_or(String::new(), |code| format!(" (7F 2E {code:02X})")),
        ));
        message
    }

    /// After connecting: writes whose end is not known are read again.
    pub(super) fn settle_writes(&mut self) {
        self.writes.preview = None;
        let Some(folder) = self.writes.folder.clone() else {
            return;
        };
        let mut message = String::new();
        for record in settle_open(&mut self.elm, &folder) {
            message = self.log_write(&record);
        }
        if !message.is_empty() {
            self.send_writes(&message, &[]);
        }
    }
}

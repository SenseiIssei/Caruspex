// "Check the whole car": the parts of it that only this check needs. The
// raw log of everything that is said to the adapter, whether the car stands,
// and every value the car says it has, read once.
use std::sync::atomic::Ordering;

use caruspex_record::RawLog;
use serde_json::json;

use super::Worker;

/// The speed. A car that moves is not checked.
const SPEED: i32 = 0x0D;
/// So many go into one request on CAN.
const AT_ONCE: usize = 6;

impl Worker {
    pub(super) fn start_raw_log(&mut self, raw: RawLog) {
        // Live values of a page would fill the log with what nobody asked.
        self.stop_live();
        self.voltage_timer.stop();
        if self.elm.connected() && !raw.join(&mut self.elm) {
            // A recording of the user has it all as well.
            raw.note("a recording is running, so the traffic is not here");
        }
        self.raw_log = Some(raw);
    }

    pub(super) fn stop_raw_log(&mut self) {
        if let Some(raw) = self.raw_log.take() {
            raw.end();
            RawLog::leave(&mut self.elm);
        }
    }

    /// `known` is false when the car did not say.
    pub(super) fn check_standing(&mut self) {
        let speed = self
            .obd_ready
            .then(|| self.with_obd(|o| o.read_live(SPEED)))
            .flatten();
        self.emit(
            "check_standing",
            json!({ "moving": speed.as_ref().is_some_and(|v| v.value > 0.0), "known": speed.is_some() }),
        );
    }

    pub(super) fn check_values(&mut self) {
        self.stop_live();
        self.cancel.store(false, Ordering::SeqCst);
        self.busy(true);
        let asked: Vec<i32> = if self.obd_ready {
            self.supported.iter().copied().collect()
        } else {
            Vec::new()
        };
        let mut missing: Vec<i32> = Vec::new();
        let mut done = 0;
        for some in asked.chunks(AT_ONCE) {
            if self.cancelled() {
                break;
            }
            let values = self.with_obd(|o| o.read_live_batch(some, false));
            done += some.len();
            missing.extend(some.iter().filter(|p| !values.iter().any(|v| v.pid == **p)));
        }
        self.emit(
            "check_values",
            json!({ "asked": done, "missing": missing, "cancelled": self.cancelled() }),
        );
        self.busy(false);
        self.check_link();
    }
}

#[cfg(test)]
mod tests {
    use caruspex_record::{Known, RawLog, load_recording, share_recording_with, traffic_facts};

    use super::super::tests::{Collect, quick_demo};
    use super::super::*;

    fn raw_log(name: &str) -> (RawLog, String) {
        let path = std::env::temp_dir().join(format!("caruspex-{name}-{}", std::process::id()));
        let path = path.to_string_lossy().into_owned();
        (RawLog::create(&path, 1 << 22, false).unwrap(), path)
    }

    fn worker(verbose: bool) -> (Worker, Arc<Collect>) {
        let sink = Arc::new(Collect::default());
        let mut worker = Worker::new(sink.clone(), Arc::new(AtomicBool::new(false)));
        worker.apply_settings(AppSettings {
            log_raw: verbose,
            ..AppSettings::default()
        });
        (worker, sink)
    }

    fn connect(worker: &mut Worker) {
        worker.handle(Job::OpenTransport {
            transport: quick_demo(),
            protocol_order: "6".into(),
        });
    }

    /// The whole way with the log switched off: the connection, the values
    /// and the units are in the file, the VIN is not, and it replays.
    #[test]
    fn the_raw_log_has_everything_also_with_the_log_off() {
        let (mut worker, sink) = worker(false);
        let (raw, path) = raw_log("whole-check");
        worker.handle(Job::StartRawLog(raw));
        connect(&mut worker);
        for job in [
            Job::ProbeAdapter,
            Job::CheckStanding,
            Job::ReadDetails,
            Job::CheckValues,
            Job::ReadFaults,
            Job::ScanUds(String::new()),
        ] {
            worker.handle(job);
        }
        worker.handle(Job::StopRawLog);
        // The connection goes on, and without the wrapper.
        assert!(worker.elm.connected());
        worker.handle(Job::ReadFaults);
        let events = sink.take();
        assert!(Collect::named(&events, "recording_state").is_empty());
        let standing = Collect::named(&events, "check_standing");
        assert_eq!(standing[0]["known"], true, "{standing:?}");
        let values = Collect::named(&events, "check_values");
        assert!(values[0]["asked"].as_i64().unwrap() > 10, "{values:?}");
        assert_eq!(values[0]["cancelled"], false);

        let recording = load_recording(&path).unwrap();
        let vin = worker.car_vin.clone();
        assert_eq!(vin.len(), 17);
        let shared = share_recording_with(&recording, &Known::default());
        let clean = caruspex_record::parse_recording(&shared.file).unwrap();
        let text = String::from_utf8(shared.file).unwrap();
        let serial: String = vin[11..].bytes().map(|b| format!("{b:02X}")).collect();
        assert!(!text.contains(&vin) && !text.contains(&serial));
        for command in ["ATZ", "ATI", "0100", "010D", "0902", "03"] {
            assert!(text.contains(&format!("\"{command}\\r\"")), "{command}");
        }
        let facts = traffic_facts(&clean);
        assert!(
            facts.contains("ATI: ") && facts.contains("silent"),
            "{facts}"
        );

        // It replays as it is.
        std::fs::write(&path, text).unwrap();
        worker.handle(Job::Close);
        sink.take();
        worker.handle(Job::OpenReplay {
            path: path.clone(),
            real_time: false,
            protocol_order: String::new(),
        });
        let _ = std::fs::remove_file(&path);
        let events = sink.take();
        assert_eq!(Collect::named(&events, "connected").len(), 1, "{events:?}");
    }

    /// In a connection there is, and beside a recording of the user.
    #[test]
    fn a_recording_of_the_user_stays_theirs() {
        let (mut worker, sink) = worker(true);
        connect(&mut worker);
        let own = std::env::temp_dir().join(format!("caruspex-own-{}", std::process::id()));
        let own = own.to_string_lossy().into_owned();
        worker.handle(Job::StartRecording(own.clone()));
        let (raw, path) = raw_log("beside");
        worker.handle(Job::StartRawLog(raw));
        worker.handle(Job::StopRawLog);
        assert!(caruspex_record::active_recording(&worker.elm).is_some());
        worker.handle(Job::StopRecording);
        let (raw, _) = raw_log("beside");
        worker.handle(Job::StartRawLog(raw));
        sink.take();
        // One at a time the other way round as well.
        worker.handle(Job::StartRecording(own.clone()));
        let events = sink.take();
        let state = Collect::named(&events, "recording_state");
        assert_eq!(state[0]["active"], false, "{state:?}");
        // A lost link says nothing about a recording that never was.
        worker.lose_link("gone");
        assert!(Collect::named(&sink.take(), "recording_state").is_empty());
        worker.handle(Job::StopRawLog);
        for file in [own, path] {
            let _ = std::fs::remove_file(file);
        }
    }

    #[test]
    fn a_check_without_a_connection_answers_too() {
        let (mut worker, sink) = worker(true);
        worker.handle(Job::CheckStanding);
        worker.handle(Job::CheckValues);
        worker.handle(Job::StopRawLog);
        let events = sink.take();
        let standing = Collect::named(&events, "check_standing");
        assert_eq!(standing[0], json!({ "moving": false, "known": false }));
        assert_eq!(Collect::named(&events, "check_values")[0]["asked"], 0);
    }
}

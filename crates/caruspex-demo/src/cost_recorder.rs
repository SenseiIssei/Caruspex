//! Recording of processing costs (`--demo-record-costs`), shared by the app
//! and the command line tool.

use std::time::Instant;

use serde_json::json;

use crate::{AppProcessing, CostKind, DemoRunClock, Pacing};

/// Measures processing time and writes the average of each kind as a cost
/// profile.
#[derive(Default)]
pub struct CostRecorder {
    path: Option<String>,
    sums: [u128; 4],
    counts: [u64; 4],
    open: Option<(Instant, CostKind)>,
}

fn kind_index(kind: CostKind) -> usize {
    match kind {
        CostKind::DecodeResponse => 0,
        CostKind::ProcessReading => 1,
        CostKind::ProcessPollRound => 2,
        CostKind::HandleTimer => 3,
    }
}

impl CostRecorder {
    pub fn new(path: Option<String>) -> Self {
        Self {
            path,
            ..Self::default()
        }
    }

    pub fn set_path(&mut self, path: Option<String>) {
        self.path = path;
    }

    /// Starts measuring processing of the given kind, when processing is
    /// `real`. Returns the error of a previous measurement that this ends.
    pub fn begin(&mut self, clock: &DemoRunClock, kind: CostKind) -> Result<(), String> {
        if clock.timing().app_processing != AppProcessing::Real {
            return Ok(());
        }
        let result = self.finish(Some(clock));
        self.open = Some((Instant::now(), kind));
        result
    }

    /// Ends a measurement: records its wall-clock duration, and at rate `max`
    /// advances run time by that duration.
    pub fn finish(&mut self, clock: Option<&DemoRunClock>) -> Result<(), String> {
        let Some((started, kind)) = self.open.take() else {
            return Ok(());
        };
        let Some(vc) = clock else {
            return Ok(());
        };
        let elapsed = started.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64;
        let i = kind_index(kind);
        self.sums[i] += u128::from(elapsed);
        self.counts[i] += 1;
        if vc.timing().pacing == Pacing::Max && !vc.is_paused() {
            let _ = vc.advance_by_ns(elapsed);
        }
        self.write()
    }

    /// Number of processing measurements recorded.
    pub fn measurements(&self) -> u64 {
        self.counts.iter().sum()
    }

    fn write(&self) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let avg = |i: usize| -> u64 {
            let c = self.counts[i];
            if c == 0 {
                0
            } else {
                (self.sums[i] / u128::from(c)) as u64
            }
        };
        let reading = if self.counts[1] > 0 { avg(1) } else { avg(2) };
        let decode = if self.counts[0] > 0 {
            avg(0)
        } else {
            reading
        };
        let profile = json!({
            "decode_response_ns": decode,
            "process_reading_ns": reading,
            "process_poll_round_ns": if self.counts[2] > 0 { avg(2) } else { reading },
            "handle_timer_ns": avg(3),
        });
        std::fs::write(path, format!("{profile}\n"))
            .map_err(|error| format!("cannot write processing costs {path}: {error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CostProfile, DemoTiming, Preset};

    #[test]
    fn records_only_real_processing() {
        let path = std::env::temp_dir().join(format!(
            "caruspex-shared-costs-{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let mut recorder = CostRecorder::new(Some(path.to_string_lossy().into_owned()));
        let zero =
            DemoRunClock::new(DemoTiming::preset(Preset::SequencingOnly), 0.0, 1_700_000_000)
                .unwrap();
        recorder.begin(&zero, CostKind::ProcessReading).unwrap();
        recorder.finish(Some(&zero)).unwrap();
        assert!(!path.exists());

        let mut timing = DemoTiming::preset(Preset::Measure);
        timing.pacing = Pacing::Max;
        let real = DemoRunClock::new(timing, 0.0, 1_700_000_000).unwrap();
        recorder.begin(&real, CostKind::ProcessReading).unwrap();
        recorder.finish(Some(&real)).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let profile: CostProfile = serde_json::from_str(&text).unwrap();
        assert_eq!(
            profile.cost_for(CostKind::DecodeResponse).unwrap(),
            profile.cost_for(CostKind::ProcessReading).unwrap()
        );

        let mut bad = CostRecorder::new(Some(
            std::env::temp_dir().to_string_lossy().into_owned(),
        ));
        bad.begin(&real, CostKind::HandleTimer).unwrap();
        assert!(bad.finish(Some(&real)).is_err());
    }
}

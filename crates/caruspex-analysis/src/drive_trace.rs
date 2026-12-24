//! One saved drive over time: every value as a line that fits on a screen,
//! with its smallest, mean and largest reading.
//!
//! The drive is cut into at most [`MOST_PIECES`] pieces of time, and each
//! piece keeps its lowest and its highest reading, so no peak gets lost. How
//! long the drive is does not have to be known: when the pieces run out, two
//! become one. A whole day therefore takes no more memory than ten minutes.

use std::collections::BTreeMap;

/// Pieces of time per value.
pub const MOST_PIECES: usize = 600;

/// The shortest piece, seconds. No adapter reads one value more often.
const FIRST_WIDTH: f64 = 0.05;

/// A last round this much later than the one before it, seconds, is a damaged
/// line: no round follows that could tell.
const LONGEST_PAUSE: f64 = 3600.0;

/// A reading: seconds since the start of the drive, and the value.
pub type Reading = (f64, f64);

#[derive(Clone, Copy, Debug)]
struct Piece {
    index: usize,
    low: Reading,
    high: Reading,
}

impl Piece {
    fn take(&mut self, low: Reading, high: Reading) {
        if low.1 < self.low.1 {
            self.low = low;
        }
        if high.1 > self.high.1 {
            self.high = high;
        }
    }
}

/// One value of the drive.
#[derive(Clone, Debug)]
pub struct Trace {
    pub low: Reading,
    pub high: Reading,
    sum: f64,
    count: usize,
    pieces: Vec<Piece>,
}

impl Trace {
    pub fn mean(&self) -> f64 {
        self.sum / self.count as f64
    }

    /// The line, in the order of time.
    pub fn points(&self) -> Vec<Reading> {
        let mut out = Vec::with_capacity(self.pieces.len() * 2);
        for piece in &self.pieces {
            let (first, second) = if piece.low.0 <= piece.high.0 {
                (piece.low, piece.high)
            } else {
                (piece.high, piece.low)
            };
            out.push(first);
            if second.0 > first.0 {
                out.push(second);
            }
        }
        out
    }
}

/// Takes a drive round by round and keeps the part between two times. Call
/// [`DriveTraces::finish`] after the last round.
#[derive(Clone, Debug)]
pub struct DriveTraces {
    from: f64,
    to: f64,
    width: f64,
    start: Option<f64>,
    last: f64,
    /// The newest round with its time as in the file. It counts once the next
    /// one is not earlier: a single damaged line far ahead of the others must
    /// not cut off the rest of the drive.
    waiting: Option<f64>,
    waiting_values: Vec<(i32, f64)>,
    /// Rounds of the whole drive.
    pub rounds: usize,
    /// By live key.
    pub traces: BTreeMap<i32, Trace>,
}

impl DriveTraces {
    /// `from` and `to` in seconds since the start of the drive.
    pub fn new(from: f64, to: f64) -> Self {
        Self {
            from,
            to,
            width: FIRST_WIDTH,
            start: None,
            last: 0.0,
            waiting: None,
            waiting_values: Vec::new(),
            rounds: 0,
            traces: BTreeMap::new(),
        }
    }

    /// The length of the whole drive, not only of the part kept.
    pub fn seconds(&self) -> f64 {
        self.last
    }

    /// One round of values. A round that is earlier than the ones before it,
    /// or later than the one after it, is a damaged line and left out.
    pub fn add(&mut self, t: f64, values: impl IntoIterator<Item = (i32, f64)>) {
        if !t.is_finite() || self.start.is_some_and(|start| t - start < self.last) {
            return;
        }
        if self.waiting.is_some_and(|before| before <= t) {
            self.keep();
        }
        self.waiting = Some(t);
        self.waiting_values.clear();
        self.waiting_values.extend(values);
    }

    /// The last round has no one after it to speak for it.
    pub fn finish(&mut self) {
        let (Some(start), Some(t)) = (self.start, self.waiting) else {
            return self.keep();
        };
        if t - start - self.last <= LONGEST_PAUSE {
            self.keep();
        }
    }

    /// Takes the waiting round into the traces.
    fn keep(&mut self) {
        let Some(t) = self.waiting.take() else {
            return;
        };
        let t = t - *self.start.get_or_insert(t);
        self.last = t;
        self.rounds += 1;
        if t < self.from || t > self.to {
            return;
        }
        while (t - self.from) / self.width >= MOST_PIECES as f64 {
            self.halve();
        }
        let index = ((t - self.from) / self.width) as usize;
        for &(key, value) in &self.waiting_values {
            if !value.is_finite() {
                continue;
            }
            let now = (t, value);
            let piece = Piece {
                index,
                low: now,
                high: now,
            };
            let Some(trace) = self.traces.get_mut(&key) else {
                let trace = Trace {
                    low: now,
                    high: now,
                    sum: value,
                    count: 1,
                    pieces: vec![piece],
                };
                self.traces.insert(key, trace);
                continue;
            };
            trace.sum += value;
            trace.count += 1;
            if value < trace.low.1 {
                trace.low = now;
            }
            if value > trace.high.1 {
                trace.high = now;
            }
            match trace.pieces.last_mut() {
                Some(last) if last.index == index => last.take(now, now),
                _ => trace.pieces.push(piece),
            }
        }
    }

    /// Twice as long pieces, half as many.
    fn halve(&mut self) {
        self.width *= 2.0;
        for trace in self.traces.values_mut() {
            trace.pieces.dedup_by(|next, kept| {
                // `kept` may already carry its new number, `next` never does.
                let same = next.index / 2 == kept.index / 2;
                if same {
                    kept.take(next.low, next.high);
                }
                same
            });
            for piece in &mut trace.pieces {
                piece.index /= 2;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive(seconds: usize, from: f64, to: f64) -> DriveTraces {
        let mut drive = DriveTraces::new(from, to);
        for i in 0..seconds * 10 {
            let t = i as f64 / 10.0;
            // Calm, with one spike of a single reading.
            let value = if i == 1234 { 500.0 } else { (i % 7) as f64 };
            drive.add(t + 3.0, [(0x0C, value)]);
        }
        drive.finish();
        drive
    }

    #[test]
    fn a_short_drive_keeps_every_reading() {
        let drive = drive(20, 0.0, f64::INFINITY);
        let points = drive.traces[&0x0C].points();
        assert_eq!(points.len(), 200);
        assert_eq!(points[3], (0.2999999999999998, 3.0));
        assert_eq!(drive.rounds, 200);
    }

    #[test]
    fn a_long_drive_stays_small_and_keeps_its_spike() {
        let drive = drive(6 * 3600, 0.0, f64::INFINITY);
        let trace = &drive.traces[&0x0C];
        let points = trace.points();
        assert!(points.len() <= 2 * MOST_PIECES, "{}", points.len());
        assert!(points.len() >= MOST_PIECES / 2, "{}", points.len());
        assert!(points.windows(2).all(|p| p[0].0 < p[1].0));
        assert_eq!(points.iter().filter(|p| p.1 == 500.0).count(), 1);
        assert_eq!(trace.high.1, 500.0);
        assert!((trace.high.0 - 123.4).abs() < 1e-6);
        assert_eq!(trace.low.1, 0.0);
        assert!((trace.mean() - 3.0).abs() < 0.01);
        assert!((drive.seconds() - 21_599.9).abs() < 1e-6);
    }

    #[test]
    fn a_part_shows_more_detail_and_the_length_of_the_whole() {
        let drive = drive(3600, 100.0, 130.0);
        let points = drive.traces[&0x0C].points();
        assert!(points.len() >= 299, "{}", points.len());
        assert!(points.iter().all(|p| (100.0..=130.0).contains(&p.0)));
        assert!((drive.seconds() - 3599.9).abs() < 1e-6);
        assert_eq!(drive.rounds, 36_000);
    }

    #[test]
    fn damaged_lines_do_no_harm() {
        let mut drive = DriveTraces::new(0.0, f64::INFINITY);
        drive.add(5.0, [(1, 1.0)]);
        drive.add(5.5, [(1, 1.0)]);
        drive.add(4.0, [(1, 9.0)]);
        drive.add(f64::NAN, [(1, 9.0)]);
        drive.add(6.0, [(1, f64::NAN), (2, 2.0)]);
        drive.add(1e300, [(1, 9.0)]);
        drive.add(7.0, [(1, 3.0)]);
        drive.add(1e300, [(1, 9.0)]);
        drive.finish();
        assert_eq!(drive.rounds, 4);
        assert_eq!(drive.seconds(), 2.0);
        assert_eq!(drive.traces[&1].high.1, 3.0);
        assert_eq!(drive.traces[&1].points().len(), 3);
        assert_eq!(drive.traces[&2].mean(), 2.0);
    }

    #[test]
    fn a_damaged_first_line_does_not_hide_the_drive() {
        let mut drive = DriveTraces::new(0.0, f64::INFINITY);
        for t in [1e9, 5.0, 6.0, 7.0] {
            drive.add(t, [(1, t)]);
        }
        drive.finish();
        assert_eq!((drive.rounds, drive.seconds()), (3, 2.0));
        assert_eq!(drive.traces[&1].high, (2.0, 7.0));
    }

    #[test]
    fn a_long_pause_is_part_of_the_drive() {
        let mut drive = DriveTraces::new(0.0, f64::INFINITY);
        for t in [0.0, 1.0, 20_000.0, 20_001.0] {
            drive.add(t, [(1, t)]);
        }
        drive.finish();
        assert_eq!((drive.rounds, drive.seconds()), (4, 20_001.0));
    }

    #[test]
    fn a_single_round_is_a_drive_too() {
        let mut drive = DriveTraces::new(0.0, f64::INFINITY);
        drive.add(8.0, [(1, 4.0)]);
        drive.finish();
        assert_eq!((drive.rounds, drive.seconds()), (1, 0.0));
        assert_eq!(drive.traces[&1].points(), [(0.0, 4.0)]);
    }
}

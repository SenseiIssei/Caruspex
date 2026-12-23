//! Two drives over the same axis: what a value was at the same engine speed
//! (or road speed, or load) on the one drive and on the other. For "before
//! and after the repair", and for a car that behaves differently than it used
//! to. It says what is different, not why and not whether that is a fault.
//!
//! Every value is sorted into the bins of the axis as it comes in; only
//! count, mean and spread of a bin are kept, so the length of a drive does
//! not matter. The difference of a value is the mean over the bins that both
//! drives reached, and it is weighed against how much the value moves within
//! a bin anyway.

use std::collections::BTreeMap;

/// A bin with fewer readings on either drive says nothing yet.
const MIN_READINGS: u32 = 3;
/// The difference counts as clear from this many spreads on ...
const CLEAR_EFFECT: f64 = 1.0;
/// ... when it points the same way in this share of the readings.
const CLEAR_SHARE: f64 = 0.8;
/// An axis has no more bins than this, whatever a file claims.
const MAX_BINS: f64 = 64.0;

/// What the drives are lined up by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    EngineSpeed,
    RoadSpeed,
    Load,
}

impl Axis {
    /// Live key of the value and the width of a bin.
    pub const fn key(self) -> i32 {
        match self {
            Axis::EngineSpeed => 0x0C,
            Axis::RoadSpeed => 0x0D,
            Axis::Load => 0x04,
        }
    }

    pub const fn bin_width(self) -> f64 {
        match self {
            Axis::EngineSpeed => 500.0,
            Axis::RoadSpeed | Axis::Load => 10.0,
        }
    }
}

/// Count, mean and sum of squared deviations (Welford).
#[derive(Clone, Copy, Debug, Default)]
struct Bin {
    n: u32,
    mean: f64,
    m2: f64,
}

impl Bin {
    fn add(&mut self, value: f64) {
        self.n += 1;
        let off = value - self.mean;
        self.mean += off / f64::from(self.n);
        self.m2 += off * (value - self.mean);
    }
}

/// One drive, summed up bin by bin.
#[derive(Debug)]
pub struct Drive {
    axis: Axis,
    bins: BTreeMap<(i32, u8), Bin>,
    pub rounds: u32,
}

impl Drive {
    pub fn new(axis: Axis) -> Self {
        Drive {
            axis,
            bins: BTreeMap::new(),
            rounds: 0,
        }
    }

    /// One round of values (live key, value). Without the value of the axis
    /// it has no place.
    pub fn add(&mut self, values: &BTreeMap<i32, f64>) {
        let Some(at) = values.get(&self.axis.key()) else {
            return;
        };
        let bin = (at / self.axis.bin_width()).floor();
        if !(0.0..MAX_BINS).contains(&bin) {
            return;
        }
        self.rounds += 1;
        for (&key, &value) in values {
            if key != self.axis.key() && value.is_finite() {
                self.bins.entry((key, bin as u8)).or_default().add(value);
            }
        }
    }
}

/// The means of both drives in one bin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// Middle of the bin.
    pub at: f64,
    pub a: Option<f64>,
    pub b: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Difference {
    pub key: i32,
    /// Means over the shared bins, both weighted alike.
    pub a: f64,
    pub b: f64,
    /// b minus a in spreads of the value within a bin.
    pub effect: f64,
    /// More than the value moves anyway, and the same way nearly everywhere.
    pub clear: bool,
    pub points: Vec<Point>,
}

/// Every value both drives have in common, the clearest difference first.
/// `smallest` is the difference of a value that is worth a mention at all:
/// one that never moves has no spread to compare with.
pub fn compare(a: &Drive, b: &Drive, smallest: impl Fn(i32) -> f64) -> Vec<Difference> {
    let mut keys: Vec<i32> = a.bins.keys().map(|(key, _)| *key).collect();
    keys.dedup();
    let mut out: Vec<Difference> = keys
        .into_iter()
        .filter_map(|key| difference(a, b, key, smallest(key)))
        .collect();
    out.sort_by(|x, y| {
        (y.clear, y.effect.abs())
            .partial_cmp(&(x.clear, x.effect.abs()))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

fn difference(a: &Drive, b: &Drive, key: i32, smallest: f64) -> Option<Difference> {
    let mut points = Vec::new();
    let (mut weight, mut up, mut down) = (0.0, 0.0, 0.0);
    let (mut sum_a, mut sum_b) = (0.0, 0.0);
    let (mut squares, mut freedom) = (0.0, 0.0);
    for bin in 0..MAX_BINS as u8 {
        let of = |drive: &Drive| {
            drive
                .bins
                .get(&(key, bin))
                .copied()
                .filter(|x| x.n >= MIN_READINGS)
        };
        let (in_a, in_b) = (of(a), of(b));
        if in_a.is_none() && in_b.is_none() {
            continue;
        }
        points.push(Point {
            at: (f64::from(bin) + 0.5) * a.axis.bin_width(),
            a: in_a.map(|x| x.mean),
            b: in_b.map(|x| x.mean),
        });
        let (Some(x), Some(y)) = (in_a, in_b) else {
            continue;
        };
        // As much as the drive with fewer readings here can back.
        let w = f64::from(x.n.min(y.n));
        weight += w;
        sum_a += w * x.mean;
        sum_b += w * y.mean;
        if y.mean > x.mean {
            up += w;
        } else if y.mean < x.mean {
            down += w;
        }
        squares += x.m2 + y.m2;
        freedom += f64::from(x.n + y.n - 2);
    }
    if weight == 0.0 {
        return None;
    }
    let (mean_a, mean_b) = (sum_a / weight, sum_b / weight);
    let spread = (squares / freedom).sqrt().max(smallest).max(1e-9);
    let effect = (mean_b - mean_a) / spread;
    let one_way = if effect > 0.0 { up } else { down } / weight;
    Some(Difference {
        key,
        a: mean_a,
        b: mean_b,
        effect,
        clear: effect.abs() >= CLEAR_EFFECT && one_way >= CLEAR_SHARE,
        points,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRIM: i32 = 0x07;
    const COOLANT: i32 = 0x05;

    // A drive up and down the rev range; `trim` by engine speed.
    fn drive(rounds: u32, trim: impl Fn(f64) -> f64) -> Drive {
        let mut out = Drive::new(Axis::EngineSpeed);
        for i in 0..rounds {
            let rpm = 800.0 + f64::from(i * 37 % 3000);
            // Evenly spread from -1 to 1.
            let noise = f64::from(i * 7 % 11) / 5.0 - 1.0;
            out.add(&BTreeMap::from([
                (0x0C, rpm),
                (TRIM, trim(rpm) + noise),
                (COOLANT, 90.0 + 2.0 * noise),
            ]));
        }
        out
    }

    // Unmetered air weighs most at idle: the mixture has to be enriched
    // there and hardly at speed.
    #[test]
    fn unmetered_air_shows_in_the_trim_at_low_revs_and_nowhere_else() {
        let before = drive(900, |_| 1.0);
        let after = drive(700, |rpm| 1.0 + 12.0 * 800.0 / rpm);
        let got = compare(&before, &after, |_| 0.1);
        assert_eq!(got[0].key, TRIM);
        assert!(got[0].clear && got[0].b > got[0].a, "{:?}", got[0]);
        let gap = |p: &Point| p.b.unwrap() - p.a.unwrap();
        let points = &got[0].points;
        assert!(gap(&points[0]) > 2.0 * gap(points.last().unwrap()));
        assert_eq!(got[1].key, COOLANT);
        assert!(!got[1].clear, "{:?}", got[1]);
    }

    #[test]
    fn different_driving_alone_is_no_difference() {
        // The value follows the engine speed; the second drive only stays
        // lower down.
        let slow = {
            let mut out = Drive::new(Axis::EngineSpeed);
            for i in 0..300 {
                let rpm = 800.0 + f64::from(i * 37 % 700);
                out.add(&BTreeMap::from([(0x0C, rpm), (0x10, rpm / 100.0)]));
            }
            out
        };
        let mut fast = Drive::new(Axis::EngineSpeed);
        for i in 0..300 {
            let rpm = 800.0 + f64::from(i * 37 % 4000);
            fast.add(&BTreeMap::from([(0x0C, rpm), (0x10, rpm / 100.0)]));
        }
        let got = compare(&slow, &fast, |_| 0.1);
        assert!(!got[0].clear, "{:?}", got[0]);
        assert!(got[0].points.iter().any(|p| p.a.is_none()));
    }

    #[test]
    fn a_value_that_stands_still_needs_a_difference_worth_a_mention() {
        let still = |v: f64| {
            let mut out = Drive::new(Axis::EngineSpeed);
            for _ in 0..10 {
                out.add(&BTreeMap::from([(0x0C, 800.0), (0x33, v)]));
            }
            out
        };
        assert!(!compare(&still(100.0), &still(101.0), |_| 2.0)[0].clear);
        assert!(compare(&still(100.0), &still(104.0), |_| 2.0)[0].clear);
    }

    #[test]
    fn values_without_a_shared_bin_are_left_out() {
        let at = |rpm: f64| {
            let mut out = Drive::new(Axis::EngineSpeed);
            for _ in 0..5 {
                out.add(&BTreeMap::from([(0x0C, rpm), (0x05, 90.0)]));
            }
            out.add(&BTreeMap::from([(0x0C, f64::NAN), (0x05, 90.0)]));
            out.add(&BTreeMap::from([(0x0C, 1e12), (0x05, 90.0)]));
            out.add(&BTreeMap::from([(0x05, 90.0)]));
            out
        };
        assert_eq!(at(800.0).rounds, 5);
        assert!(compare(&at(800.0), &at(3000.0), |_| 1.0).is_empty());
    }
}

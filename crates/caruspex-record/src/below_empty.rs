//! Fuel and distance after the fuel level reached empty.
//!
//! A fuel sender stops before the tank is empty. From there on the level says
//! nothing, so this counts what the car uses and how far it goes, and learns
//! how much the tank ever gave below empty. All of it is an estimate: a car can
//! run dry sooner, on a slope for example.

use crate::fuel_economy::Increment;

/// How far the level has to rise above empty, in percent points, before it
/// counts as refuelled. Fuel that sloshes at a red light must not set the
/// count back to zero.
const REFUEL_RISE: f64 = 3.0;
/// A level that falls further than this at once was not followed down to empty:
/// the sender failed, or nobody read it for a while. How much was used since
/// empty is then not known.
const LONGEST_FALL: f64 = 10.0;
/// Two intervals that follow each other without a gap, in seconds.
const SAME_TIME: f64 = 0.001;

/// What was counted since the level reached empty.
#[derive(Clone, Copy, Debug)]
struct Episode {
    start: f64,
    fuel_l: f64,
    fuel_until: f64,
    fuel_gap: bool,
    distance_km: f64,
    distance_until: f64,
    distance_gap: bool,
    /// The owner corrected the reserve meanwhile: this one teaches nothing.
    keep_reserve: bool,
}

#[derive(Clone, Copy, Debug, Default)]
enum Level {
    /// Not read in this connection.
    #[default]
    Unseen,
    Above,
    /// At or below empty. Without an episode it is not known since when.
    Empty {
        episode: Option<Episode>,
        /// A second reading said the same. A single one can be a glitch.
        sure: bool,
        /// Readings in a row that say the tank was filled.
        filled: u8,
    },
}

/// Counts for the only tank of a car, for one connection.
#[derive(Debug, Default)]
pub struct BelowEmpty {
    empty_pct: f64,
    level: Level,
    /// The last level in percent, and its time.
    last: Option<(f64, f64)>,
}

impl BelowEmpty {
    /// The level at which the sender reaches its end, in percent. A new one
    /// ends what was counted, because that began somewhere else.
    pub fn set_empty_reading(&mut self, pct: f64) {
        let pct = if (0.0..100.0).contains(&pct) {
            pct
        } else {
            0.0
        };
        if pct != self.empty_pct {
            self.empty_pct = pct;
            self.discard();
        }
    }

    /// Forgets the episode without learning from it.
    pub fn discard(&mut self) {
        self.level = match self.last {
            None => Level::Unseen,
            Some((pct, _)) if pct > self.empty_pct => Level::Above,
            Some(_) => Level::Empty {
                episode: None,
                sure: true,
                filled: 0,
            },
        };
    }

    /// The owner set the reserve. What is counted now does not change it.
    pub fn keep_reserve(&mut self) {
        if let Some(episode) = self.episode_mut() {
            episode.keep_reserve = true;
        }
    }

    /// One reading of the level. Returns the litres to learn when the tank was
    /// filled: the engine stands and two readings are clearly above empty.
    pub fn level(&mut self, pct: f64, time: f64, engine_stands: bool) -> Option<f64> {
        if !(0.0..=100.0).contains(&pct) || self.last.is_some_and(|(_, t)| t == time) {
            return None;
        }
        let before = self.last.replace((pct, time));
        let above = pct - self.empty_pct;
        match &mut self.level {
            Level::Unseen if above > 0.0 => self.level = Level::Above,
            Level::Unseen => {
                self.level = Level::Empty {
                    episode: None,
                    sure: false,
                    filled: 0,
                };
            }
            Level::Above if above <= 0.0 => {
                let followed = before.is_some_and(|(b, _)| b - self.empty_pct <= LONGEST_FALL);
                self.level = Level::Empty {
                    episode: followed.then(|| Episode::new(time)),
                    sure: false,
                    filled: 0,
                };
            }
            Level::Above => {}
            Level::Empty { sure, filled, .. } => {
                if above <= 0.0 {
                    *sure = true;
                    *filled = 0;
                } else if above < REFUEL_RISE {
                    *filled = 0;
                } else if !*sure {
                    self.level = Level::Above;
                } else if !engine_stands {
                    *filled = 0;
                } else {
                    *filled += 1;
                    if *filled >= 2 {
                        let learned = self.measured();
                        self.level = Level::Above;
                        return learned;
                    }
                }
            }
        }
        None
    }

    pub fn fuel(&mut self, added: Increment) {
        if let Some(e) = self.episode_mut() {
            e.fuel_gap |= added.from > e.fuel_until + SAME_TIME;
            e.fuel_l += e.part(added);
            e.fuel_until = e.fuel_until.max(added.to);
        }
    }

    pub fn distance(&mut self, added: Increment) {
        if let Some(e) = self.episode_mut() {
            e.distance_gap |= added.from > e.distance_until + SAME_TIME;
            e.distance_km += e.part(added);
            e.distance_until = e.distance_until.max(added.to);
        }
    }

    /// Fuel was used that nobody counted. What is counted goes on for the
    /// reserve, where it is a lower bound.
    pub fn fuel_gap(&mut self) {
        if let Some(e) = self.episode_mut() {
            e.fuel_gap = true;
        }
    }

    pub fn distance_gap(&mut self) {
        if let Some(e) = self.episode_mut() {
            e.distance_gap = true;
        }
    }

    /// The measurement stops while the connection stays. What the car uses
    /// meanwhile is not known, and neither is when a level above empty falls.
    pub fn pause(&mut self) {
        self.fuel_gap();
        self.distance_gap();
        if matches!(self.level, Level::Above) {
            self.level = Level::Unseen;
            self.last = None;
        }
    }

    /// The connection ends. Returns the litres to learn.
    pub fn end(&mut self) -> Option<f64> {
        let learned = self.measured();
        self.level = Level::Unseen;
        self.last = None;
        learned
    }

    /// Fuel used below empty in litres, as a negative number.
    pub fn fuel_below_empty(&self) -> Option<f64> {
        match &self.level {
            Level::Above => Some(0.0),
            Level::Empty {
                episode: Some(e), ..
            } if !e.fuel_gap => Some(0.0 - e.fuel_l),
            _ => None,
        }
    }

    pub fn distance_below_empty(&self) -> Option<f64> {
        match &self.level {
            Level::Above => Some(0.0),
            Level::Empty {
                episode: Some(e), ..
            } if !e.distance_gap => Some(e.distance_km),
            _ => None,
        }
    }

    /// Whether the level reached empty while it was watched.
    pub fn counting(&self) -> bool {
        matches!(
            self.level,
            Level::Empty {
                episode: Some(_),
                ..
            }
        )
    }

    fn measured(&self) -> Option<f64> {
        match &self.level {
            Level::Empty {
                episode: Some(e),
                sure: true,
                ..
            } if !e.keep_reserve && e.fuel_l > 0.0 => Some(e.fuel_l),
            _ => None,
        }
    }

    fn episode_mut(&mut self) -> Option<&mut Episode> {
        match &mut self.level {
            Level::Empty { episode, .. } => episode.as_mut(),
            _ => None,
        }
    }
}

impl Episode {
    fn new(start: f64) -> Self {
        Self {
            start,
            fuel_l: 0.0,
            fuel_until: start,
            fuel_gap: false,
            distance_km: 0.0,
            distance_until: start,
            distance_gap: false,
            keep_reserve: false,
        }
    }

    /// The part of an interval after the level reached empty.
    fn part(&self, added: Increment) -> f64 {
        let whole = added.to - added.from;
        let counted = added.to - added.from.max(self.start);
        if whole <= 0.0 || counted <= 0.0 {
            return 0.0;
        }
        added.amount * (counted / whole)
    }
}

/// The reserve after an episode: the most this tank ever gave below empty.
/// More than the tank holds cannot be right and changes nothing.
pub fn learned_reserve(
    saved_l: Option<f64>,
    measured_l: f64,
    tank_capacity_l: Option<f64>,
) -> Option<f64> {
    let usable = measured_l.is_finite()
        && measured_l > saved_l.unwrap_or(0.0)
        && tank_capacity_l.is_none_or(|tank| measured_l <= tank);
    usable.then_some(measured_l)
}

/// Estimate of the reserve that is left, in litres, never below 0.
pub fn compute_reserve_remaining(
    reserve_l: Option<f64>,
    fuel_below_empty_l: Option<f64>,
) -> Option<f64> {
    let reserve = reserve_l.filter(|r| r.is_finite() && *r >= 0.0)?;
    let used = fuel_below_empty_l.filter(|u| u.is_finite())?;
    Some((reserve + used).max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inc(from: f64, to: f64, amount: f64) -> Increment {
        Increment { from, to, amount }
    }

    #[test]
    fn a_pause_hides_the_count_and_keeps_it_for_the_reserve() {
        let mut b = empty_since_ten();
        b.fuel(inc(10.0, 20.0, 0.5));
        b.pause();
        b.fuel(inc(50.0, 60.0, 0.25));
        assert_eq!(b.fuel_below_empty(), None);
        assert_eq!(b.end(), Some(0.75));
        // Empty only after the pause: since when is not known.
        b.level(2.0, 100.0, false);
        b.pause();
        b.level(0.0, 200.0, false);
        b.level(0.0, 210.0, false);
        b.fuel(inc(200.0, 210.0, 0.5));
        assert_eq!((b.fuel_below_empty(), b.end()), (None, None));
    }

    /// Above empty at 0 s, empty at 10 s and still at 20 s.
    fn empty_since_ten() -> BelowEmpty {
        let mut tank = BelowEmpty::default();
        tank.level(2.0, 0.0, false);
        tank.level(0.0, 10.0, false);
        tank.level(0.0, 20.0, false);
        tank
    }

    #[test]
    fn counts_start_at_the_crossing_and_an_interval_across_it_counts_in_part() {
        let mut tank = BelowEmpty::default();
        assert_eq!(tank.fuel_below_empty(), None);
        tank.level(2.0, 0.0, false);
        assert_eq!(tank.fuel_below_empty(), Some(0.0));
        assert_eq!(tank.distance_below_empty(), Some(0.0));
        tank.fuel(inc(0.0, 8.0, 5.0));
        tank.level(0.0, 10.0, false);
        tank.fuel(inc(8.0, 12.0, 4.0));
        tank.fuel(inc(12.0, 14.0, 1.0));
        tank.distance(inc(5.0, 15.0, 1.0));
        assert_eq!(tank.fuel_below_empty(), Some(-3.0));
        assert_eq!(tank.distance_below_empty(), Some(0.5));
    }

    #[test]
    fn a_connection_that_begins_empty_knows_nothing() {
        let mut tank = BelowEmpty::default();
        tank.level(0.0, 0.0, false);
        tank.level(0.0, 1.0, false);
        tank.fuel(inc(0.0, 5.0, 1.0));
        assert_eq!(tank.fuel_below_empty(), None);
        assert_eq!(tank.end(), None);
    }

    #[test]
    fn one_wrong_reading_starts_nothing_that_lasts() {
        let mut tank = BelowEmpty::default();
        tank.level(0.0, 0.0, false);
        tank.level(60.0, 1.0, false);
        assert_eq!(tank.fuel_below_empty(), Some(0.0));
        tank.level(0.0, 2.0, false);
        assert_eq!(tank.fuel_below_empty(), None);
        tank.level(60.0, 3.0, false);
        assert_eq!(tank.fuel_below_empty(), Some(0.0));
        // A sender that fails at 60 % and stays at 0 is not an empty tank.
        tank.level(0.0, 4.0, false);
        tank.level(0.0, 5.0, false);
        tank.fuel(inc(5.0, 500.0, 20.0));
        assert_eq!(tank.fuel_below_empty(), None);
        assert_eq!(tank.end(), None);
    }

    #[test]
    fn only_filling_with_the_engine_off_ends_the_count() {
        let mut tank = empty_since_ten();
        tank.fuel(inc(10.0, 20.0, 1.5));
        // Running engine, then a slosh at a red light, then one reading only.
        tank.level(40.0, 21.0, false);
        tank.level(40.0, 22.0, false);
        tank.level(1.0, 23.0, true);
        tank.level(1.0, 24.0, true);
        tank.level(40.0, 25.0, true);
        assert_eq!(tank.fuel_below_empty(), Some(-1.5));
        // The same reading twice is one reading.
        assert_eq!(tank.level(40.0, 25.0, true), None);
        assert_eq!(tank.level(40.0, 26.0, true), Some(1.5));
        assert_eq!(tank.fuel_below_empty(), Some(0.0));
    }

    #[test]
    fn a_gap_hides_the_fuel_but_not_the_distance_and_still_teaches() {
        let mut tank = empty_since_ten();
        tank.fuel(inc(10.0, 20.0, 1.0));
        tank.distance(inc(10.0, 20.0, 2.0));
        tank.fuel(inc(50.0, 60.0, 2.0));
        tank.distance(inc(20.0, 60.0, 3.0));
        assert_eq!(tank.fuel_below_empty(), None);
        assert_eq!(tank.distance_below_empty(), Some(5.0));
        assert_eq!(tank.end(), Some(3.0));
        assert_eq!(tank.end(), None, "learned once");
    }

    #[test]
    fn a_new_empty_reading_ends_the_count_without_learning() {
        let mut tank = empty_since_ten();
        tank.fuel(inc(10.0, 20.0, 1.0));
        tank.set_empty_reading(3.0);
        assert_eq!(tank.fuel_below_empty(), None);
        assert_eq!(tank.end(), None);
        tank.level(5.0, 30.0, false);
        tank.level(3.0, 40.0, false);
        assert!(tank.counting());
    }

    #[test]
    fn a_reserve_the_owner_set_stays() {
        let mut tank = empty_since_ten();
        tank.fuel(inc(10.0, 20.0, 4.0));
        tank.keep_reserve();
        assert_eq!(tank.fuel_below_empty(), Some(-4.0));
        assert_eq!(tank.end(), None);
    }

    #[test]
    fn the_reserve_only_grows_and_fits_the_tank() {
        assert_eq!(learned_reserve(None, 3.0, None), Some(3.0));
        assert_eq!(learned_reserve(Some(3.0), 5.0, Some(50.0)), Some(5.0));
        assert_eq!(learned_reserve(Some(5.0), 2.0, Some(50.0)), None);
        assert_eq!(learned_reserve(None, 60.0, Some(50.0)), None);
        assert_eq!(learned_reserve(None, 0.0, None), None);
    }

    #[test]
    fn what_is_left_never_goes_below_zero() {
        assert_eq!(compute_reserve_remaining(Some(5.0), Some(-3.0)), Some(2.0));
        assert_eq!(compute_reserve_remaining(Some(5.0), Some(-6.0)), Some(0.0));
        assert_eq!(compute_reserve_remaining(None, Some(-3.0)), None);
        assert_eq!(compute_reserve_remaining(Some(5.0), None), None);
    }
}

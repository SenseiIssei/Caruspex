// Control units on 29-bit CAN that answer no question of their own for some
// seconds after every request to all units at once. Measured on a Fiat Doblo
// (issue 427): the engine is silent for 5.2 to 5.6 s, the body computer answers at
// once. Standard values are such requests, so beside them a manufacturer value
// of that unit never comes. Only what a unit does decides: one that answers
// right after such a request is left alone for good.
use std::time::Duration;

use caruspex_i18n::l;
use caruspex_record::{CustomPid, CustomReading, DirectAsk, single_unit};

use super::clock::WorkerInstant;
use super::{Worker, clock};

pub(super) const WINDOW: Duration = caruspex_link::QUIET_UNITS;
/// An answer before this shows that a unit is not silent. Not much shorter: over
/// a slow adapter a question to one unit alone takes more than a second.
const NOT_SILENT: Duration = Duration::from_millis(4500);
/// Beside standard values a silent unit is asked again this often: it may
/// have been switched off, or be another car's by now.
const AGAIN: Duration = Duration::from_secs(10);
/// Questions without an answer that count, not a single lost frame.
pub(super) const MISSES: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Unknown,
    /// Answers soon after a request to all, or never.
    Ordinary,
    /// No answer yet, and every question came too soon to tell why.
    Suspected,
    /// Silent after a request to all, and there when left alone.
    Silent,
}

struct Unit {
    id: u32,
    kind: Kind,
    /// Questions without an answer, soon after a request to all and later.
    soon: u8,
    later: u8,
    asked: Option<WorkerInstant>,
}

#[derive(Default)]
pub(super) struct Silence {
    units: Vec<Unit>,
    /// Units that gave no answer in the last round, which says nothing yet:
    /// they may only be silent after a request to all.
    unheard: Vec<u32>,
    /// The next tick of the live loop has nothing to ask before this.
    pub(super) pause: Option<WorkerInstant>,
}

impl Silence {
    /// Another connection, perhaps another car.
    pub(super) fn forget(&mut self) {
        self.units.clear();
        self.unheard.clear();
        self.pause = None;
    }

    /// A new measurement asks every unit at once.
    pub(super) fn new_measurement(&mut self) {
        self.pause = None;
        for unit in &mut self.units {
            unit.asked = None;
        }
    }

    #[cfg(test)]
    pub(super) fn known(&self) -> usize {
        self.units.len()
    }

    #[cfg(test)]
    pub(super) fn silent(&self) -> bool {
        self.units.iter().any(|u| u.kind == Kind::Silent)
    }

    /// The questions of one round, `alone` without standard values beside it.
    fn note(&mut self, asks: &[DirectAsk], alone: bool) {
        let at_once = |a: &DirectAsk| a.over.is_some_and(|t| t < NOT_SILENT);
        for ask in asks {
            let later = ask.sent.is_none_or(|t| t >= WINDOW);
            let heard = |a: &DirectAsk| a.answered && a.unit == ask.unit && at_once(a);
            let ordinary = |u: &Unit| u.id == ask.unit && u.kind == Kind::Ordinary;
            if !ask.answered
                && !later
                && !asks.iter().any(heard)
                && !self.units.iter().any(ordinary)
            {
                self.unheard.push(ask.unit);
            }
            // A unit that answers another question of the round is not
            // silent, it only has nothing to say to this one.
            let spoke = |a: &DirectAsk| a.answered && a.unit == ask.unit;
            if !ask.answered && asks.iter().any(spoke) {
                continue;
            }
            let at = self.units.iter().position(|u| u.id == ask.unit);
            let at = at.unwrap_or_else(|| {
                self.units.push(Unit {
                    id: ask.unit,
                    kind: Kind::Unknown,
                    soon: 0,
                    later: 0,
                    asked: None,
                });
                self.units.len() - 1
            });
            let unit = &mut self.units[at];
            unit.asked = Some(clock::worker_now());
            let soon = ask.over.is_some_and(|t| t < WINDOW);
            match (ask.answered, unit.kind) {
                (_, Kind::Ordinary) => {}
                (true, _) if at_once(ask) => unit.kind = Kind::Ordinary,
                // A later answer can come from a silent unit as well, also
                // beside standard values: when they have only just been
                // chosen, or when a round takes that long.
                (true, Kind::Silent) => {}
                (true, Kind::Suspected) if alone => unit.kind = Kind::Silent,
                (true, _) => {
                    unit.kind = Kind::Unknown;
                    unit.soon = 0;
                    unit.later = 0;
                }
                (false, Kind::Silent) => {}
                (false, _) if soon => {
                    unit.soon = unit.soon.saturating_add(1);
                    if unit.soon >= MISSES {
                        unit.kind = Kind::Suspected;
                    }
                }
                (false, _) if later => {
                    unit.later = unit.later.saturating_add(1);
                    if unit.later >= MISSES {
                        unit.kind = Kind::Ordinary;
                    }
                }
                (false, _) => {}
            }
        }
    }

    /// That this value did not come in the last round is no sign that the car
    /// does not have it.
    pub(super) fn unheard(&self, pid: &CustomPid) -> bool {
        single_unit(pid).is_some_and(|id| self.unheard.contains(&id))
    }

    fn unit(&self, pid: &CustomPid) -> Option<&Unit> {
        let id = single_unit(pid)?;
        self.units
            .iter()
            .find(|u| u.id == id && matches!(u.kind, Kind::Suspected | Kind::Silent))
    }
}

impl Worker {
    /// What this round asks of these manufacturer values. Without standard
    /// values beside them a silent unit gets one question after a request to
    /// all, in case it is not silent after all, and is then left alone until
    /// it answers again. Beside them it is asked now and then, so that it does
    /// not take half of their rounds. Everything else is asked as always.
    pub(super) fn without_silent_units(&mut self, mut keys: Vec<i32>) -> Vec<i32> {
        self.silence.pause = None;
        let known = |u: &Unit| matches!(u.kind, Kind::Suspected | Kind::Silent);
        if keys.is_empty() || !self.silence.units.iter().any(known) {
            return keys;
        }
        let since = self.elm.since_broadcast();
        let Some(since) = since.filter(|&t| t < WINDOW) else {
            return keys;
        };
        let now = clock::worker_now();
        let alone = self.poll_pids.is_empty();
        let mut tried = Vec::new();
        keys.retain(|&key| {
            if !self.custom_poll_keys.contains(&key) {
                return true; // stands in for a standard value
            }
            let pid = self.find_custom(key);
            let Some(unit) = pid.as_ref().and_then(|p| self.silence.unit(p)) else {
                return true;
            };
            if alone && unit.kind == Kind::Silent {
                let first = unit
                    .asked
                    .is_none_or(|t| now.saturating_duration_since(t) >= since);
                let ask = first && !tried.contains(&unit.id);
                tried.push(unit.id);
                ask
            } else if alone {
                true
            } else {
                unit.asked
                    .is_none_or(|t| now.saturating_duration_since(t) >= AGAIN)
            }
        });
        if keys.is_empty() && alone {
            // The look for new fault codes comes as punctually as ever.
            let end = now + (WINDOW - since);
            self.silence.pause = Some(self.next_fault_look().map_or(end, |t| t.clamp(now, end)));
        }
        keys
    }

    /// What the control units did in this round, and beside standard values
    /// why there is none of a silent unit instead of an empty line.
    pub(super) fn note_direct(
        &mut self,
        asks: &[DirectAsk],
        list: &[CustomPid],
        readings: &mut [CustomReading],
    ) {
        self.silence.unheard.clear();
        if self.interrupted() || self.elm.known_lost() || self.elm.silent() {
            return;
        }
        let alone = self.poll_pids.is_empty();
        self.silence.note(asks, alone);
        if alone || !self.poll_timer.active {
            return;
        }
        for (pid, r) in list.iter().zip(readings) {
            if r.ok || r.answered || r.no_value || r.withheld {
                continue;
            }
            let Some(unit) = self.silence.unit(pid) else {
                continue;
            };
            r.withheld = true;
            r.error = if unit.kind == Kind::Silent {
                l(
                    "Dieses Steuergerät schweigt nach jeder Standardabfrage einige Sekunden: Bitte nur Herstellerwerte auswählen, dann kommt der Wert.",
                    "This control unit stays silent for some seconds after every standard request: please choose manufacturer values only, then the value comes.",
                )
            } else {
                l(
                    "Neben Standardwerten antwortet dieses Steuergerät nicht: Bitte einmal nur Herstellerwerte auswählen, manche schweigen nach jeder Standardabfrage.",
                    "This control unit does not answer beside standard values: please try manufacturer values only, some stay silent after every standard request.",
                )
            }
            .to_string();
        }
    }
}

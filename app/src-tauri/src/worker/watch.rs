// New fault codes while values are being read, for who switches it on. A
// control unit notices many faults long before it lights the lamp and keeps
// them as pending codes (SAE J1979 mode 07). Every 30 seconds one tick of the
// live loop asks for them, and a code that was not there before is reported
// at once. There is no timer of its own: switched off or without a running
// measurement nothing is asked.
use std::time::Duration;

use caruspex_i18n::l;
use caruspex_protocols::Fault;
use serde_json::json;

use super::clock::WorkerInstant;
use super::convert::{fault_row, is_permanent_kind, status_row};
use super::faults::with_brand_texts;
use super::{Worker, clock};
use crate::rows::FaultRow;
use crate::texts::args;

pub(super) const LOOK_EVERY: Duration = Duration::from_secs(30);

pub(super) struct FaultWatch {
    /// The codes already seen on this connection. A reading only adds to
    /// them, so one that brought less than the last reports nothing twice.
    known: Vec<String>,
    /// The first whole answer was taken: what comes on top of it is new.
    started: bool,
    /// When the car was last asked for its codes.
    last: Option<WorkerInstant>,
    /// The running measurement leaves room for a look (not while the
    /// acceleration is timed).
    pub(super) allowed: bool,
    /// The last look brought no whole answer, and the interface knows it.
    unread: bool,
    /// The connection came back by itself: the next reading of the fault
    /// memory may show a code from the gap.
    after_break: bool,
    /// The VIN of the car all this is about, empty until it was read.
    pub(super) vin: String,
    /// Time between two looks (shorter in tests).
    pub(super) every: Duration,
    /// Set when the connection ended. Only a connection that comes back by
    /// itself takes it up again.
    before_break: Option<BeforeBreak>,
}

/// The codes and the car of a connection that ended.
struct BeforeBreak {
    known: Vec<String>,
    last: Option<WorkerInstant>,
    vin: String,
}

impl Default for FaultWatch {
    fn default() -> Self {
        Self {
            known: Vec::new(),
            started: false,
            last: None,
            allowed: false,
            unread: false,
            after_break: false,
            vin: String::new(),
            every: LOOK_EVERY,
            before_break: None,
        }
    }
}

impl FaultWatch {
    fn due(&self, now: WorkerInstant) -> bool {
        self.allowed
            && self
                .last
                .is_none_or(|t| now.saturating_duration_since(t) >= self.every)
    }

    /// The codes nobody has seen yet; they count as seen from now on. By the
    /// code alone: pending first and confirmed later is one fault.
    fn news(&mut self, codes: impl IntoIterator<Item = Fault>) -> Vec<Fault> {
        let mut new = Vec::new();
        for fault in codes {
            if !self.known.contains(&fault.code) {
                self.known.push(fault.code.clone());
                new.push(fault);
            }
        }
        new
    }

    /// The fault memory was read and shown. A code that is only permanent
    /// (mode 0A) stays there after clearing until its monitor has passed;
    /// when such a fault comes back as pending, that is news. Returns what
    /// came up while the connection was gone.
    pub(super) fn remember(&mut self, shown: &[Fault]) -> Vec<Fault> {
        let new = self.news(
            shown
                .iter()
                .filter(|f| !is_permanent_kind(&f.kind))
                .cloned(),
        );
        if !self.started {
            return Vec::new();
        }
        self.last = Some(clock::worker_now());
        if std::mem::take(&mut self.after_break) {
            new
        } else {
            Vec::new()
        }
    }

    /// Cleared: a code that comes back is news again.
    pub(super) fn cleared(&mut self) {
        self.known.clear();
    }

    /// One control unit was cleared. The next look notes what the car still
    /// has without an alarm; what comes after it is news.
    pub(super) fn unit_cleared(&mut self) {
        self.cleared();
        self.started = false;
        self.last = None;
    }

    /// Switched on again later it starts anew. True if the interface still
    /// says that nothing could be read.
    pub(super) fn switched_off(&mut self) -> bool {
        self.before_break = None;
        self.started = false;
        self.last = None;
        std::mem::take(&mut self.unread)
    }

    /// The connection ended: what remains is only for an automatic
    /// reconnection to the same car.
    pub(super) fn connection_ended(&mut self) {
        if self.started {
            self.before_break = Some(BeforeBreak {
                known: std::mem::take(&mut self.known),
                last: self.last,
                vin: std::mem::take(&mut self.vin),
            });
            self.started = false;
            self.last = None;
            self.unread = false;
            self.after_break = false;
        } else {
            let before = self.before_break.take();
            self.start_over();
            self.before_break = before;
        }
    }

    /// A first whole reading of the fault memory was taken.
    #[cfg(test)]
    pub(super) fn start_for_test(&mut self) {
        self.started = true;
    }

    /// Whether codes of an ended connection wait for an automatic return.
    #[cfg(test)]
    pub(super) fn has_before_break(&self) -> bool {
        self.before_break.is_some()
    }

    /// Nothing comes back by itself any more.
    pub(super) fn forget_before_break(&mut self) {
        self.before_break = None;
    }

    /// Nothing known, no start: for another car or connection.
    pub(super) fn start_over(&mut self) {
        *self = Self {
            allowed: self.allowed,
            every: self.every,
            ..Self::default()
        };
    }

    /// A lost connection came back by itself: what is known stays if
    /// it is the same car (`car_is`).
    pub(super) fn came_back(&mut self) {
        if let Some(before) = self.before_break.take() {
            self.known = before.known;
            self.last = before.last;
            self.vin = before.vin;
            self.started = true;
        }
        self.unread = false;
        self.after_break = self.started;
        if !self.started {
            // Nothing to go on with: the next reading fills it again.
            self.known.clear();
        }
    }

    /// The VIN was read, empty if the car did not tell it. Codes of another
    /// car are no news, so for that the watch starts anew. After a break the
    /// same car has to show itself by its VIN.
    pub(super) fn car_is(&mut self, vin: &str) {
        let vin = vin.trim();
        let same = if self.after_break {
            !vin.is_empty() && vin == self.vin
        } else {
            vin.is_empty() || self.vin.is_empty() || vin == self.vin
        };
        if !same {
            self.start_over();
        }
        if !vin.is_empty() {
            self.vin = vin.to_string();
        }
    }

    pub(super) fn after_break(&self) -> bool {
        self.after_break
    }
}

impl Worker {
    /// When the live loop looks for new fault codes the next time.
    pub(super) fn next_fault_look(&self) -> Option<WorkerInstant> {
        let on = self.settings.watch_faults && self.watch.allowed;
        on.then(|| {
            self.watch
                .last
                .map_or_else(clock::worker_now, |t| t + self.watch.every)
        })
    }

    /// Asks for the pending codes when it is time. True if this tick of the
    /// live loop went to it.
    pub(super) fn look_for_new_faults(&mut self) -> bool {
        let now = clock::worker_now();
        if !self.settings.watch_faults
            || !self.watch.due(now)
            || self.elm.listen_only()
            || self.elm.without_obd()
        {
            return false;
        }
        let answer = self.with_obd(|o| o.read_pending_faults());
        if self.interrupted() || self.elm.known_lost() {
            // Cut short by a job or a lost link: that says nothing about the
            // fault memory, and the next measurement asks again.
            return true;
        }
        self.watch.last = Some(now);
        // Silence, a refusal and half an answer are not "no faults": what is
        // known stays, and the interface says that nothing could be read.
        let (mut pending, whole) = answer.unwrap_or_default();
        with_brand_texts(&mut pending, self.code_family());
        self.tell_unread(!whole);
        if self.watch.started {
            // The codes in front of a gap are right, so they count.
            let new = self.watch.news(pending);
            self.report_new_faults(&new);
        } else if whole {
            // The start: these were there before. One the fault list does
            // not show yet goes into it, without an alarm.
            self.watch.started = true;
            let new = self.watch.news(pending);
            if !new.is_empty() {
                let rows: Vec<FaultRow> = new.iter().map(fault_row).collect();
                self.emit("new_faults", json!({ "rows": rows, "before": true }));
            }
        }
        true
    }

    /// Only a change goes to the interface and into the log.
    fn tell_unread(&mut self, unread: bool) {
        if self.watch.unread == unread {
            return;
        }
        self.watch.unread = unread;
        self.log(if unread {
            l(
                "Neue Fehlercodes lassen sich gerade nicht abfragen, der letzte Stand gilt weiter.",
                "New fault codes cannot be read right now, the last known state still stands.",
            )
        } else {
            l(
                "Neue Fehlercodes lassen sich wieder abfragen.",
                "New fault codes can be read again.",
            )
        });
        self.emit("fault_watch", json!({ "read": !unread }));
    }

    /// The fault memory was read and is shown, by whichever page: none of
    /// this is news later. Returns what came up while the connection was gone.
    pub(super) fn faults_shown(&mut self, faults: &[Fault]) -> Vec<Fault> {
        if self.watch.after_break() {
            // The adapter is back, not necessarily in the same car.
            let vin = self.read_car_vin();
            self.watch.car_is(&vin);
        }
        self.watch.remember(faults)
    }

    pub(super) fn report_new_faults(&mut self, new: &[Fault]) {
        if new.is_empty() {
            return;
        }
        for fault in new {
            self.log(args(
                l("Neuer Fehlercode: %1", "New fault code: %1"),
                &[&format!("{}, {}", fault.code, fault.text)],
            ));
        }
        // The lamp may have come on with it.
        let status = self.with_obd(|o| o.read_status());
        if status.valid {
            self.emit("status", json!({ "row": status_row(&status) }));
        }
        let rows: Vec<FaultRow> = new.iter().map(fault_row).collect();
        self.emit("new_faults", json!({ "rows": rows }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ended_connection_gives_the_watch_only_to_an_automatic_return() {
        let ended = || {
            let mut watch = FaultWatch {
                started: true,
                known: vec!["P0300".into()],
                vin: "CAR".into(),
                ..Default::default()
            };
            watch.connection_ended();
            assert!(watch.known.is_empty() && watch.vin.is_empty());
            watch
        };

        let mut watch = ended();
        // Closing twice keeps what the first end put aside.
        watch.connection_ended();
        watch.came_back();
        watch.car_is("CAR");
        assert_eq!(watch.known, ["P0300"]);
        assert!(watch.after_break());

        let mut watch = ended();
        watch.came_back();
        watch.car_is("OTHER");
        assert!(watch.known.is_empty());

        let mut watch = ended();
        watch.start_over();
        watch.came_back();
        assert!(watch.known.is_empty());

        let mut watch = ended();
        watch.forget_before_break();
        watch.came_back();
        assert!(watch.known.is_empty());

        let mut watch = ended();
        watch.switched_off();
        watch.came_back();
        assert!(watch.known.is_empty());
    }
}

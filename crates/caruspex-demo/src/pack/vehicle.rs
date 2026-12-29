//! The runtime of a vehicle pack: requests, signals and events.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::model::*;
use super::random::{derive, unit_at};
use super::schedule::{FuelScheduleRuntime, ScheduleGroundTruth};
use super::signal::{SignalCtx, encode_value, eval_named};
use crate::codec::{put_dtc, support_mask};

#[derive(Clone, Debug)]
pub enum Source {
    Can11(u16),
    Can29(u32),
    Legacy([u8; 3]),
}

#[derive(Clone, Debug)]
pub struct BusReply {
    pub source: Source,
    pub payload: Vec<u8>,
    pub delay_ms: f64,
    pub collision: Option<Collision>,
    pub raw_lines: Option<Vec<String>>,
}

/// What a reply produces: payload bytes, or raw lines printed as written.
#[derive(Clone, Debug)]
enum Rendered {
    Payload(Vec<u8>),
    Lines(Vec<String>),
}

/// True when a reply is fixed bytes, also when a sequence picks fixed bytes.
fn fixed_bytes(reply: &Reply) -> bool {
    match reply {
        Reply::Bytes(_) => true,
        Reply::Sequence { replies, .. } => replies.iter().any(fixed_bytes),
        _ => false,
    }
}

#[derive(Clone, Debug)]
struct UnitState {
    stored: Vec<String>,
    pending: Vec<String>,
    permanent: Vec<String>,
    silent_until: f64,
    delay_ms: f64,
}

#[derive(Clone, Debug)]
struct EventState {
    fired: u32,
    last_fire: f64,
    done: bool,
    draws: u64,
    seed: u64,
}

#[derive(Clone, Debug)]
pub struct PackRuntime {
    pub pack: Arc<VehiclePack>,
    pub seed: u64,
    pub request_count: u64,
    units: Vec<UnitState>,
    events: Vec<EventState>,
    overrides: BTreeMap<String, f64>,
    sequences: BTreeMap<String, usize>,
    /// How often each sequence signal was read, by signal name.
    signal_sequences: std::cell::RefCell<BTreeMap<String, usize>>,
    schedule: Option<std::cell::RefCell<FuelScheduleRuntime>>,
    processed_second: i64,
    pub disconnected_until: f64,
    pub cable_off: bool,
    /// The connection saw the pack disconnect, so the run may continue after
    /// the reconnect.
    pub ended_by_pack_disconnect: bool,
    pub pending_raw: Vec<String>,
    pub opened_protocol: Option<Protocol>,
    pub bus_init_sent: bool,
    engine_start: f64,
}

impl PackRuntime {
    pub fn new(pack: Arc<VehiclePack>, seed: u64, engine_start: f64) -> Self {
        let units = pack
            .units
            .iter()
            .map(|u| UnitState {
                stored: u.dtcs.stored.clone(),
                pending: u.dtcs.pending.clone(),
                permanent: u.dtcs.permanent.clone(),
                silent_until: f64::NEG_INFINITY,
                delay_ms: 0.0,
            })
            .collect();
        let events = pack
            .events
            .iter()
            .enumerate()
            .map(|(i, _)| EventState {
                fired: 0,
                last_fire: f64::NEG_INFINITY,
                done: false,
                draws: 0,
                seed: derive(seed, "event", &pack.id, i),
            })
            .collect();
        let schedule = pack.fuel_schedule.as_ref().map(|cfg| {
            std::cell::RefCell::new(FuelScheduleRuntime::new(cfg.clone(), seed, &pack.id))
        });
        PackRuntime {
            pack,
            seed,
            request_count: 0,
            units,
            events,
            overrides: BTreeMap::new(),
            sequences: BTreeMap::new(),
            signal_sequences: std::cell::RefCell::new(BTreeMap::new()),
            schedule,
            processed_second: 0,
            disconnected_until: f64::NEG_INFINITY,
            cable_off: false,
            ended_by_pack_disconnect: false,
            pending_raw: Vec::new(),
            opened_protocol: None,
            bus_init_sent: false,
            engine_start,
        }
    }

    pub fn lost(&mut self, t: f64) -> bool {
        self.advance_time(t);
        if !self.cable_off && t < self.disconnected_until {
            self.ended_by_pack_disconnect = true;
        }
        self.cable_off || t < self.disconnected_until
    }

    /// The protocol the adapter opened, or the pack's first protocol.
    fn active_protocol(&self) -> Protocol {
        self.opened_protocol.unwrap_or_else(|| self.pack.protocol())
    }

    fn ctx(&self, t: f64) -> SignalCtx<'_> {
        SignalCtx {
            t,
            request_count: self.request_count,
            seed: self.seed,
            engine_start: self.engine_start,
            overrides: &self.overrides,
            signals: &self.pack.signals,
            signal_sequences: &self.signal_sequences,
            schedule: self.schedule.as_ref(),
        }
    }

    pub fn signal(&self, name: &str, t: f64) -> f64 {
        eval_named(name, &self.ctx(t), 0)
    }

    /// Ground truth of the pack's fuel schedule, kept separate from OBD bus replies.
    pub fn fuel_schedule_truth(&self) -> Option<ScheduleGroundTruth> {
        self.schedule.as_ref().map(|s| s.borrow().ground_truth())
    }

    /// Start time of the next scheduled drive strictly after t.
    pub fn next_drive_start_after(&self, t: f64) -> Option<f64> {
        self.schedule
            .as_ref()
            .map(|s| s.borrow_mut().next_drive_start_after(t))
    }

    fn unit_index(&self, name: &str) -> Option<usize> {
        self.pack.units.iter().position(|u| u.name == name)
    }

    fn apply(&mut self, index: usize, t: f64) {
        let action = self.pack.events[index].action.clone();
        match action {
            Action::Disconnect { seconds } => {
                self.disconnected_until = t + seconds;
            }
            Action::CableOff => self.cable_off = true,
            Action::Dtc {
                unit,
                add_stored,
                add_pending,
                remove,
            } => {
                if let Some(i) = self.unit_index(&unit) {
                    let state = &mut self.units[i];
                    if let Some(code) = add_stored
                        && !state.stored.contains(&code)
                    {
                        state.stored.push(code);
                    }
                    if let Some(code) = add_pending
                        && !state.pending.contains(&code)
                    {
                        state.pending.push(code);
                    }
                    if let Some(code) = remove {
                        state.stored.retain(|c| c != &code);
                        state.pending.retain(|c| c != &code);
                    }
                }
            }
            Action::Silence { unit, seconds } => {
                if let Some(i) = self.unit_index(&unit) {
                    self.units[i].silent_until = t + seconds;
                }
            }
            Action::Delay { unit, ms } => {
                if let Some(i) = self.unit_index(&unit) {
                    self.units[i].delay_ms = ms;
                }
            }
            Action::SetSignal { signal, value } => {
                self.overrides.insert(signal, value);
            }
            Action::RawLine(line) => self.pending_raw.push(line),
        }
        let state = &mut self.events[index];
        state.fired += 1;
        state.last_fire = t;
        if let Some(max) = self.pack.events[index].max_times
            && state.fired >= max
        {
            state.done = true;
        }
    }

    fn eligible(&self, index: usize, t: f64) -> bool {
        let event = &self.pack.events[index];
        let state = &self.events[index];
        if state.done {
            return false;
        }
        if t < event.after_s || t >= event.before_s {
            return false;
        }
        if state.fired > 0 && t < state.last_fire + event.cooldown_s {
            return false;
        }
        true
    }

    fn draw(&mut self, index: usize) -> f64 {
        let state = &mut self.events[index];
        let value = unit_at(state.seed, state.draws);
        state.draws += 1;
        value
    }

    /// Returns the earliest scheduled simulator event strictly after `t`
    /// (or at `t` if an `AtS` event has not yet fired).
    pub fn next_event_after(&self, t: f64) -> Option<f64> {
        fn update_min(best: &mut Option<f64>, at: f64, t: f64, inclusive: bool) {
            if at.is_finite() && (if inclusive { at >= t } else { at > t }) {
                *best = Some(match *best {
                    Some(cur) => cur.min(at),
                    None => at,
                });
            }
        }
        let mut best: Option<f64> = None;

        for (i, event) in self.pack.events.iter().enumerate() {
            if self.events[i].done {
                continue;
            }
            match event.trigger {
                Trigger::AtS(at) => update_min(&mut best, at, t, true),
                Trigger::RatePerMinute(_) => {
                    let next_tick = ((self.processed_second + 1) as f64).max(event.after_s);
                    if next_tick < event.before_s {
                        update_min(&mut best, next_tick, t, false);
                    }
                }
                Trigger::AtRequest(_) | Trigger::ChancePerRequest(_) => {}
            }
        }

        if self.disconnected_until.is_finite() {
            update_min(&mut best, self.disconnected_until, t, false);
        }

        fn scan_steps(sig: &Signal, t: f64, best: &mut Option<f64>) {
            match sig {
                Signal::Steps { base, steps } => {
                    if let Some(b) = base
                        && let SignalOrName::Signal(inner) = b.as_ref()
                    {
                        scan_steps(inner, t, best);
                    }
                    for &(at_s, _) in steps {
                        update_min(best, at_s, t, false);
                    }
                }
                Signal::Chain { base, then, .. } => {
                    scan_steps(base, t, best);
                    for m in then {
                        if let Modifier::Steps { steps } = m {
                            for &(at_s, _) in steps {
                                update_min(best, at_s, t, false);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        for sig in self.pack.signals.values() {
            scan_steps(sig, t, &mut best);
        }

        best
    }

    /// Evaluates every signal in the pack at time `t` without incrementing
    /// `request_count`, for test assertions.
    pub fn ground_truth(&mut self, t: f64) -> BTreeMap<String, f64> {
        self.advance_time(t);
        let mut out = BTreeMap::new();
        let ctx = self.ctx(t);
        for name in self.pack.signals.keys() {
            out.insert(name.clone(), eval_named(name, &ctx, 0));
        }
        out
    }

    /// Sets a signal override directly (used by the test harness).
    pub fn set_signal_override(&mut self, signal: String, value: f64) {
        self.overrides.insert(signal, value);
    }

    /// Process one-second ticks up to time `t`.
    pub fn advance_time(&mut self, t: f64) {
        let target = t.floor() as i64;
        while self.processed_second < target {
            self.processed_second += 1;
            let tick_t = self.processed_second as f64;
            self.fire_deterministic_time(tick_t);
            for i in 0..self.pack.events.len() {
                if let Trigger::RatePerMinute(rate) = self.pack.events[i].trigger {
                    let p = 1.0 - (-rate / 60.0).exp();
                    let roll = self.draw(i);
                    if roll < p && self.eligible(i, tick_t) {
                        self.apply(i, tick_t);
                    }
                }
            }
        }
        self.fire_deterministic_time(t);
    }

    fn fire_deterministic_time(&mut self, t: f64) {
        for i in 0..self.pack.events.len() {
            if let Trigger::AtS(at) = self.pack.events[i].trigger
                && !self.events[i].done
                && t >= at
            {
                self.apply(i, t);
                self.events[i].done = true;
            }
        }
        for i in 0..self.pack.events.len() {
            if let Trigger::ChancePerRequest(p) = self.pack.events[i].trigger {
                let roll = self.draw(i);
                if roll < p && self.eligible(i, t) {
                    self.apply(i, t);
                }
            }
        }
    }

    fn on_request(&mut self, t: f64) {
        self.advance_time(t);
        self.request_count += 1;
        let count = self.request_count;
        for i in 0..self.pack.events.len() {
            if let Trigger::AtRequest(at) = self.pack.events[i].trigger
                && !self.events[i].done
                && count >= at
            {
                self.apply(i, t);
                self.events[i].done = true;
            }
        }
    }

    fn next_sequence(&mut self, key: &str, len: usize, repeat: bool) -> Option<usize> {
        if len == 0 {
            return None;
        }
        let slot = self.sequences.entry(key.to_string()).or_insert(0);
        let index = *slot;
        if index >= len {
            if repeat {
                *slot = 1;
                return Some(0);
            }
            return Some(len - 1);
        }
        *slot = index + 1;
        Some(index)
    }

    /// Renders a reply in the one form it produces: payload bytes, or raw
    /// lines. Raw lines come out of a sequence the same way as from a
    /// top-level rule. None means no answer (NO DATA).
    fn render_reply(&mut self, reply: &Reply, key: &str, t: f64) -> Option<Rendered> {
        match reply {
            Reply::Bytes(b) | Reply::Negative(b) => Some(Rendered::Payload(b.clone())),
            Reply::NoData | Reply::None => None,
            Reply::Lines(lines) => {
                if lines.is_empty() {
                    None
                } else {
                    Some(Rendered::Lines(lines.clone()))
                }
            }
            Reply::Signal {
                prefix,
                signal,
                encode,
            } => {
                let value = self.signal(signal, t);
                let mut out = prefix.clone();
                out.extend(encode_value(value, *encode));
                Some(Rendered::Payload(out))
            }
            Reply::Sequence { replies, repeat } => {
                let index = self.next_sequence(key, replies.len(), *repeat)?;
                let chosen = replies[index].clone();
                self.render_reply(&chosen, &format!("{key}/{index}"), t)
            }
        }
    }

    fn source_of(&self, protocol: Protocol, unit: &Unit) -> Source {
        if protocol.is_legacy() {
            let mut h = [0u8; 3];
            for (i, b) in unit.response_header.iter().take(3).enumerate() {
                h[i] = *b;
            }
            Source::Legacy(h)
        } else if protocol.is_can29() {
            let mut id = 0u32;
            for b in &unit.response_header {
                id = (id << 8) | *b as u32;
            }
            Source::Can29(id)
        } else {
            let mut id = 0u16;
            for b in &unit.response_header {
                id = (id << 8) | *b as u16;
            }
            Source::Can11(id & 0x7FF)
        }
    }

    fn header_matches(stored: &[u8], wanted: &[u8]) -> bool {
        if stored == wanted {
            return true;
        }
        // CAN 11 bit headers are compared on the low 11 bits.
        if stored.len() == 2 && wanted.len() == 2 {
            let a = (((stored[0] as u16) << 8) | stored[1] as u16) & 0x7FF;
            let b = (((wanted[0] as u16) << 8) | wanted[1] as u16) & 0x7FF;
            return a == b;
        }
        false
    }

    fn is_functional(&self, protocol: Protocol, header: &[u8]) -> bool {
        let functional = protocol.functional_header();
        if Self::header_matches(header, &functional) {
            return true;
        }
        // The adapter starts with 7DF. On a legacy bus that still means the
        // functional request until ATSH selects something else.
        protocol.is_legacy() && header == [0x07, 0xDF]
    }

    /// Answer one diagnostic request.
    pub fn request(
        &mut self,
        protocol: Protocol,
        header: &[u8],
        data: &[u8],
        t: f64,
    ) -> Vec<BusReply> {
        self.on_request(t);
        if data.is_empty() {
            return Vec::new();
        }
        let functional = self.is_functional(protocol, header);
        let mut replies = Vec::new();
        for i in 0..self.pack.units.len() {
            if t < self.units[i].silent_until {
                continue;
            }
            let unit = self.pack.units[i].clone();
            let addressed = Self::header_matches(header, &unit.request_header);
            let rule_header = unit.requests.iter().any(|rule| {
                rule.header
                    .as_ref()
                    .is_some_and(|wanted| Self::header_matches(header, wanted))
            });
            let hears = addressed || rule_header || (functional && unit.functional);
            if !hears {
                continue;
            }
            if let Some(reply) = self.answer_unit(i, &unit, protocol, header, data, t) {
                replies.push(reply);
            }
        }
        replies
    }

    fn answer_unit(
        &mut self,
        index: usize,
        unit: &Unit,
        protocol: Protocol,
        header: &[u8],
        data: &[u8],
        t: f64,
    ) -> Option<BusReply> {
        let physical = Self::header_matches(header, &unit.request_header);
        let delay = self.units[index].delay_ms;
        let source = self.source_of(protocol, unit);
        let collision = unit.collision;

        // A request that is defined only for another header is not answered
        // here, not even with a negative response.
        let defined_elsewhere = unit.requests.iter().any(|rule| {
            rule.request == data
                && rule
                    .header
                    .as_ref()
                    .is_some_and(|wanted| !Self::header_matches(header, wanted))
        });
        let defined_here = unit.requests.iter().any(|rule| {
            rule.request == data
                && rule
                    .header
                    .as_ref()
                    .is_none_or(|wanted| Self::header_matches(header, wanted))
        });
        if defined_elsewhere && !defined_here {
            return None;
        }

        // Explicit request rules first.
        for (ri, rule) in unit.requests.iter().enumerate() {
            if rule.request != data {
                continue;
            }
            if let Some(wanted) = &rule.header
                && !Self::header_matches(header, wanted)
            {
                continue;
            }
            if matches!(rule.reply, Reply::None) {
                return None;
            }
            let key = format!("{}:{ri}", unit.name);
            let (payload, raw_lines) = match self.render_reply(&rule.reply, &key, t)? {
                Rendered::Payload(payload) => (payload, None),
                Rendered::Lines(lines) => (Vec::new(), Some(lines)),
            };
            return Some(BusReply {
                source,
                payload,
                delay_ms: delay,
                collision: rule.collision.or(collision),
                raw_lines,
            });
        }

        let payload = self.standard(index, unit, data, t, physical)?;
        Some(BusReply {
            source,
            payload,
            delay_ms: delay,
            collision,
            raw_lines: None,
        })
    }

    fn standard(
        &mut self,
        index: usize,
        unit: &Unit,
        data: &[u8],
        t: f64,
        physical: bool,
    ) -> Option<Vec<u8>> {
        match data[0] {
            0x01 => self.mode01(index, unit, data, t),
            0x03 => Some(code_list(
                0x43,
                &self.units[index].stored,
                !self.pack.protocol().is_legacy(),
            )),
            0x07 => Some(code_list(
                0x47,
                &self.units[index].pending,
                !self.pack.protocol().is_legacy(),
            )),
            0x0A => Some(code_list(
                0x4A,
                &self.units[index].permanent,
                !self.pack.protocol().is_legacy(),
            )),
            0x04 => {
                self.units[index].stored.clear();
                self.units[index].pending.clear();
                Some(vec![0x44])
            }
            0x09 => self.mode09(data),
            _ => {
                if physical {
                    Some(vec![0x7F, data[0], 0x11])
                } else {
                    None
                }
            }
        }
    }

    fn mode09(&self, data: &[u8]) -> Option<Vec<u8>> {
        if data.len() < 2 {
            return None;
        }
        match data[1] {
            0x00 => {
                let ids: Vec<i32> = if self.pack.vin.is_some() {
                    vec![0x02]
                } else {
                    Vec::new()
                };
                let mut out = vec![0x49, 0x00];
                out.extend(support_mask(&ids, 0));
                Some(out)
            }
            0x02 => {
                let vin = self.pack.vin.as_ref()?;
                let mut out = vec![0x49, 0x02, 0x01];
                out.extend(vin.as_bytes());
                Some(out)
            }
            _ => None,
        }
    }

    fn mode01(&mut self, index: usize, unit: &Unit, data: &[u8], t: f64) -> Option<Vec<u8>> {
        if data.len() < 2 {
            return None;
        }
        // CAN cars answer every PID of a request that names several, in
        // request order. Legacy cars answer only the first PID.
        if data.len() > 2 && !self.active_protocol().is_legacy() {
            let supported: Vec<i32> = unit.mode01.supported.iter().map(|p| *p as i32).collect();
            let mut out = vec![0x41];
            for &pid in &data[1..] {
                if let Some(one) = self.mode01_pid(index, unit, pid, &supported, t) {
                    out.extend(one);
                }
            }
            if out.len() == 1 {
                return None;
            }
            return Some(out);
        }
        let pid = data[1];
        let supported: Vec<i32> = unit.mode01.supported.iter().map(|p| *p as i32).collect();
        self.mode01_pid(index, unit, pid, &supported, t)
            .map(|body| {
                let mut out = vec![0x41];
                out.extend(body);
                out
            })
    }

    /// The answer to one mode 01 PID without the leading 41, or None.
    fn mode01_pid(
        &mut self,
        index: usize,
        unit: &Unit,
        pid: u8,
        supported: &[i32],
        t: f64,
    ) -> Option<Vec<u8>> {
        if pid.is_multiple_of(0x20) {
            if pid != 0 && !supported.iter().any(|p| *p > pid as i32) {
                return None;
            }
            let mut out = vec![pid];
            out.extend(support_mask(supported, pid as i32));
            return Some(out);
        }
        if !unit.mode01.supported.contains(&pid) || unit.mode01.no_data.contains(&pid) {
            return None;
        }
        if pid == 0x01 && !unit.mode01.values.contains_key(&pid) {
            let stored = &self.units[index].stored;
            let mil = if stored.is_empty() { 0 } else { 0x80 };
            return Some(vec![0x01, mil | stored.len() as u8, 0x07, 0xE5, 0x00]);
        }
        let reply = unit.mode01.values.get(&pid)?.clone();
        let key = format!("{}:01:{pid:02X}", unit.name);
        // lines as a mode 01 value is refused by the loader.
        let mut body = match self.render_reply(&reply, &key, t)? {
            Rendered::Payload(body) => body,
            Rendered::Lines(_) => return None,
        };
        if pid == 0x01
            && fixed_bytes(&reply)
            && let Some(first) = body.first_mut()
        {
            // The MIL bit and the stored code count follow the stored codes
            // as they are now: after mode 04, after every event, and from the
            // start. The other bits (readiness) stay as the pack wrote them.
            let stored = self.units[index].stored.len().min(0x7F) as u8;
            let mil = if stored == 0 { 0 } else { 0x80 };
            *first = mil | stored;
        }
        let mut out = vec![pid];
        out.extend(body);
        Some(out)
    }
}

fn code_list(sid: u8, codes: &[String], with_count: bool) -> Vec<u8> {
    let mut out = vec![sid];
    if with_count {
        out.push(codes.len() as u8);
    }
    for code in codes {
        put_dtc(&mut out, code);
    }
    if !with_count {
        while out.len() < 7 {
            out.push(0);
        }
    }
    out
}

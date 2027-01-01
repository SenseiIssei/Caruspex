// The override chains of the connected car: what stands in for a value, or
// works it over, stage by stage. Everything a chain reads is settled when the
// chains are set, so a tick parses nothing and looks nothing up in the saved
// list. The native value of a standard PID with a chain comes from the same
// requests as all others; only the result of the chain goes out.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use caruspex_data::ecu_addresses::alarm_units;
use caruspex_data::pids::find_pid;
use caruspex_protocols::LiveValue;
use caruspex_protocols::j1939::params::find_param;
use caruspex_record::{
    BuiltInDerived, CarSettings, ChainStage, ChainTarget, CustomPid, CustomReading, EquationValue,
    EquationValues, ExclusiveHelperMap, LocalHelper, Sources, StageValues, TorqueEquation,
    chains_in_cycles, convert_stage_unit, exclusive_helpers, standard_pid,
};
use serde_json::json;

use super::Worker;
use super::convert::to_row;
use super::own_values::WorkerChainStage;
use crate::rows::LiveRow;

/// The chain view of the garage hears of new stage values this often.
const TELL_EVERY: Duration = Duration::from_millis(500);

/// A formula of a stage or of one of its helpers, with the key of what it
/// holds over time.
struct Formula {
    equation: TorqueEquation,
    text: String,
    state: i32,
}

impl Formula {
    fn new(text: &str, target: &str, stage: &str, helper: &str) -> Self {
        Self {
            equation: TorqueEquation::new(text),
            text: text.to_string(),
            state: state_key(target, stage, helper),
        }
    }
}

/// Stable negative key for what a stage or a helper holds over time, so it
/// never collides with the key of a value.
fn state_key(target: &str, stage: &str, helper: &str) -> i32 {
    let mut h: u32 = 2_166_136_261;
    for b in target
        .bytes()
        .chain([0])
        .chain(stage.bytes())
        .chain([0])
        .chain(helper.bytes())
    {
        h ^= u32::from(b);
        h = h.wrapping_mul(16_777_619);
    }
    -((h & 0x3FFF_FFFF) as i32 + 1)
}

struct Stage {
    id: String,
    /// None: the stage delivers `source`.
    formula: Option<Formula>,
    /// By name in lower case, in the order they are worked out.
    helpers: Vec<(String, Formula)>,
    source: Option<i32>,
    spec: ChainStage,
    /// What goes into this stage is the value before a calibration curve.
    calibrates: bool,
}

/// The enabled stages of one target.
pub(super) struct Chain {
    target: ChainTarget,
    key: String,
    unit: String,
    stages: Vec<Stage>,
    /// Own, pack and calculated values it reads.
    pub(super) keys: Vec<i32>,
    /// Which of them a name or a request in a formula means.
    names: Vec<(String, i32)>,
    requests: Vec<(u64, i32)>,
    /// It reads what the car says for the target itself.
    native: bool,
    /// Other standard PIDs as the app shows them, and as the car sends them.
    pids: Vec<i32>,
    raw_pids: Vec<i32>,
    /// Values only one stage uses whose equation names the target: inside
    /// them it means what goes into that stage, the one with this number.
    helpers: Vec<(i32, usize)>,
    /// Higher than the rank of every chain it reads from.
    pub(super) rank: usize,
    /// A formula named the target itself and the log said so.
    told: AtomicBool,
}

fn add<T: PartialEq>(list: &mut Vec<T>, item: T) {
    if !list.contains(&item) {
        list.push(item);
    }
}

fn unit_of(target: &ChainTarget) -> String {
    match target {
        ChainTarget::StandardPid(pid) => find_pid(*pid)
            .and_then(|spec| spec.values.first())
            .map(|v| v.unit.to_string()),
        ChainTarget::J1939Spn(spn) => find_param(*spn).map(|p| p.unit.to_string()),
        ChainTarget::Named(name) => BuiltInDerived::from_name(name).map(|d| d.unit().to_string()),
    }
    .unwrap_or_default()
}

impl Chain {
    /// `may_read` says whether a value may be read for a chain at all.
    fn new(
        target: &ChainTarget,
        stages: Vec<ChainStage>,
        pool: &[CustomPid],
        helpers: &ExclusiveHelperMap,
        may_read: impl Fn(i32) -> bool,
    ) -> Self {
        let key = target.key();
        let mut out = Self {
            target: target.clone(),
            unit: unit_of(target),
            stages: Vec::new(),
            keys: Vec::new(),
            names: Vec::new(),
            requests: Vec::new(),
            native: false,
            pids: Vec::new(),
            raw_pids: Vec::new(),
            helpers: Vec::new(),
            rank: 0,
            told: AtomicBool::new(false),
            key,
        };
        for spec in stages.into_iter().filter(|s| s.enabled) {
            let source = spec.source_key.filter(|&k| may_read(k));
            if spec.formula.is_empty()
                && let Some(key) = source
            {
                add(&mut out.keys, key);
            }
            let stage = Stage {
                id: spec.id.clone(),
                formula: (!spec.formula.is_empty())
                    .then(|| Formula::new(&spec.formula, &out.key, &spec.id, "")),
                helpers: spec
                    .helpers
                    .iter()
                    .filter(|_| !spec.formula.is_empty())
                    .map(|h| {
                        (
                            h.name.trim().to_ascii_lowercase(),
                            Formula::new(&h.equation, &out.key, &spec.id, &h.name),
                        )
                    })
                    .collect(),
                source,
                calibrates: spec.owner == "calibration"
                    || spec.formula.to_ascii_uppercase().contains("INTERP("),
                spec,
            };
            out.read_references(&stage, pool, &may_read);
            out.find_helpers(&stage, pool, helpers);
            out.stages.push(stage);
        }
        out
    }

    /// Settles what the formulas of a stage read.
    fn read_references(
        &mut self,
        stage: &Stage,
        pool: &[CustomPid],
        may_read: &impl Fn(i32) -> bool,
    ) {
        let first = self.stages.is_empty();
        let helper = |name: &str| {
            let name = name.trim();
            stage
                .helpers
                .iter()
                .any(|(h, _)| h.eq_ignore_ascii_case(name))
        };
        for formula in stage
            .formula
            .iter()
            .chain(stage.helpers.iter().map(|h| &h.1))
        {
            let eq = &formula.equation;
            let mut sources = Sources::default();
            sources.of(&formula.text, pool);
            // Only the first stage gets what the car says.
            self.native |= first && eq.uses_input();
            for name in eq.named_refs().into_iter().chain(eq.raw_named_refs()) {
                if helper(&name) || self.target.matches_name(&name) {
                    self.native |= first;
                    continue;
                }
                if let Some(key) = sources.by_name(&name).filter(|&k| may_read(k)) {
                    add(&mut self.names, (name.trim().to_ascii_lowercase(), key));
                    add(&mut self.keys, key);
                }
            }
            let raw = eq.raw_pid_refs();
            for (reference, raw) in eq
                .pid_refs()
                .iter()
                .map(|r| (r, false))
                .chain(raw.iter().map(|r| (r, true)))
            {
                if let Some(pid) = standard_pid(reference) {
                    let pid = i32::from(pid);
                    if self.target == ChainTarget::StandardPid(pid) {
                        self.native |= first || raw;
                    } else if raw {
                        add(&mut self.raw_pids, pid);
                    } else {
                        add(&mut self.pids, pid);
                    }
                } else if let Some(key) = sources.by_request(reference).filter(|&k| may_read(k))
                    && let Ok(request) = u64::from_str_radix(reference, 16)
                {
                    add(&mut self.requests, (request, key));
                    add(&mut self.keys, key);
                }
            }
        }
    }

    fn find_helpers(&mut self, stage: &Stage, pool: &[CustomPid], helpers: &ExclusiveHelperMap) {
        let ChainTarget::StandardPid(_) = self.target else {
            return;
        };
        let of_stage = helpers.get(&(self.key.clone(), stage.id.clone()));
        let at = self.stages.len();
        for &key in of_stage.into_iter().flatten() {
            let Some(pid) = pool.iter().find(|p| p.key == key) else {
                continue;
            };
            let refs = TorqueEquation::new(&pid.equation).pid_refs();
            if refs.iter().any(|r| self.target.matches_pid_ref(r)) {
                self.helpers.push((key, at));
                self.native |= at == 0;
            }
        }
    }

    /// The SPNs its formulas read.
    fn spns(&self) -> Vec<u32> {
        self.formulas()
            .flat_map(|f| f.equation.spn_refs())
            .collect()
    }

    fn formulas(&self) -> impl Iterator<Item = &Formula> {
        self.stages
            .iter()
            .flat_map(|s| s.formula.iter().chain(s.helpers.iter().map(|h| &h.1)))
    }

    /// The formulas whose state goes on at the next measurement, in the form
    /// of a value: what identifies them stands where a value has its name,
    /// its request and its address.
    fn kept(&self) -> impl Iterator<Item = CustomPid> {
        self.stages.iter().flat_map(|stage| {
            let value = |formula: &Formula, helper: &str| CustomPid {
                key: formula.state,
                name: self.key.clone(),
                request: stage.id.clone(),
                header: helper.to_string(),
                equation: formula.text.clone(),
                ..CustomPid::default()
            };
            let own = (stage.formula.iter())
                .filter(|_| stage.spec.keep_state)
                .map(move |f| value(f, ""));
            let helpers = (stage.spec.helpers.iter().zip(&stage.helpers))
                .filter(|(spec, _)| spec.keep_state)
                .map(move |(_, (name, f))| value(f, name));
            own.chain(helpers).collect::<Vec<_>>()
        })
    }
}

/// A chain of a standard PID that somebody wants, and what it waits for.
struct Run {
    pid: i32,
    chain: Arc<Chain>,
    /// Worked out when this PID was asked; None: nothing of it is asked.
    after: Option<i32>,
    /// It needs the round of the own values, by itself or through another.
    custom: bool,
}

/// What came in and lets chains be worked out.
pub(super) enum Came<'a> {
    /// These standard PIDs were asked. `custom`: a round of the own values
    /// comes too.
    Asked { pids: &'a [i32], custom: bool },
    /// A round of the own values; `all` of them or a single one.
    Custom { all: bool },
}

/// What went into each stage of a chain and what came out.
type Trace = Vec<[Option<f64>; 2]>;

/// The chains of the connected car and what they work with.
#[derive(Default)]
pub(super) struct Chains {
    active: BTreeMap<ChainTarget, Arc<Chain>>,
    /// Part of a cycle: these values have none.
    blocked: BTreeSet<ChainTarget>,
    /// The chains of the standard PIDs that are polled, sources first.
    runs: Vec<Run>,
    /// The PIDs of `poll_pids` that a chain reads, and what the car last said.
    wanted: Vec<i32>,
    native: HashMap<u8, Option<f64>>,
    /// What the chains made of their PIDs, for the formulas that read them.
    last: HashMap<u8, Option<f64>>,
    /// What went into the later stages that have helpers, see
    /// [`Chain::helpers`].
    inputs: HashMap<i32, Option<f64>>,
    /// The calculated values of this round without their chains, by key.
    raw_derived: HashMap<i32, Option<f64>>,
    spn_native: HashMap<u32, f64>,
    spn_last: HashMap<u32, f64>,
    /// What the garage was told of the stages, and when.
    told: HashMap<ChainTarget, (Instant, Trace)>,
    /// The brand family the alarm units were looked up for.
    family: Option<String>,
}

/// What a stage can read: the round of own values, standard PIDs, SPNs and
/// the car in the garage.
struct Values<'a> {
    chain: &'a Chain,
    base: Option<f64>,
    list: &'a [CustomPid],
    readings: &'a [CustomReading],
    car: &'a CarSettings,
    all: &'a Chains,
}

impl Values<'_> {
    fn of_key(&self, key: i32) -> Option<EquationValue> {
        let at = self.list.iter().position(|p| p.key == key)?;
        let r = &self.readings[at];
        if !r.ok {
            return None;
        }
        let number = Some(r.value.value).filter(|v| !v.is_nan());
        if r.value.text.is_empty() || r.value.value.is_infinite() {
            return number.map(EquationValue::Number);
        }
        Some(EquationValue::Text {
            text: r.value.text.clone(),
            number,
        })
    }
}

impl EquationValues for Values<'_> {
    fn baro_psi(&self) -> Option<f64> {
        None
    }

    fn named(&self, name: &str) -> Option<EquationValue> {
        let wanted = name.trim();
        let (_, key) = (self.chain.names.iter()).find(|(n, _)| n.eq_ignore_ascii_case(wanted))?;
        self.of_key(*key)
    }

    fn by_pid(&self, pid: &str) -> Option<EquationValue> {
        if let Some(pid) = standard_pid(pid) {
            let value = (self.all.last.get(&pid)).or_else(|| self.all.native.get(&pid))?;
            return value.map(EquationValue::Number);
        }
        let wanted = u64::from_str_radix(pid, 16).ok()?;
        let (_, key) = self.chain.requests.iter().find(|(r, _)| *r == wanted)?;
        self.of_key(*key)
    }

    fn spn(&self, spn: u32) -> Option<EquationValue> {
        let value = (self.all.spn_last.get(&spn)).or_else(|| self.all.spn_native.get(&spn))?;
        Some(EquationValue::Number(*value))
    }

    fn raw_pid(&self, pid: &str) -> Option<EquationValue> {
        let Some(number) = standard_pid(pid) else {
            return self.by_pid(pid);
        };
        if self.chain.target.matches_pid_ref(pid) {
            return self.base.map(EquationValue::Number);
        }
        self.all.native.get(&number)?.map(EquationValue::Number)
    }

    fn raw_spn(&self, spn: u32) -> Option<EquationValue> {
        if self.chain.target.matches_spn(spn) {
            return self.base.map(EquationValue::Number);
        }
        let value = self.all.spn_native.get(&spn)?;
        Some(EquationValue::Number(*value))
    }

    fn raw_named(&self, name: &str) -> Option<EquationValue> {
        if self.chain.target.matches_name(name) {
            return self.base.map(EquationValue::Number);
        }
        let wanted = name.trim();
        let (_, key) = (self.chain.names.iter()).find(|(n, _)| n.eq_ignore_ascii_case(wanted))?;
        match self.all.raw_derived.get(key) {
            Some(value) => value.map(EquationValue::Number),
            None => self.of_key(*key),
        }
    }

    fn car_setting(&self, name: &str) -> Option<f64> {
        caruspex_record::CarSetting::from_name(name).and_then(|s| s.value(self.car))
    }

    fn car_value(&self, name: &str) -> Option<EquationValue> {
        match caruspex_record::CarSetting::from_name(name).and_then(|s| s.read(self.car))? {
            caruspex_record::CarValue::Number(v) => Some(EquationValue::Number(v)),
            caruspex_record::CarValue::Text(text) => {
                Some(EquationValue::Text { text, number: None })
            }
        }
    }
}

/// A source in the unit of the target. With a factor or an offset the owner
/// set the conversion, otherwise the units say it.
fn in_unit(stage: &ChainStage, value: f64, from: &str, to: &str) -> Option<f64> {
    if (stage.factor - 1.0).abs() > f64::EPSILON || stage.offset != 0.0 {
        stage.scale(value)
    } else {
        convert_stage_unit(value, from, to).and_then(|v| stage.scale(v))
    }
}

/// The stages as the record crate takes them, for the check before saving.
pub(crate) fn stages_of(stages: &[WorkerChainStage]) -> Vec<ChainStage> {
    stages
        .iter()
        .map(|st| ChainStage {
            id: st.id.clone(),
            owner: st.owner.clone(),
            formula: st.formula.clone(),
            helpers: st
                .helpers
                .iter()
                .map(|h| LocalHelper {
                    name: h.name.clone(),
                    equation: h.equation.clone(),
                    keep_state: h.keep_state,
                })
                .collect(),
            source_key: (st.key != 0).then_some(st.key),
            factor: st.factor,
            offset: st.offset,
            enabled: st.enabled,
            keep_state: st.keep_state,
        })
        .collect()
}

impl Chains {
    pub(super) fn is_empty(&self) -> bool {
        self.active.is_empty()
    }
}

impl Worker {
    /// Builds the chains from what the owner set: the chains themselves, and
    /// every value that stands in for a standard PID as the first stage of
    /// the chain of that PID.
    pub(super) fn rebuild_chains(&mut self) {
        self.chains.family.clone_from(&self.car_family);
        let mut chains: BTreeMap<ChainTarget, Vec<ChainStage>> = BTreeMap::new();
        for (key, stages) in &self.own.chains {
            if let Some(target) = ChainTarget::from_key(key)
                && !stages.is_empty()
            {
                chains.insert(target, stages_of(stages));
            }
        }
        for s in &self.own.stand_ins {
            let stages = chains.entry(ChainTarget::StandardPid(s.pid)).or_default();
            // It was made a stage already, switched on or off.
            if stages.iter().any(|st| st.source_key == Some(s.key)) {
                continue;
            }
            let stage = ChainStage {
                id: format!("stand-in-{}", s.pid),
                owner: "stand_in".to_string(),
                source_key: Some(s.key),
                factor: s.factor,
                offset: s.offset,
                enabled: self.stands_in(s),
                ..ChainStage::default()
            };
            stages.insert(0, stage);
        }
        self.take_chains(chains);
    }

    pub(super) fn take_chains(&mut self, mut chains: BTreeMap<ChainTarget, Vec<ChainStage>>) {
        chains.retain(|_, stages| stages.iter().any(|s| s.enabled));
        let old = std::mem::take(&mut self.chains.active);
        self.chains.blocked.clear();
        self.chains.runs.clear();
        self.chains.last.clear();
        self.chains.inputs.clear();
        self.chains.told.clear();
        self.round_derived_values.clear();
        self.fuel_top_chained = None;
        self.fuel_top_chain_seen = false;
        if !chains.is_empty() {
            let mut pool = self.user_pids.lock().map(|g| g.clone()).unwrap_or_default();
            pool.extend(BuiltInDerived::all_pids());
            let (blocked, cycle) = chains_in_cycles(&chains, &pool);
            if let Some(cycle) = cycle {
                self.emit("chain_warning", json!({ "path": cycle.to_string() }));
            }
            self.chains.blocked = blocked;
            let helpers = exclusive_helpers(&chains, &pool, &[]);
            let alarm = alarm_units(self.car_family.as_deref().unwrap_or_default());
            // A chain asks by itself, so never a unit that can set off the
            // alarm, as for the sources of a formula.
            let may_read = |key: i32| {
                !self.own.off.contains(&key)
                    && self
                        .find_custom(key)
                        .is_some_and(|p| !p.asks_one_of(&alarm))
            };
            let active: Vec<(ChainTarget, Chain)> = chains
                .into_iter()
                .filter(|(target, _)| !self.chains.blocked.contains(target))
                .map(|(target, stages)| {
                    let chain = Chain::new(&target, stages, &pool, &helpers, may_read);
                    (target, chain)
                })
                .collect();
            self.chains.active = ranked(active);
        }
        // What another formula held under the same key means nothing now.
        let now: HashMap<i32, &str> = (self.chains.active.values())
            .flat_map(|c| c.formulas().map(|f| (f.state, f.text.as_str())))
            .collect();
        for f in old.values().flat_map(|c| c.formulas()) {
            if now.get(&f.state) != Some(&f.text.as_str()) {
                self.equation_state.reset_pid(f.state);
            }
        }
    }

    /// The chains of another car start from nothing.
    pub(super) fn forget_chain_states(&mut self) {
        for f in self.chains.active.values().flat_map(|c| c.formulas()) {
            self.equation_state.reset_pid(f.state);
        }
    }

    /// Nobody reads this chain any more: what it holds over time starts anew.
    pub(super) fn rest_chain(&mut self, chain: &Chain) {
        for f in chain.formulas() {
            self.equation_state.reset_pid(f.state);
        }
    }

    /// Native values of before a pause or of another car count no more.
    pub(super) fn forget_chain_inputs(&mut self) {
        self.chains.native.clear();
        self.chains.last.clear();
        self.chains.inputs.clear();
        self.chains.spn_native.clear();
        self.chains.spn_last.clear();
    }

    /// What the stages and helpers hold that the owner wants to go on.
    pub(super) fn kept_stages(&self) -> Vec<CustomPid> {
        self.chains.active.values().flat_map(|c| c.kept()).collect()
    }

    pub(super) fn keeps_stages(&self) -> bool {
        let mut stages = self.chains.active.values().flat_map(|c| &c.stages);
        stages.any(|s| {
            s.formula.is_some()
                && (s.spec.keep_state || s.spec.helpers.iter().any(|h| h.keep_state))
        })
    }

    pub(super) fn is_chain_blocked(&self, target: &ChainTarget) -> bool {
        self.chains.blocked.contains(target)
            || matches!(target, ChainTarget::Named(name)
                if self.chains.blocked.iter().any(|t| t.matches_name(name)))
    }

    /// The chain of this target, when one is switched on and may run.
    pub(super) fn chain_of(&self, target: &ChainTarget) -> Option<Arc<Chain>> {
        let active = &self.chains.active;
        active
            .get(target)
            .or_else(|| match target {
                ChainTarget::Named(name) => (active.iter())
                    .find(|(t, _)| t.matches_name(name))
                    .map(|(_, chain)| chain),
                _ => None,
            })
            .cloned()
    }

    pub(super) fn pid_chain(&self, pid: i32) -> Option<Arc<Chain>> {
        self.chain_of(&ChainTarget::StandardPid(pid))
    }

    /// Whether a chain that is running now produces this standard PID, and
    /// every input the chain reads is requested: asked of the car, or produced
    /// by another running chain whose own inputs are requested.
    pub(super) fn chain_delivers_requested(&self, pid: i32) -> bool {
        self.chain_delivers_within(pid, &mut Vec::new())
    }

    fn chain_delivers_within(&self, pid: i32, seen: &mut Vec<i32>) -> bool {
        if seen.contains(&pid) {
            return false;
        }
        let Some(run) = self.chains.runs.iter().find(|r| r.pid == pid) else {
            return false;
        };
        let chain = &run.chain;
        seen.push(pid);
        let asked = |p: &i32| self.poll_pids.contains(p);
        let ok = (!chain.native || asked(&pid))
            && chain.raw_pids.iter().all(asked)
            && chain.pids.iter().all(|p| {
                asked(p)
                    || (self.chains.runs.iter().any(|r| r.pid == *p)
                        && self.chain_delivers_within(*p, seen))
            })
            && chain.keys.iter().all(|k| self.polled_custom().contains(k));
        seen.pop();
        ok
    }

    /// The standard PIDs that a chain running now delivers from inputs that
    /// are requested.
    pub(super) fn chain_delivered_pids(&self) -> Vec<i32> {
        self.chains
            .runs
            .iter()
            .map(|r| r.pid)
            .filter(|&pid| self.chain_delivers_requested(pid))
            .collect()
    }

    /// Whether a chain decides what this standard PID shows, also by showing
    /// nothing.
    pub(super) fn is_chained(&self, pid: i32) -> bool {
        let target = ChainTarget::StandardPid(pid);
        self.chains.active.contains_key(&target) || self.chains.blocked.contains(&target)
    }

    /// Everything whose chains have a say in this calculated, own or pack
    /// value.
    fn targets_of(pid: &CustomPid) -> Vec<ChainTarget> {
        let Some(derived) = BuiltInDerived::from_key(pid.key) else {
            return vec![ChainTarget::Named(pid.name.trim().to_string())];
        };
        let mut targets = Self::built_in_chain_targets(derived);
        for &source in Self::derived_sources(derived) {
            for target in Self::targets_of(&source.pid()) {
                if !targets.contains(&target) {
                    targets.push(target);
                }
            }
        }
        targets
    }

    pub(super) fn chains_of(&self, pid: &CustomPid) -> Vec<Arc<Chain>> {
        if self.chains.active.is_empty() {
            return Vec::new();
        }
        Self::targets_of(pid)
            .iter()
            .filter_map(|t| self.chain_of(t))
            .collect()
    }

    /// Whether a chain, running or blocked, has a say in this value.
    pub(super) fn governed_by_chain(&self, pid: &CustomPid) -> bool {
        (!self.chains.active.is_empty() || !self.chains.blocked.is_empty())
            && Self::targets_of(pid)
                .iter()
                .any(|t| self.is_chain_blocked(t) || self.chain_of(t).is_some())
    }

    /// Splits these standard PIDs into the ones that are asked and the ones a
    /// chain delivers, and adds what the chains read.
    pub(super) fn share_out_chains(&mut self, mut pids: Vec<i32>) {
        if self.chains.family != self.car_family {
            self.rebuild_chains();
        }
        let mut polled = Vec::new();
        let mut wanted = Vec::new();
        let mut chains: Vec<(i32, Arc<Chain>)> = Vec::new();
        for &key in self.custom_poll_keys.iter().chain(&self.cal_poll_custom) {
            let Some(pid) = self.find_custom(key) else {
                continue;
            };
            for chain in self.chains_of(&pid) {
                for &pid in chain.pids.iter().chain(&chain.raw_pids) {
                    add(&mut wanted, pid);
                }
                for &pid in &chain.pids {
                    add(&mut pids, pid);
                }
                chain.raw_pids.iter().for_each(|&pid| add(&mut polled, pid));
            }
        }
        let mut i = 0;
        while let Some(&pid) = pids.get(i) {
            i += 1;
            if self.chains.blocked.contains(&ChainTarget::StandardPid(pid))
                || chains.iter().any(|(p, _)| *p == pid)
            {
                continue;
            }
            let Some(chain) = self.pid_chain(pid) else {
                add(&mut polled, pid);
                continue;
            };
            for &read in &chain.pids {
                add(&mut pids, read);
                add(&mut wanted, read);
            }
            for &read in chain.raw_pids.iter().chain(chain.native.then_some(&pid)) {
                add(&mut polled, read);
                add(&mut wanted, read);
            }
            chains.push((pid, chain));
        }
        polled.retain(|&pid| self.car_has(pid));
        chains.sort_by_key(|(_, chain)| chain.rank);
        let mut runs: Vec<Run> = Vec::new();
        for (pid, chain) in chains {
            let from = |p: &i32| runs.iter().find(|r| r.pid == *p);
            let reads = (chain.native.then_some(&pid).into_iter())
                .chain(&chain.raw_pids)
                .find(|p| polled.contains(p))
                .copied();
            let after = reads.or_else(|| {
                chain.pids.iter().find_map(|p| match from(p) {
                    Some(run) => run.after,
                    None => polled.contains(p).then_some(*p),
                })
            });
            let custom =
                !chain.keys.is_empty() || chain.pids.iter().filter_map(from).any(|r| r.custom);
            runs.push(Run {
                pid,
                chain,
                after,
                custom,
            });
        }
        self.chains
            .native
            .retain(|&pid, _| wanted.contains(&i32::from(pid)));
        // What the car does not have is missing, nothing to wait for.
        for &pid in wanted.iter().filter(|p| !polled.contains(p)) {
            if !self.is_chained(pid)
                && let Ok(pid) = u8::try_from(pid)
            {
                self.chains.native.insert(pid, None);
            }
        }
        for run in runs
            .iter()
            .filter(|r| r.chain.native && !polled.contains(&r.pid))
        {
            if let Ok(pid) = u8::try_from(run.pid) {
                self.chains.native.insert(pid, None);
            }
        }
        self.chains.wanted = wanted;
        let before = std::mem::replace(&mut self.chains.runs, runs);
        let gone: Vec<Arc<Chain>> = before
            .into_iter()
            .filter(|old| self.chains.runs.iter().all(|r| r.pid != old.pid))
            .map(|old| old.chain)
            .collect();
        if !gone.is_empty() {
            if self.keeps_something() {
                self.put_by();
            }
            gone.iter().for_each(|chain| self.rest_chain(chain));
        }
        self.poll_pids = polled;
        self.poll_index = 0;
    }

    /// The own and pack values the polled chains read.
    pub(super) fn chain_keys(&self) -> impl Iterator<Item = i32> {
        self.chains
            .runs
            .iter()
            .flat_map(|r| r.chain.keys.iter().copied())
    }

    pub(super) fn has_chain_runs(&self) -> bool {
        !self.chains.runs.is_empty()
    }

    /// Keeps what the car said for the chains, and takes out the PIDs whose
    /// chain says what is shown.
    pub(super) fn take_native(&mut self, asked: &[i32], values: &mut Vec<LiveValue>) {
        if self.chains.wanted.is_empty() {
            return;
        }
        for &pid in asked.iter().filter(|p| self.chains.wanted.contains(p)) {
            let value = values.iter().find(|v| v.pid == pid);
            let value = value.map(|v| v.value).filter(|v| v.is_finite());
            if let Ok(pid) = u8::try_from(pid) {
                self.chains.native.insert(pid, value);
            }
        }
        values.retain(|v| !self.is_chained(v.pid));
    }

    /// Whether the car was asked for everything this chain reads of it.
    fn is_ready(&self, chain: &Chain, pid: i32) -> bool {
        let there = |pid: &i32| {
            u8::try_from(*pid).is_ok_and(|p| {
                self.chains.native.contains_key(&p) || self.chains.last.contains_key(&p)
            })
        };
        let said =
            |pid: &i32| u8::try_from(*pid).is_ok_and(|p| self.chains.native.contains_key(&p));
        (!chain.native || said(&pid))
            && chain.raw_pids.iter().all(said)
            && chain.pids.iter().all(there)
    }

    /// The rows of the standard PIDs whose chains can be worked out now. An
    /// enabled chain decides alone: when it gives no value there is none,
    /// whatever the car says.
    pub(super) fn chain_rows(
        &mut self,
        came: &Came,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Vec<LiveRow> {
        if self.chains.runs.is_empty() {
            return Vec::new();
        }
        let nothing_asked = self.poll_pids.is_empty();
        let due: Vec<(i32, Arc<Chain>)> = (self.chains.runs.iter())
            .filter(|r| match *came {
                Came::Asked { pids, custom } => {
                    !(r.custom && custom) && r.after.is_none_or(|p| pids.contains(&p))
                }
                Came::Custom { all } => {
                    let read = |k: &i32| list.iter().any(|p| p.key == *k);
                    if r.custom {
                        all || r.chain.keys.iter().all(read)
                    } else {
                        nothing_asked
                    }
                }
            })
            .map(|r| (r.pid, r.chain.clone()))
            .collect();
        let mut rows = Vec::new();
        for (pid, chain) in due {
            if !self.is_ready(&chain, pid) {
                continue;
            }
            let value = self.run_pid_chain(pid, &chain, list, readings);
            if value.is_none() {
                self.note_chain_without_value(pid);
            }
            // AI programs never receive values delivered through an override chain (#543).
            #[cfg(desktop)]
            self.measured.retain(|m| m.key != pid);
            rows.extend(value.as_ref().map(to_row));
        }
        rows
    }

    fn run_pid_chain(
        &mut self,
        pid: i32,
        chain: &Chain,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Option<LiveValue> {
        let number = u8::try_from(pid).ok()?;
        let native = self.chains.native.get(&number).copied().flatten();
        let value = self.run_chain(chain, native, "", list, readings);
        self.chains.last.insert(number, value);
        if pid == FUEL_PID {
            self.fuel_top_chain_seen = true;
            self.fuel_top_chained = self.fuel_top_through_chain(chain, value, list, readings);
        }
        let value = value?;
        let spec = find_pid(pid)?;
        let first = spec.values.first()?;
        Some(LiveValue {
            pid,
            key: first.key,
            sub: first.sub,
            name: first.name.to_string(),
            unit: first.unit.to_string(),
            value,
            warn: first.warns(value),
            category: spec.category,
            display_min: first.display_min,
            display_max: first.display_max,
            ..LiveValue::default()
        })
    }

    /// Works out a chain from `base`, what the value is without it. `unit` is
    /// the one of the target where the chain does not know it.
    pub(super) fn run_chain(
        &mut self,
        chain: &Chain,
        base: Option<f64>,
        unit: &str,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Option<f64> {
        self.take_up();
        let now = super::clock::sample_seconds();
        let unit = if chain.unit.is_empty() {
            unit
        } else {
            &chain.unit
        };
        let values = Values {
            chain,
            base,
            list,
            readings,
            car: &self.car_settings,
            all: &self.chains,
        };
        let mut current = base;
        let mut before_curve = None;
        let mut trace = Vec::with_capacity(chain.stages.len());
        let mut named_itself = false;
        for stage in &chain.stages {
            let input = current;
            if stage.calibrates {
                before_curve = input;
            }
            current = if let Some(formula) = &stage.formula {
                let mut locals: HashMap<String, EquationValue> = HashMap::new();
                let mut work_out = |formula: &Formula, locals: &HashMap<String, EquationValue>| {
                    let input = input.map(EquationValue::Number);
                    let values = StageValues::new(&values, &chain.target, input, locals);
                    let out = formula.equation.value_with_tables(
                        &[],
                        &values,
                        Some(&mut self.equation_state),
                        formula.state,
                        now,
                        &self.lookup_tables,
                    );
                    named_itself |= values.substituted();
                    if out.is_err() {
                        self.equation_state.mark_gap(formula.state);
                    }
                    out.ok()
                };
                for (name, helper) in &stage.helpers {
                    if let Some(value) = work_out(helper, &locals) {
                        locals.insert(name.clone(), value);
                    }
                }
                work_out(formula, &locals)
                    .and_then(|v| v.number())
                    .filter(|v| v.is_finite())
                    .and_then(|v| stage.spec.scale(v))
            } else {
                let at = (stage.source).and_then(|k| list.iter().position(|p| p.key == k));
                at.map(|i| &readings[i]).filter(|r| r.ok).and_then(|r| {
                    if let Some(raw) = r.uncalibrated
                        && before_curve.is_none()
                    {
                        before_curve = in_unit(&stage.spec, raw, &r.value.unit, unit);
                    }
                    in_unit(&stage.spec, r.value.value, &r.value.unit, unit)
                })
            };
            trace.push([input, current]);
        }
        if named_itself && !chain.told.swap(true, Ordering::Relaxed) {
            eprintln!(
                "{}: a stage names the value itself, that means INPUT()",
                chain.target.display_name()
            );
        }
        for &(key, at) in chain.helpers.iter().filter(|(_, at)| *at > 0) {
            self.chains.inputs.insert(key, trace[at][0]);
        }
        if let ChainTarget::StandardPid(pid) = chain.target {
            match before_curve {
                Some(raw) => self.uncalibrated.insert(pid, raw),
                None => self.uncalibrated.remove(&pid),
            };
        }
        self.tell_stages(chain, trace);
        current
    }

    /// Tells the chain view of the garage what went into each stage and what
    /// came out, now and then and only when it changed.
    fn tell_stages(&mut self, chain: &Chain, trace: Trace) {
        if (self.chains.told.get(&chain.target))
            .is_some_and(|(at, last)| *last == trace || at.elapsed() < TELL_EVERY)
        {
            return;
        }
        let stages: Vec<_> = (chain.stages.iter().zip(&trace))
            .map(|(s, [input, output])| json!({ "id": s.id, "input": input, "output": output }))
            .collect();
        self.emit(
            "chain_stages",
            json!({ "target": chain.key, "stages": stages }),
        );
        let now = Instant::now();
        self.chains.told.insert(chain.target.clone(), (now, trace));
    }

    /// The chain of an own or pack value. None when there is none.
    pub(super) fn apply_custom_value_chain(
        &mut self,
        pid: &CustomPid,
        native: Option<f64>,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Option<Option<f64>> {
        if self.chains.active.is_empty() && self.chains.blocked.is_empty() {
            return None;
        }
        let target = ChainTarget::Named(pid.name.trim().to_string());
        if self.is_chain_blocked(&target) {
            return Some(None);
        }
        let chain = self.chain_of(&target)?;
        Some(self.run_chain(&chain, native, &pid.unit, list, readings))
    }

    /// What the truck sends, with the chains of its SPNs: None for an SPN
    /// without a chain.
    pub(super) fn run_spn_chains(
        &mut self,
        natives: HashMap<u32, f64>,
        spns: &[u32],
    ) -> HashMap<u32, Option<f64>> {
        let mut out = HashMap::new();
        if self.chains.active.is_empty() && self.chains.blocked.is_empty() {
            return out;
        }
        self.chains.spn_last.clear();
        self.chains.spn_native = natives;
        let mut due = Vec::new();
        for &spn in spns {
            let target = ChainTarget::J1939Spn(spn);
            if self.chains.blocked.contains(&target) {
                out.insert(spn, None);
            } else if let Some(chain) = self.chain_of(&target) {
                due.push((spn, chain));
            }
        }
        due.sort_by_key(|(_, chain)| chain.rank);
        for (spn, chain) in due {
            let native = self.chains.spn_native.get(&spn).copied();
            let value = self.run_chain(&chain, native, "", &[], &[]);
            match value {
                Some(v) => self.chains.spn_last.insert(spn, v),
                // Formulas that read it get nothing, not what the truck says.
                None => self.chains.spn_native.remove(&spn),
            };
            out.insert(spn, value);
        }
        out
    }

    /// A calculated value with its chains, worked out once in a round: a
    /// formula that reads it and the value itself share the result.
    pub(super) fn derived_with_chains(
        &mut self,
        derived: BuiltInDerived,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Option<f64> {
        if let Some(known) = self.round_derived_values.get(&derived.key()) {
            return *known;
        }
        let sources = Self::derived_sources(derived);
        let mut value = if sources.is_empty() {
            self.eval_built_in_derived(derived)
        } else {
            let values: Vec<Option<f64>> = (sources.iter())
                .map(|&d| self.derived_with_chains(d, list, readings))
                .collect();
            self.combine_derived(derived, &values)
        };
        for target in Self::built_in_chain_targets(derived) {
            if self.is_chain_blocked(&target) {
                value = None;
                break;
            }
            if let Some(chain) = self.chain_of(&target) {
                value = self.run_chain(&chain, value, "", list, readings);
            }
        }
        self.round_derived_values.insert(derived.key(), value);
        value
    }

    /// One reading of a standard PID through its chain, for a tile.
    pub(super) fn read_chain_once(&mut self, pid: i32) -> Option<LiveValue> {
        let chain = self.pid_chain(pid)?;
        for &read in &chain.pids {
            if self.is_chained(read) {
                self.read_chain_once(read);
            }
        }
        let asked: Vec<i32> = (chain.native.then_some(&pid).into_iter())
            .chain(&chain.raw_pids)
            .chain(chain.pids.iter().filter(|&&p| !self.is_chained(p)))
            .copied()
            .collect();
        for pid in asked {
            let value = if self.car_has(pid) {
                self.with_obd(|o| o.read_live(pid)).map(|v| v.value)
            } else {
                None
            };
            if let Ok(pid) = u8::try_from(pid) {
                self.chains.native.insert(pid, value);
            }
        }
        let (list, readings) = if chain.keys.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            let (list, readings, _) = self.ask_custom(&chain.keys);
            (list, readings)
        };
        self.run_pid_chain(pid, &chain, &list, &readings)
    }

    /// The calculated values of this round that have a chain, without it.
    pub(super) fn note_raw_derived(&mut self, list: &[CustomPid]) -> HashMap<i32, Option<f64>> {
        self.ensure_fuel_totals_loaded();
        self.chains.raw_derived = (list.iter())
            .filter(|p| self.governed_by_chain(p))
            .filter_map(|p| BuiltInDerived::from_key(p.key))
            .map(|d| (d.key(), self.eval_built_in_derived(d)))
            .collect();
        self.chains.raw_derived.clone()
    }

    /// What the PID of a chain means in the values that only one stage uses.
    /// Those are read before the chain runs, so what goes into a later stage
    /// is the one of the last round.
    pub(super) fn stage_inputs(&self) -> HashMap<i32, (u8, Option<f64>)> {
        let mut out = HashMap::new();
        for chain in self.chains.active.values() {
            let ChainTarget::StandardPid(pid) = chain.target else {
                continue;
            };
            let Ok(pid) = u8::try_from(pid) else {
                continue;
            };
            for &(key, at) in &chain.helpers {
                let value = if at == 0 {
                    self.chains.native.get(&pid)
                } else {
                    self.chains.inputs.get(&key)
                };
                out.insert(key, (pid, value.copied().flatten()));
            }
        }
        out
    }

    /// What formulas read in place of a standard PID with a chain.
    pub(super) fn chained_pids(&self) -> HashMap<u8, Option<f64>> {
        let chained = self.chains.active.keys().chain(&self.chains.blocked);
        chained
            .filter_map(|t| match t {
                ChainTarget::StandardPid(pid) => u8::try_from(*pid).ok(),
                _ => None,
            })
            .map(|pid| (pid, self.chains.last.get(&pid).copied().flatten()))
            .collect()
    }

    /// The PIDs a chain delivers to a car that does not have them.
    pub(super) fn pids_only_from_chains(&self) -> Vec<i32> {
        (self.chains.active.keys())
            .filter_map(|t| match t {
                ChainTarget::StandardPid(pid) => Some(*pid),
                _ => None,
            })
            .filter(|pid| !self.supported.contains(pid))
            .collect()
    }
}

/// Gives every chain its rank: a chain that reads the value of another one is
/// worked out after it.
fn ranked(mut chains: Vec<(ChainTarget, Chain)>) -> BTreeMap<ChainTarget, Arc<Chain>> {
    for _ in 0..chains.len() {
        let ranks: HashMap<ChainTarget, usize> =
            chains.iter().map(|(t, c)| (t.clone(), c.rank)).collect();
        let mut more = false;
        for (_, chain) in &mut chains {
            let pids = chain.pids.iter().map(|&p| ChainTarget::StandardPid(p));
            let spns = chain.spns().into_iter().map(ChainTarget::J1939Spn);
            let rank = pids
                .chain(spns)
                .filter(|t| *t != chain.target)
                .filter_map(|t| ranks.get(&t))
                .max()
                .map_or(0, |r| r + 1);
            more |= rank != chain.rank;
            chain.rank = rank;
        }
        if !more {
            break;
        }
    }
    let shared = chains.into_iter().map(|(t, c)| (t, Arc::new(c)));
    shared.collect()
}

// --- The top of the fuel trusted range in the shown unit (#542) ---

const FUEL_PID: i32 = 0x2F;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()))
}

/// The `x` with `f(x) = y`. None when there is none, or when `f` cannot be
/// worked out or is not monotonic.
fn invert(f: &dyn Fn(f64) -> Option<f64>, y: f64) -> Option<f64> {
    let probes = [y, y + 1.0, y - 1.0, 0.0, 1.0];
    let mut values = Vec::new();
    for &p in &probes {
        values.push((p, f(p)?));
    }
    if values.iter().all(|&(p, v)| near(p, v)) {
        return Some(y);
    }
    let (x0, y0) = values[3];
    let (_, y1) = values[4];
    let slope = y1 - y0;
    if slope.abs() > 1e-12 {
        let affine = |x: f64| y0 + slope * (x - x0);
        if values.iter().all(|&(p, v)| near(affine(p), v)) {
            let x = x0 + (y - y0) / slope;
            return (x.is_finite() && near(f(x)?, y)).then_some(x);
        }
    }
    let mut sorted = values.clone();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let rising = sorted.last()?.1 >= sorted.first()?.1;
    let mut span = 1.0;
    for _ in 0..60 {
        let (mut lo, mut hi) = (y - span, y + span);
        let (flo, fhi) = (f(lo)?, f(hi)?);
        let inside = if rising {
            flo <= y && y <= fhi
        } else {
            fhi <= y && y <= flo
        };
        if inside {
            for _ in 0..200 {
                let mid = (lo + hi) / 2.0;
                if (f(mid)? < y) == rising {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let x = (lo + hi) / 2.0;
            return near(f(x)?, y).then_some(x);
        }
        span *= 2.0;
    }
    None
}

/// What a source equation gives when the value it gives with its INTERP
/// tables passing through is `x`. None when that cannot be worked out.
fn source_at(
    equation: &TorqueEquation,
    x: f64,
    values: &dyn EquationValues,
    tables: &caruspex_record::LookupTables,
) -> Option<f64> {
    if equation.interp_count() == 0 {
        return Some(x);
    }
    if equation.interp_count() != 1 {
        return None;
    }
    let f = |c: f64| equation.value_with_interp_constant(c, values, tables);
    let at = invert(&f, x)?;
    let curved = equation.interp_table_at(at, tables)?;
    f(curved)
}

/// The source value that [`in_unit`] turns into `value`.
fn from_unit(stage: &ChainStage, value: f64, from: &str, to: &str) -> Option<f64> {
    let unscale = |v: f64| {
        if stage.factor == 0.0 {
            return None;
        }
        let out = (v - stage.offset) / stage.factor;
        out.is_finite().then_some(out)
    };
    if (stage.factor - 1.0).abs() > f64::EPSILON || stage.offset != 0.0 {
        unscale(value)
    } else {
        convert_stage_unit(value, to, from).and_then(unscale)
    }
}

fn stateless(formula: &Formula, helpers: &[(String, Formula)]) -> bool {
    !formula.equation.uses_state() && helpers.iter().all(|(_, h)| !h.equation.uses_state())
}

impl Worker {
    /// Works out the stages of `chain` from stage `from` on, starting with
    /// `start`, the same way [`Self::run_chain`] does, without changing
    /// anything the live evaluation keeps. None when a stage gives no value
    /// or keeps a state over time.
    fn replay_chain(
        &self,
        chain: &Chain,
        from: usize,
        start: f64,
        unit: &str,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Option<f64> {
        let now = super::clock::sample_seconds();
        let unit = if chain.unit.is_empty() {
            unit
        } else {
            &chain.unit
        };
        let native = u8::try_from(FUEL_PID)
            .ok()
            .and_then(|n| self.chains.native.get(&n).copied().flatten());
        let values = Values {
            chain,
            base: native,
            list,
            readings,
            car: &self.car_settings,
            all: &self.chains,
        };
        let mut current = Some(start);
        for stage in &chain.stages[from..] {
            let input = current;
            current = if let Some(formula) = &stage.formula {
                if !stateless(formula, &stage.helpers) {
                    return None;
                }
                let mut locals: HashMap<String, EquationValue> = HashMap::new();
                let work_out = |formula: &Formula, locals: &HashMap<String, EquationValue>| {
                    let input = input.map(EquationValue::Number);
                    let values = StageValues::new(&values, &chain.target, input, locals);
                    formula
                        .equation
                        .value_with_tables(
                            &[],
                            &values,
                            None,
                            formula.state,
                            now,
                            &self.lookup_tables,
                        )
                        .ok()
                };
                for (name, helper) in &stage.helpers {
                    if let Some(value) = work_out(helper, &locals) {
                        locals.insert(name.clone(), value);
                    }
                }
                work_out(formula, &locals)
                    .and_then(|v| v.number())
                    .filter(|v| v.is_finite())
                    .and_then(|v| stage.spec.scale(v))
            } else {
                let at = stage
                    .source
                    .and_then(|k| list.iter().position(|p| p.key == k));
                at.map(|i| &readings[i])
                    .filter(|r| r.ok)
                    .and_then(|r| in_unit(&stage.spec, r.value.value, &r.value.unit, unit))
            };
        }
        current
    }

    /// The top of the trusted range of the fuel-level curve, in the sensor's
    /// x units. None without such a range.
    fn fuel_trusted_top(&self) -> Option<f64> {
        let base = self.calibration.borrow().folder()?;
        let (curves, _) = crate::calibration::store::list_curves(&base, &self.own.car);
        let stand_in = self
            .own
            .stand_ins
            .iter()
            .find(|s| s.pid == FUEL_PID && self.stands_in(s));
        let wanted = stand_in
            .map(|s| s.request.trim().to_ascii_uppercase())
            .filter(|r| !r.is_empty())
            .unwrap_or_else(|| "012F".to_string());
        let configs: Vec<_> = curves.into_iter().map(|c| c.config).collect();
        let found = configs
            .iter()
            .find(|c| {
                c.x.request.trim().to_ascii_uppercase() == wanted && c.trusted_range.is_some()
            })
            .or_else(|| {
                configs
                    .iter()
                    .find(|c| c.name == "fuel_level" && c.trusted_range.is_some())
            })?;
        let [lo, hi] = found.trusted_range?;
        (lo.is_finite() && hi.is_finite() && lo < hi).then_some(hi)
    }

    /// The top of the trusted range put through the chain of [012F], in the
    /// unit of that row. `shown` is the value the chain gives now.
    fn fuel_top_through_chain(
        &self,
        chain: &Chain,
        shown: Option<f64>,
        list: &[CustomPid],
        readings: &[CustomReading],
    ) -> Option<f64> {
        let top = self.fuel_trusted_top()?;
        let unit = if chain.unit.is_empty() {
            find_pid(FUEL_PID)
                .and_then(|spec| spec.values.first())
                .map(|v| v.unit)
                .unwrap_or("")
        } else {
            &chain.unit
        };
        // The last stage whose input is the value before a curve, as in run_chain.
        let mut curve_stage = None;
        let mut source_curve = None;
        for (i, stage) in chain.stages.iter().enumerate() {
            if stage.formula.is_some() {
                if stage.calibrates {
                    curve_stage = Some(i);
                    source_curve = None;
                }
            } else if curve_stage.is_none() && source_curve.is_none() {
                let at = stage
                    .source
                    .and_then(|k| list.iter().position(|p| p.key == k));
                // A named table keeps its pre-curve value; an inline curve
                // does not, so the equation itself says whether it curves.
                if let Some(at) = at
                    && (readings[at].uncalibrated.is_some()
                        || list
                            .get(at)
                            .is_some_and(|p| TorqueEquation::new(&p.equation).interp_count() > 0))
                {
                    source_curve = Some((i, at));
                }
            }
        }
        if let Some(i) = curve_stage {
            return self.replay_chain(chain, i, top, unit, list, readings);
        }
        if let Some((i, at)) = source_curve {
            let stage = &chain.stages[i];
            let reading = &readings[at];
            let pid = list.get(at)?;
            let equation = TorqueEquation::new(&pid.equation);
            let x = from_unit(&stage.spec, top, &reading.value.unit, unit)?;
            let values = Values {
                chain,
                base: None,
                list,
                readings,
                car: &self.car_settings,
                all: &self.chains,
            };
            let y = source_at(&equation, x, &values, &self.lookup_tables)?;
            let start = in_unit(&stage.spec, y, &reading.value.unit, unit)?;
            return self.replay_chain(chain, i + 1, start, unit, list, readings);
        }
        // No curve on the path: the top is in the unit of the shown value.
        let _ = shown;
        if chain.stages.iter().any(|s| {
            s.formula
                .as_ref()
                .is_some_and(|f| f.equation.interp_count() > 0)
        }) {
            return None;
        }
        Some(top)
    }

    /// The top of the trusted range in the unit the fuel row shows, for the
    /// fuel row. None when there is no trusted range or it cannot be worked
    /// out.
    pub(super) fn fuel_top_for_row(&self) -> Option<f64> {
        let top = self.fuel_trusted_top()?;
        if let Some(v) = self.fuel_top_chained {
            return Some(v);
        }
        if self.fuel_top_chain_seen {
            return None;
        }
        if self.is_chained(FUEL_PID) {
            return None;
        }
        Some(top)
    }
}

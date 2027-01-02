//! Ordered override chains for vehicle values: target identifiers, stages,
//! local helpers, exclusive-helper closure, legacy self-reference detection,
//! and cycle checking.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;

use super::CustomPid;
use super::equation::{EquationValue, EquationValues, TorqueEquation};
use super::references::standard_pid;
use crate::fuel_economy::BuiltInDerived;

/// The value whose delivered output an override chain controls.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChainTarget {
    /// Standard Mode 01 PID (e.g. `0x2F` for `[012F]`).
    StandardPid(i32),
    /// J1939 parameter by SPN number (e.g. `185` for `spn{185}`).
    J1939Spn(u32),
    /// Built-in calculated value or manufacturer/own value by canonical name.
    Named(String),
}

impl ChainTarget {
    /// Stable storage key used in Garage JSON.
    pub fn key(&self) -> String {
        match self {
            Self::StandardPid(pid) => format!("pid:01{:02X}", pid & 0xFF),
            Self::J1939Spn(spn) => format!("spn:{spn}"),
            Self::Named(name) => format!("val:{name}"),
        }
    }

    /// Parses a stable storage key back into a target.
    pub fn from_key(key: &str) -> Option<Self> {
        if let Some(hex) = key.strip_prefix("pid:") {
            let pid = standard_pid(hex)?;
            Some(Self::StandardPid(i32::from(pid)))
        } else if let Some(num) = key.strip_prefix("spn:") {
            Some(Self::J1939Spn(num.parse().ok()?))
        } else if let Some(name) = key.strip_prefix("val:") {
            let name = name.trim();
            (!name.is_empty()).then(|| Self::Named(name.to_string()))
        } else {
            None
        }
    }

    /// Formula-valid name shown in diagnostics and cycle paths.
    pub fn display_name(&self) -> String {
        match self {
            Self::StandardPid(pid) => format!("[01{:02X}]", pid & 0xFF),
            Self::J1939Spn(spn) => format!("spn{{{spn}}}"),
            Self::Named(name) => format!("val{{{name}}}"),
        }
    }

    /// Whether a `[pid]` reference in a formula points to this target.
    pub fn matches_pid_ref(&self, pid_ref: &str) -> bool {
        match self {
            Self::StandardPid(pid) => standard_pid(pid_ref).map(i32::from) == Some(*pid),
            _ => false,
        }
    }

    /// Whether a `spn{N}` reference points to this target.
    pub fn matches_spn(&self, spn: u32) -> bool {
        matches!(self, Self::J1939Spn(t) if *t == spn)
    }

    /// Whether a `val{Name}` reference points to this target.
    pub fn matches_name(&self, name: &str) -> bool {
        matches!(self, Self::Named(t) if t.trim().eq_ignore_ascii_case(name.trim()))
    }
}

impl fmt::Display for ChainTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display_name())
    }
}

pub use caruspex_equation::chains::{
    ChainValue, convert_stage_output, eval_formula_stage_with, stage_is_identity,
};
pub use caruspex_equation::{ChainStage, LocalHelper};

fn plain_unit(unit: &str) -> String {
    let text = unit
        .trim()
        .to_ascii_lowercase()
        .replace('\u{00ba}', "\u{00b0}");
    match text.as_str() {
        "c" | "degc" | "deg c" | "celsius" => "\u{00b0}c".into(),
        "f" | "degf" | "deg f" | "fahrenheit" => "\u{00b0}f".into(),
        "kph" | "kmh" => "km/h".into(),
        "miles" | "mile" => "mi".into(),
        "kilometers" | "kilometer" | "kilometres" | "kilometre" => "km".into(),
        "litre" | "litres" | "liter" | "liters" => "l".into(),
        "us gal" | "gallon" | "gallons" => "gal".into(),
        "uk gal" => "imp gal".into(),
        "percent" => "%".into(),
        "volt" | "volts" => "v".into(),
        "amps" => "a".into(),
        "ft-lb" | "ft\u{00b7}lb" | "lb-ft" => "lb\u{00b7}ft".into(),
        "sec" | "seconds" => "s".into(),
        "gph" => "gal/h".into(),
        "lph" => "l/h".into(),
        "1/min" | "u/min" | "min\u{207b}\u{00b9}" => "rpm".into(),
        "us mpg" => "mpg".into(),
        "uk mpg" => "imp mpg".into(),
        _ => text,
    }
}

fn unit_spec(unit: &str) -> Option<(&'static str, f64, f64)> {
    match unit {
        "\u{00b0}c" => Some(("temperature", 1.0, 0.0)),
        "\u{00b0}f" => Some(("temperature", 5.0 / 9.0, -160.0 / 9.0)),
        "k" => Some(("temperature", 1.0, -273.15)),
        "kpa" => Some(("pressure", 1.0, 0.0)),
        "bar" => Some(("pressure", 100.0, 0.0)),
        "mbar" | "hpa" => Some(("pressure", 0.1, 0.0)),
        "mpa" => Some(("pressure", 1000.0, 0.0)),
        "psi" => Some(("pressure", 6.894_757_293, 0.0)),
        "inhg" => Some(("pressure", 3.386_389, 0.0)),
        "km/h" => Some(("speed", 1.0, 0.0)),
        "mph" => Some(("speed", 1.609_344, 0.0)),
        "m/s" => Some(("speed", 3.6, 0.0)),
        "km" => Some(("distance", 1.0, 0.0)),
        "mi" => Some(("distance", 1.609_344, 0.0)),
        "m" => Some(("distance", 0.001, 0.0)),
        "l" => Some(("volume", 1.0, 0.0)),
        "ml" => Some(("volume", 0.001, 0.0)),
        "gal" => Some(("volume", 3.785_411_784, 0.0)),
        "imp gal" => Some(("volume", 4.546_09, 0.0)),
        "v" => Some(("voltage", 1.0, 0.0)),
        "mv" => Some(("voltage", 0.001, 0.0)),
        "a" => Some(("current", 1.0, 0.0)),
        "ma" => Some(("current", 0.001, 0.0)),
        "g/s" => Some(("mass flow", 1.0, 0.0)),
        "kg/h" => Some(("mass flow", 1.0 / 3.6, 0.0)),
        "lb/min" => Some(("mass flow", 7.559_872_83, 0.0)),
        "l/h" => Some(("volume flow", 1.0, 0.0)),
        "gal/h" => Some(("volume flow", 3.785_411_784, 0.0)),
        "imp gal/h" => Some(("volume flow", 4.546_09, 0.0)),
        "km/l" => Some(("economy", 1.0, 0.0)),
        "mpg" => Some(("economy", 1.609_344 / 3.785_411_784, 0.0)),
        "imp mpg" => Some(("economy", 1.609_344 / 4.546_09, 0.0)),
        "s" => Some(("time", 1.0, 0.0)),
        "ms" => Some(("time", 0.001, 0.0)),
        "min" => Some(("time", 60.0, 0.0)),
        "h" => Some(("time", 3600.0, 0.0)),
        "nm" => Some(("torque", 1.0, 0.0)),
        "lb\u{00b7}ft" => Some(("torque", 1.355_817_948_3, 0.0)),
        _ => None,
    }
}

/// Converts a source-stage reading from its own unit into the target's unit.
/// Returns the value unchanged when either unit is empty or both match; returns
/// None when the units are incompatible or produce a non-finite number.
pub fn convert_stage_unit(value: f64, from_unit: &str, to_unit: &str) -> Option<f64> {
    if !value.is_finite() {
        return None;
    }
    let a = plain_unit(from_unit);
    let b = plain_unit(to_unit);
    if a.is_empty() || b.is_empty() || a == b {
        return Some(value);
    }
    if a == "l/100km" || a == "l/100 km" {
        if b == "km/l" {
            return (value > 0.0)
                .then_some(100.0 / value)
                .filter(|v| v.is_finite());
        }
        return None;
    }
    if b == "l/100km" || b == "l/100 km" {
        if a == "km/l" {
            return (value > 0.0)
                .then_some(100.0 / value)
                .filter(|v| v.is_finite());
        }
        return None;
    }
    let (ka, fa, oa) = unit_spec(&a)?;
    let (kb, fb, ob) = unit_spec(&b)?;
    if ka != kb {
        return None;
    }
    let base = value * fa + oa;
    let out = (base - ob) / fb;
    out.is_finite().then_some(out)
}

/// A consumer outside override chains (tile, board, logger, alarm, standalone
/// formula) that uses a custom value key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutsideConsumer {
    pub key: i32,
    pub label: String,
}

/// Exclusive helper closure per `(target_key, stage_id)`.
pub type ExclusiveHelperMap = BTreeMap<(String, String), BTreeSet<i32>>;

/// One formula inside a stage (or its exclusive helpers) that directly refers
/// to the stage's own target value instead of `INPUT()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegacySelfRef {
    pub formula_name: String,
    pub formula: String,
}

/// A cycle found in a car's override chains and formulas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CycleError {
    /// Complete cycle path from the repeating node back to itself.
    pub path: Vec<String>,
    /// Named outside consumer when a helper could not be treated as exclusive.
    pub outside_user: Option<String>,
}

impl fmt::Display for CycleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.path.join(" -> "))?;
        if let Some(user) = &self.outside_user {
            write!(f, " (used outside stage by {user})")?;
        }
        Ok(())
    }
}

/// The saved values by what a formula names them with. The first one of the
/// list counts, and a full name before a short one.
struct PoolIndex<'a> {
    keys: HashMap<i32, &'a CustomPid>,
    names: HashMap<String, &'a CustomPid>,
    short_names: HashMap<String, &'a CustomPid>,
    requests: HashMap<u64, &'a CustomPid>,
}

impl<'a> PoolIndex<'a> {
    fn new(pool: &'a [CustomPid]) -> Self {
        let mut out = Self {
            keys: HashMap::with_capacity(pool.len()),
            names: HashMap::with_capacity(pool.len()),
            short_names: HashMap::with_capacity(pool.len()),
            requests: HashMap::with_capacity(pool.len()),
        };
        for p in pool {
            out.keys.entry(p.key).or_insert(p);
            out.names.entry(plain(&p.name)).or_insert(p);
            out.short_names.entry(plain(&p.short_name)).or_insert(p);
            if let Ok(request) = u64::from_str_radix(&p.request, 16) {
                out.requests.entry(request).or_insert(p);
            }
        }
        out
    }

    fn by_name(&self, name: &str) -> Option<&'a CustomPid> {
        let wanted = plain(name);
        self.names
            .get(&wanted)
            .or_else(|| self.short_names.get(&wanted))
            .copied()
    }

    fn by_request(&self, request: &str) -> Option<&'a CustomPid> {
        let wanted = u64::from_str_radix(request, 16).ok()?;
        self.requests.get(&wanted).copied()
    }

    fn by_key(&self, key: i32) -> Option<&'a CustomPid> {
        self.keys.get(&key).copied()
    }
}

fn plain(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}

/// The names of the local helpers of a stage.
fn helper_names(stage: &ChainStage) -> HashSet<String> {
    stage.helpers.iter().map(|h| plain(&h.name)).collect()
}

/// Custom PID keys directly referenced by `equation` (outside quotes and
/// `RAW(...)`, and excluding local helper names).
fn direct_custom_refs(equation: &str, local_names: &HashSet<String>, pool: &PoolIndex) -> Vec<i32> {
    let eq = TorqueEquation::new(equation);
    let mut keys = Vec::new();
    for name in eq.named_refs() {
        if local_names.contains(&name.to_ascii_lowercase()) {
            continue;
        }
        if let Some(p) = pool.by_name(&name)
            && !keys.contains(&p.key)
        {
            keys.push(p.key);
        }
    }
    for pid_ref in eq.pid_refs() {
        if standard_pid(&pid_ref).is_some() {
            continue;
        }
        if let Some(p) = pool.by_request(&pid_ref)
            && !keys.contains(&p.key)
        {
            keys.push(p.key);
        }
    }
    keys
}

fn formula_references_target(
    equation: &str,
    target: &ChainTarget,
    local_names: &HashSet<String>,
) -> bool {
    let eq = TorqueEquation::new(equation);
    match target {
        ChainTarget::StandardPid(_) => eq.pid_refs().iter().any(|r| target.matches_pid_ref(r)),
        ChainTarget::J1939Spn(_) => eq.spn_refs().iter().any(|&s| target.matches_spn(s)),
        ChainTarget::Named(_) => eq
            .named_refs()
            .iter()
            .filter(|n| !local_names.contains(&n.to_ascii_lowercase()))
            .any(|n| target.matches_name(n)),
    }
}

/// Computes the exclusive helper closure of each enabled stage.
///
/// A custom value belongs to a stage's exclusive closure when it is reachable
/// from that stage, no outside consumer uses it, and no other enabled stage
/// reaches it.
pub fn exclusive_helpers(
    chains: &BTreeMap<ChainTarget, Vec<ChainStage>>,
    pool: &[CustomPid],
    outside: &[OutsideConsumer],
) -> ExclusiveHelperMap {
    exclusive_in(chains, &PoolIndex::new(pool), outside)
}

fn exclusive_in(
    chains: &BTreeMap<ChainTarget, Vec<ChainStage>>,
    pool: &PoolIndex,
    outside: &[OutsideConsumer],
) -> ExclusiveHelperMap {
    let mut reachable: BTreeMap<(String, String), BTreeSet<i32>> = BTreeMap::new();
    for (target, stages) in chains {
        let tkey = target.key();
        for stage in stages.iter().filter(|s| s.enabled) {
            let local_names = helper_names(stage);
            let mut visited = BTreeSet::new();
            let mut stack: Vec<i32> = Vec::new();
            if let Some(k) = stage.source_key {
                stack.push(k);
            }
            if !stage.formula.is_empty() {
                stack.extend(direct_custom_refs(&stage.formula, &local_names, pool));
            }
            for h in &stage.helpers {
                stack.extend(direct_custom_refs(&h.equation, &local_names, pool));
            }
            while let Some(k) = stack.pop() {
                if !visited.insert(k) {
                    continue;
                }
                if let Some(p) = pool.by_key(k) {
                    let empty = HashSet::new();
                    for next in direct_custom_refs(&p.equation, &empty, pool) {
                        if !visited.contains(&next) {
                            stack.push(next);
                        }
                    }
                }
            }
            reachable.insert((tkey.clone(), stage.id.clone()), visited);
        }
    }

    // Keys used by an outside consumer or by more than one enabled stage are
    // not exclusive, nor is anything reachable from a non-exclusive key.
    let mut non_exclusive: HashSet<i32> = outside.iter().map(|c| c.key).collect();
    let mut stage_count: HashMap<i32, usize> = HashMap::new();
    for keys in reachable.values() {
        for &k in keys {
            *stage_count.entry(k).or_insert(0) += 1;
        }
    }
    for (k, count) in stage_count {
        if count > 1 {
            non_exclusive.insert(k);
        }
    }
    let mut propagate: Vec<i32> = non_exclusive.iter().copied().collect();
    let empty = HashSet::new();
    while let Some(k) = propagate.pop() {
        if let Some(p) = pool.by_key(k) {
            for next in direct_custom_refs(&p.equation, &empty, pool) {
                if non_exclusive.insert(next) {
                    propagate.push(next);
                }
            }
        }
    }

    let mut out = ExclusiveHelperMap::new();
    for (id, keys) in reachable {
        let excl: BTreeSet<i32> = keys
            .into_iter()
            .filter(|k| !non_exclusive.contains(k))
            .collect();
        out.insert(id, excl);
    }
    out
}

/// Detects parsed direct self-references to `target` inside a stage (its
/// formula, local helpers, or exclusive custom helpers). Text inside single
/// quotes and `RAW(...)` are ignored.
pub fn detect_legacy_self_refs(
    target: &ChainTarget,
    stage: &ChainStage,
    exclusive: &BTreeSet<i32>,
    pool: &[CustomPid],
) -> Vec<LegacySelfRef> {
    let mut hits = Vec::new();
    let local_names = helper_names(stage);
    if !stage.formula.is_empty() && formula_references_target(&stage.formula, target, &local_names)
    {
        hits.push(LegacySelfRef {
            formula_name: stage.id.clone(),
            formula: stage.formula.clone(),
        });
    }
    for h in &stage.helpers {
        if formula_references_target(&h.equation, target, &local_names) {
            hits.push(LegacySelfRef {
                formula_name: h.name.clone(),
                formula: h.equation.clone(),
            });
        }
    }
    let empty = HashSet::new();
    for &k in exclusive {
        if let Some(p) = pool.iter().find(|p| p.key == k)
            && formula_references_target(&p.equation, target, &empty)
        {
            hits.push(LegacySelfRef {
                formula_name: p.name.clone(),
                formula: p.equation.clone(),
            });
        }
    }
    hits
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum GraphNode {
    Target(ChainTarget),
    Stage(ChainTarget, usize),
    Custom(i32),
}

/// What the chains depend on, node by node. Only what a chain reaches is
/// looked at: imported formulas that name each other are no business of a
/// chain that does not use them.
struct Graph<'a> {
    chains: &'a BTreeMap<ChainTarget, Vec<ChainStage>>,
    pool: PoolIndex<'a>,
    /// The stage an exclusive helper belongs to.
    owner: HashMap<i32, (&'a ChainTarget, usize)>,
}

impl<'a> Graph<'a> {
    fn label(&self, node: &GraphNode) -> String {
        match node {
            GraphNode::Target(t) => t.display_name(),
            GraphNode::Stage(t, idx) => format!("{} stage {}", t.display_name(), idx + 1),
            GraphNode::Custom(k) => self
                .pool
                .by_key(*k)
                .map(|p| format!("val{{{}}}", p.name))
                .unwrap_or_else(|| format!("custom#{k}")),
        }
    }

    fn stages(&self, target: &ChainTarget) -> &'a [ChainStage] {
        self.chains.get(target).map_or(&[], Vec::as_slice)
    }

    /// The enabled stage before this one.
    fn before(&self, target: &ChainTarget, idx: usize) -> Option<GraphNode> {
        self.stages(target)[..idx]
            .iter()
            .rposition(|s| s.enabled)
            .map(|i| GraphNode::Stage(target.clone(), i))
    }

    fn next(&self, node: &GraphNode) -> Vec<GraphNode> {
        let mut out = Vec::new();
        match node {
            GraphNode::Target(target) => {
                let last = self.stages(target).iter().rposition(|s| s.enabled);
                out.extend(last.map(|i| GraphNode::Stage(target.clone(), i)));
            }
            GraphNode::Stage(target, idx) => {
                let stage = &self.stages(target)[*idx];
                let before = self.before(target, *idx);
                let local_names = helper_names(stage);
                out.extend(stage.source_key.map(GraphNode::Custom));
                let equations = std::iter::once(stage.formula.as_str())
                    .chain(stage.helpers.iter().map(|h| h.equation.as_str()));
                for equation in equations.filter(|e| !e.is_empty()) {
                    self.add_references(
                        &mut out,
                        equation,
                        &local_names,
                        Some(target),
                        before.as_ref(),
                    );
                }
            }
            GraphNode::Custom(key) => {
                let Some(pid) = self.pool.by_key(*key) else {
                    return out;
                };
                if let Some(derived) = BuiltInDerived::from_key(*key) {
                    out.extend(
                        below_empty_sources(derived)
                            .into_iter()
                            .map(GraphNode::Target),
                    );
                    return out;
                }
                let owner = self.owner.get(key);
                let before = owner.and_then(|(target, idx)| self.before(target, *idx));
                self.add_references(
                    &mut out,
                    &pid.equation,
                    &HashSet::new(),
                    owner.map(|(target, _)| *target),
                    before.as_ref(),
                );
            }
        }
        out
    }

    /// Inside a stage its own target means what the stage before gave.
    fn add_references(
        &self,
        out: &mut Vec<GraphNode>,
        equation: &str,
        local_names: &HashSet<String>,
        own: Option<&ChainTarget>,
        before: Option<&GraphNode>,
    ) {
        let eq = TorqueEquation::new(equation);
        if eq.uses_input() {
            out.extend(before.cloned());
        }
        let node = |target: ChainTarget| {
            if own == Some(&target) {
                before.cloned()
            } else {
                Some(GraphNode::Target(target))
            }
        };
        for spn in eq.spn_refs() {
            out.extend(node(ChainTarget::J1939Spn(spn)));
        }
        for pid_ref in eq.pid_refs() {
            if let Some(pid) = standard_pid(&pid_ref) {
                out.extend(node(ChainTarget::StandardPid(i32::from(pid))));
            } else if let Some(p) = self.pool.by_request(&pid_ref) {
                out.push(GraphNode::Custom(p.key));
            }
        }
        for name in eq.named_refs() {
            if local_names.contains(&plain(&name)) {
                continue;
            }
            if own.is_some_and(|t| t.matches_name(&name)) {
                out.extend(before.cloned());
                continue;
            }
            if let Some(target) = self.chains.keys().find(|k| k.matches_name(&name)) {
                out.push(GraphNode::Target(target.clone()));
            }
            if let Some(p) = self.pool.by_name(&name) {
                out.push(GraphNode::Custom(p.key));
            }
        }
    }

    /// The cycles met on the way through everything the chains reach, at
    /// least one of each group of values that depend on each other. With
    /// `all_formulas`, formulas that no chain reaches are searched too. Not
    /// recursive: a list of thousands of formulas that each name the next
    /// one must not use up the stack.
    fn cycles(&self, all_formulas: bool) -> Vec<Vec<GraphNode>> {
        struct Open {
            node: GraphNode,
            next: std::vec::IntoIter<GraphNode>,
        }
        let mut out = Vec::new();
        // The place on the path while a node is open, None once it is done.
        let mut seen: HashMap<GraphNode, Option<usize>> = HashMap::new();
        let mut starts: Vec<GraphNode> =
            self.chains.keys().cloned().map(GraphNode::Target).collect();
        if all_formulas {
            let mut formulas: Vec<i32> = self.pool.keys.keys().copied().collect();
            formulas.sort_unstable();
            starts.extend(formulas.into_iter().map(GraphNode::Custom));
        }
        for start in starts {
            if seen.contains_key(&start) {
                continue;
            }
            seen.insert(start.clone(), Some(0));
            let mut path = vec![Open {
                next: self.next(&start).into_iter(),
                node: start,
            }];
            while let Some(open) = path.last_mut() {
                let Some(node) = open.next.next() else {
                    seen.insert(open.node.clone(), None);
                    path.pop();
                    continue;
                };
                match seen.get(&node) {
                    Some(Some(at)) => {
                        out.push(path[*at..].iter().map(|o| o.node.clone()).collect());
                    }
                    Some(None) => {}
                    None => {
                        seen.insert(node.clone(), Some(path.len()));
                        path.push(Open {
                            next: self.next(&node).into_iter(),
                            node,
                        });
                    }
                }
            }
        }
        out
    }

    fn error(&self, cycle: &[GraphNode], outside: &[OutsideConsumer]) -> CycleError {
        let mut path: Vec<String> = cycle.iter().map(|n| self.label(n)).collect();
        path.extend(cycle.first().map(|n| self.label(n)));
        let outside_user = cycle.iter().find_map(|n| match n {
            GraphNode::Custom(k) => outside
                .iter()
                .find(|c| c.key == *k)
                .map(|c| c.label.clone()),
            _ => None,
        });
        CycleError { path, outside_user }
    }
}

/// What a value below empty is counted from. Without this a chain of the fuel
/// level could read the count that the level itself starts.
fn below_empty_sources(derived: BuiltInDerived) -> Vec<ChainTarget> {
    let named = |d: BuiltInDerived| ChainTarget::Named(d.name().to_string());
    let level = ChainTarget::StandardPid(0x2F);
    match derived {
        BuiltInDerived::FuelBelowEmpty | BuiltInDerived::DistanceBelowEmpty => vec![level],
        BuiltInDerived::FuelBelowEmptyPercent => vec![level, named(BuiltInDerived::FuelBelowEmpty)],
        BuiltInDerived::FuelReserveRemainingBelowEmpty => vec![
            level,
            named(BuiltInDerived::FuelBelowEmpty),
            named(BuiltInDerived::FuelReserveBelowEmpty),
        ],
        BuiltInDerived::DistanceReserveRemainingBelowEmpty => vec![
            level,
            named(BuiltInDerived::FuelBelowEmpty),
            named(BuiltInDerived::FuelReserveBelowEmpty),
            named(BuiltInDerived::FuelReserveRemainingBelowEmpty),
            named(BuiltInDerived::FuelEconomy),
            ChainTarget::J1939Spn(185),
        ],
        _ => Vec::new(),
    }
}

/// The graph of these chains, and the exclusive helpers of their stages.
fn graph<'a>(
    chains: &'a BTreeMap<ChainTarget, Vec<ChainStage>>,
    pool: &'a [CustomPid],
    outside: &[OutsideConsumer],
) -> (Graph<'a>, ExclusiveHelperMap) {
    let pool = PoolIndex::new(pool);
    let exclusive = exclusive_in(chains, &pool, outside);
    let mut owner = HashMap::new();
    for (target, stages) in chains {
        for (idx, stage) in stages.iter().enumerate().filter(|(_, s)| s.enabled) {
            for key in exclusive
                .get(&(target.key(), stage.id.clone()))
                .into_iter()
                .flatten()
            {
                owner.insert(*key, (target, idx));
            }
        }
    }
    let graph = Graph {
        chains,
        pool,
        owner,
    };
    (graph, exclusive)
}

/// A dependency cycle among the saved formulas and the chains, wherever it
/// starts. Unlike check_cycles, this also looks at formulas that no chain
/// uses.
pub fn dependency_cycle(
    chains: &BTreeMap<ChainTarget, Vec<ChainStage>>,
    pool: &[CustomPid],
) -> Option<CycleError> {
    let (graph, _) = graph(chains, pool, &[]);
    graph
        .cycles(true)
        .first()
        .map(|cycle| graph.error(cycle, &[]))
}

/// Imported formulas that are in a loop, or that read a formula in a loop,
/// with the loop path that caused each one to be left out.
pub fn imported_formulas_in_or_reading_loops(
    chains: &BTreeMap<ChainTarget, Vec<ChainStage>>,
    pool: &[CustomPid],
    imported_keys: &BTreeSet<i32>,
) -> Vec<(i32, String, Vec<String>)> {
    let (graph, _) = graph(chains, pool, &[]);
    let mut nodes: Vec<GraphNode> = graph
        .chains
        .keys()
        .cloned()
        .map(GraphNode::Target)
        .collect();
    nodes.extend(graph.pool.keys.keys().copied().map(GraphNode::Custom));
    for (target, stages) in graph.chains {
        for idx in 0..stages.len() {
            nodes.push(GraphNode::Stage(target.clone(), idx));
        }
    }
    let mut edges: HashMap<GraphNode, Vec<GraphNode>> = HashMap::new();
    for node in &nodes {
        edges.insert(node.clone(), graph.next(node));
    }
    let mut loop_nodes: HashSet<GraphNode> = HashSet::new();
    for start in &nodes {
        let mut stack = edges.get(start).cloned().unwrap_or_default();
        let mut seen = HashSet::new();
        let mut reaches_self = false;
        while let Some(node) = stack.pop() {
            if &node == start {
                reaches_self = true;
                break;
            }
            if !seen.insert(node.clone()) {
                continue;
            }
            if let Some(next) = edges.get(&node) {
                stack.extend(next.iter().cloned());
            }
        }
        if reaches_self {
            loop_nodes.insert(start.clone());
        }
    }
    let mut readers: HashMap<GraphNode, Vec<GraphNode>> = HashMap::new();
    for (from, next) in &edges {
        for to in next {
            readers.entry(to.clone()).or_default().push(from.clone());
        }
    }
    let mut blocked = loop_nodes.clone();
    let mut stack: Vec<GraphNode> = loop_nodes.iter().cloned().collect();
    while let Some(node) = stack.pop() {
        if let Some(list) = readers.get(&node) {
            for reader in list {
                if blocked.insert(reader.clone()) {
                    stack.push(reader.clone());
                }
            }
        }
    }
    let cycles = graph.cycles(true);
    let mut out = Vec::new();
    for key in imported_keys {
        let node = GraphNode::Custom(*key);
        if !blocked.contains(&node) {
            continue;
        }
        let name = graph
            .pool
            .by_key(*key)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| format!("custom#{key}"));
        let path = cycles
            .iter()
            .find(|cycle| cycle.contains(&node) || cycle.iter().any(|n| blocked.contains(n)))
            .map(|cycle| graph.error(cycle, &[]).path)
            .unwrap_or_default();
        out.push((*key, name, path));
    }
    out
}

/// Checks the enabled chains and everything they use for dependency cycles.
/// Returns the exclusive helper map on success, or the complete cycle path on
/// failure.
pub fn check_cycles(
    chains: &BTreeMap<ChainTarget, Vec<ChainStage>>,
    pool: &[CustomPid],
    outside: &[OutsideConsumer],
) -> Result<ExclusiveHelperMap, CycleError> {
    if chains.is_empty() {
        return Ok(ExclusiveHelperMap::new());
    }
    let (graph, exclusive) = graph(chains, pool, outside);
    match graph.cycles(false).first() {
        Some(cycle) => Err(graph.error(cycle, outside)),
        None => Ok(exclusive),
    }
}

/// The chains that are part of a cycle and must not run, and the first cycle
/// to tell the user about. The other chains go on.
pub fn chains_in_cycles(
    chains: &BTreeMap<ChainTarget, Vec<ChainStage>>,
    pool: &[CustomPid],
) -> (BTreeSet<ChainTarget>, Option<CycleError>) {
    let mut blocked = BTreeSet::new();
    let mut first = None;
    let mut left = chains.clone();
    // A second cycle can hide behind the first one.
    while !left.is_empty() {
        let (graph, _) = graph(&left, pool, &[]);
        let cycles = graph.cycles(false);
        if first.is_none() {
            first = cycles.first().map(|c| graph.error(c, &[]));
        }
        let found: BTreeSet<ChainTarget> = cycles
            .iter()
            .flatten()
            .filter_map(|n| match n {
                GraphNode::Target(t) | GraphNode::Stage(t, _) => Some(t.clone()),
                GraphNode::Custom(_) => None,
            })
            .filter(|t| left.contains_key(t))
            .collect();
        if found.is_empty() {
            break;
        }
        left.retain(|t, _| !found.contains(t));
        blocked.extend(found);
    }
    (blocked, first)
}

/// Evaluates a stage (or its local/exclusive helper) with `INPUT()` and
/// transparent legacy self-reference substitution.
pub struct StageValues<'a> {
    inner: &'a dyn EquationValues,
    target: &'a ChainTarget,
    input_value: Option<EquationValue>,
    local_helpers: &'a HashMap<String, EquationValue>,
    substituted: Cell<bool>,
}

impl<'a> StageValues<'a> {
    pub fn new(
        inner: &'a dyn EquationValues,
        target: &'a ChainTarget,
        input_value: Option<EquationValue>,
        local_helpers: &'a HashMap<String, EquationValue>,
    ) -> Self {
        Self {
            inner,
            target,
            input_value,
            local_helpers,
            substituted: Cell::new(false),
        }
    }

    /// Whether a legacy self-reference to `target` was substituted with
    /// `INPUT()` during evaluation.
    pub fn substituted(&self) -> bool {
        self.substituted.get()
    }
}

impl EquationValues for StageValues<'_> {
    fn baro_psi(&self) -> Option<f64> {
        self.inner.baro_psi()
    }

    fn named(&self, name: &str) -> Option<EquationValue> {
        let key = name.trim().to_ascii_lowercase();
        if let Some(v) = self.local_helpers.get(&key) {
            return Some(v.clone());
        }
        if self.target.matches_name(name) {
            self.substituted.set(true);
            return self.input_value.clone();
        }
        self.inner.named(name)
    }

    fn by_pid(&self, pid: &str) -> Option<EquationValue> {
        if self.target.matches_pid_ref(pid) {
            self.substituted.set(true);
            return self.input_value.clone();
        }
        self.inner.by_pid(pid)
    }

    fn knows(&self, reference: &str) -> bool {
        let key = reference.trim().to_ascii_lowercase();
        self.local_helpers.contains_key(&key)
            || self.target.matches_name(reference)
            || self.target.matches_pid_ref(reference)
            || self.inner.knows(reference)
    }

    fn car_setting(&self, name: &str) -> Option<f64> {
        self.inner.car_setting(name)
    }

    fn car_value(&self, name: &str) -> Option<EquationValue> {
        self.inner.car_value(name)
    }

    fn input(&self) -> Option<EquationValue> {
        self.input_value.clone()
    }

    fn spn(&self, spn: u32) -> Option<EquationValue> {
        if self.target.matches_spn(spn) {
            self.substituted.set(true);
            return self.input_value.clone();
        }
        self.inner.spn(spn)
    }

    fn raw_pid(&self, pid: &str) -> Option<EquationValue> {
        self.inner.raw_pid(pid)
    }

    fn raw_spn(&self, spn: u32) -> Option<EquationValue> {
        self.inner.raw_spn(spn)
    }

    fn raw_named(&self, name: &str) -> Option<EquationValue> {
        self.inner.raw_named(name)
    }
}

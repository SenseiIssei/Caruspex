//! Ordered override chains for vehicle values: target identifiers, stages,
//! local helpers, exclusive-helper closure, legacy self-reference detection,
//! and cycle checking.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;

use super::CustomPid;
use super::equation::{EquationValue, EquationValues, TorqueEquation};
use super::references::standard_pid;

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

/// A named helper expression scoped to a single override stage.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocalHelper {
    pub name: String,
    pub equation: String,
    pub keep_state: bool,
}

/// One ordered stage in a target's override chain.
#[derive(Clone, Debug, PartialEq)]
pub struct ChainStage {
    pub id: String,
    pub owner: String,
    /// Inline formula. Empty when the stage directly delivers `source_key`.
    pub formula: String,
    /// Local helper expressions evaluated before `formula` inside this stage.
    pub helpers: Vec<LocalHelper>,
    /// Optional resolved key of an own/pack/built-in value when this stage
    /// references a stored value rather than an inline formula.
    pub source_key: Option<i32>,
    /// Linear unit conversion applied once to the stage output.
    pub factor: f64,
    pub offset: f64,
    pub enabled: bool,
    pub keep_state: bool,
}

impl Default for ChainStage {
    fn default() -> Self {
        Self {
            id: String::new(),
            owner: "user".to_string(),
            formula: String::new(),
            helpers: Vec::new(),
            source_key: None,
            factor: 1.0,
            offset: 0.0,
            enabled: true,
            keep_state: false,
        }
    }
}

impl ChainStage {
    /// Whether this stage reads `INPUT()` in its formula or any local helper.
    pub fn uses_input(&self) -> bool {
        if !self.formula.is_empty() && TorqueEquation::new(&self.formula).uses_input() {
            return true;
        }
        self.helpers
            .iter()
            .any(|h| TorqueEquation::new(&h.equation).uses_input())
    }

    /// Applies the stage's linear unit conversion once.
    pub fn scale(&self, value: f64) -> Option<f64> {
        let out = value * self.factor + self.offset;
        out.is_finite().then_some(out)
    }
}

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

fn find_custom_by_name<'a>(pool: &'a [CustomPid], name: &str) -> Option<&'a CustomPid> {
    let wanted = name.trim();
    pool.iter()
        .find(|p| p.name.trim().eq_ignore_ascii_case(wanted))
        .or_else(|| {
            pool.iter()
                .find(|p| p.short_name.trim().eq_ignore_ascii_case(wanted))
        })
}

fn find_custom_by_request<'a>(pool: &'a [CustomPid], req: &str) -> Option<&'a CustomPid> {
    let wanted = u64::from_str_radix(req, 16).ok()?;
    pool.iter()
        .find(|p| u64::from_str_radix(&p.request, 16).ok() == Some(wanted))
}

fn find_custom_by_key(pool: &[CustomPid], key: i32) -> Option<&CustomPid> {
    pool.iter().find(|p| p.key == key)
}

/// Custom PID keys directly referenced by `equation` (outside quotes and
/// `RAW(...)`, and excluding local helper names).
fn direct_custom_refs(
    equation: &str,
    local_names: &HashSet<String>,
    pool: &[CustomPid],
) -> Vec<i32> {
    let eq = TorqueEquation::new(equation);
    let mut keys = Vec::new();
    for name in eq.named_refs() {
        if local_names.contains(&name.to_ascii_lowercase()) {
            continue;
        }
        if let Some(p) = find_custom_by_name(pool, &name)
            && !keys.contains(&p.key)
        {
            keys.push(p.key);
        }
    }
    for pid_ref in eq.pid_refs() {
        if standard_pid(&pid_ref).is_some() {
            continue;
        }
        if let Some(p) = find_custom_by_request(pool, &pid_ref)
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
    let mut reachable: BTreeMap<(String, String), BTreeSet<i32>> = BTreeMap::new();
    for (target, stages) in chains {
        let tkey = target.key();
        for stage in stages.iter().filter(|s| s.enabled) {
            let local_names: HashSet<String> = stage
                .helpers
                .iter()
                .map(|h| h.name.trim().to_ascii_lowercase())
                .collect();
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
                if let Some(p) = find_custom_by_key(pool, k) {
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
        if let Some(p) = find_custom_by_key(pool, k) {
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
    let local_names: HashSet<String> = stage
        .helpers
        .iter()
        .map(|h| h.name.trim().to_ascii_lowercase())
        .collect();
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
        if let Some(p) = find_custom_by_key(pool, k)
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

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum GraphNode {
    Target(ChainTarget),
    Stage(ChainTarget, usize),
    Custom(i32),
}

impl GraphNode {
    fn label(&self, pool: &[CustomPid]) -> String {
        match self {
            Self::Target(t) => t.display_name(),
            Self::Stage(t, idx) => format!("{} stage {}", t.display_name(), idx + 1),
            Self::Custom(k) => find_custom_by_key(pool, *k)
                .map(|p| format!("val{{{}}}", p.name))
                .unwrap_or_else(|| format!("custom#{k}")),
        }
    }
}

/// Checks all enabled chains, helpers, and custom values for dependency cycles.
/// Returns the exclusive helper map on success, or the complete cycle path on
/// failure.
pub fn check_cycles(
    chains: &BTreeMap<ChainTarget, Vec<ChainStage>>,
    pool: &[CustomPid],
    outside: &[OutsideConsumer],
) -> Result<ExclusiveHelperMap, CycleError> {
    let excl = exclusive_helpers(chains, pool, outside);
    let outside_by_key: HashMap<i32, &str> =
        outside.iter().map(|c| (c.key, c.label.as_str())).collect();

    let mut edges: BTreeMap<GraphNode, Vec<GraphNode>> = BTreeMap::new();

    let add_formula_edges = |edges: &mut Vec<GraphNode>,
                             equation: &str,
                             local_names: &HashSet<String>,
                             skip_target: Option<&ChainTarget>,
                             prev_node: Option<&GraphNode>| {
        let eq = TorqueEquation::new(equation);
        if eq.uses_input()
            && let Some(prev) = prev_node
        {
            edges.push(prev.clone());
        }
        for pid_ref in eq.pid_refs() {
            if let Some(pid) = standard_pid(&pid_ref) {
                let target = ChainTarget::StandardPid(i32::from(pid));
                if skip_target == Some(&target) {
                    if let Some(prev) = prev_node {
                        edges.push(prev.clone());
                    }
                } else {
                    edges.push(GraphNode::Target(target));
                }
            } else if let Some(p) = find_custom_by_request(pool, &pid_ref) {
                edges.push(GraphNode::Custom(p.key));
            }
        }
        for spn in eq.spn_refs() {
            let target = ChainTarget::J1939Spn(spn);
            if skip_target == Some(&target) {
                if let Some(prev) = prev_node {
                    edges.push(prev.clone());
                }
            } else {
                edges.push(GraphNode::Target(target));
            }
        }
        for name in eq.named_refs() {
            if local_names.contains(&name.to_ascii_lowercase()) {
                continue;
            }
            let target = ChainTarget::Named(name.clone());
            if skip_target.is_some_and(|st| st.matches_name(&name)) {
                if let Some(prev) = prev_node {
                    edges.push(prev.clone());
                }
            } else {
                if chains.keys().any(|k| k.matches_name(&name)) {
                    let canonical = chains
                        .keys()
                        .find(|k| k.matches_name(&name))
                        .cloned()
                        .unwrap_or(target);
                    edges.push(GraphNode::Target(canonical));
                }
                if let Some(p) = find_custom_by_name(pool, &name) {
                    edges.push(GraphNode::Custom(p.key));
                }
            }
        }
    };

    // Map each exclusive helper key to its owning (target, stage_idx).
    let mut exclusive_owner: HashMap<i32, (ChainTarget, usize)> = HashMap::new();

    for (target, stages) in chains {
        let enabled: Vec<(usize, &ChainStage)> = stages
            .iter()
            .enumerate()
            .filter(|(_, s)| s.enabled)
            .collect();
        if let Some(&(last_idx, _)) = enabled.last() {
            edges
                .entry(GraphNode::Target(target.clone()))
                .or_default()
                .push(GraphNode::Stage(target.clone(), last_idx));
        }
        let mut prev_enabled: Option<usize> = None;
        for (idx, stage) in enabled {
            let node = GraphNode::Stage(target.clone(), idx);
            let prev_node = prev_enabled.map(|p| GraphNode::Stage(target.clone(), p));
            let local_names: HashSet<String> = stage
                .helpers
                .iter()
                .map(|h| h.name.trim().to_ascii_lowercase())
                .collect();
            let stage_excl = excl
                .get(&(target.key(), stage.id.clone()))
                .cloned()
                .unwrap_or_default();
            for &hk in &stage_excl {
                exclusive_owner.insert(hk, (target.clone(), idx));
            }
            let list = edges.entry(node).or_default();
            if let Some(k) = stage.source_key {
                list.push(GraphNode::Custom(k));
            }
            if !stage.formula.is_empty() {
                add_formula_edges(
                    list,
                    &stage.formula,
                    &local_names,
                    Some(target),
                    prev_node.as_ref(),
                );
            }
            for h in &stage.helpers {
                add_formula_edges(
                    list,
                    &h.equation,
                    &local_names,
                    Some(target),
                    prev_node.as_ref(),
                );
            }
            prev_enabled = Some(idx);
        }
    }

    let empty = HashSet::new();
    for p in pool {
        let node = GraphNode::Custom(p.key);
        let list = edges.entry(node).or_default();
        if let Some((owner_target, stage_idx)) = exclusive_owner.get(&p.key) {
            let prev_node = chains.get(owner_target).and_then(|stages| {
                stages[..*stage_idx]
                    .iter()
                    .enumerate()
                    .rev()
                    .find(|(_, s)| s.enabled)
                    .map(|(i, _)| GraphNode::Stage(owner_target.clone(), i))
            });
            add_formula_edges(
                list,
                &p.equation,
                &empty,
                Some(owner_target),
                prev_node.as_ref(),
            );
        } else {
            add_formula_edges(list, &p.equation, &empty, None, None);
        }
    }

    // DFS cycle detection.
    let mut state: BTreeMap<GraphNode, u8> = BTreeMap::new(); // 0=unvisited, 1=visiting, 2=done
    let mut stack: Vec<GraphNode> = Vec::new();
    let nodes: Vec<GraphNode> = edges.keys().cloned().collect();

    fn dfs(
        u: &GraphNode,
        edges: &BTreeMap<GraphNode, Vec<GraphNode>>,
        state: &mut BTreeMap<GraphNode, u8>,
        stack: &mut Vec<GraphNode>,
        pool: &[CustomPid],
        outside_by_key: &HashMap<i32, &str>,
    ) -> Result<(), CycleError> {
        state.insert(u.clone(), 1);
        stack.push(u.clone());
        if let Some(nexts) = edges.get(u) {
            for v in nexts {
                match state.get(v).copied().unwrap_or(0) {
                    1 => {
                        let start = stack.iter().position(|n| n == v).unwrap_or(0);
                        let cycle_nodes = &stack[start..];
                        let mut path: Vec<String> =
                            cycle_nodes.iter().map(|n| n.label(pool)).collect();
                        path.push(v.label(pool));
                        let outside_user = cycle_nodes.iter().find_map(|n| match n {
                            GraphNode::Custom(k) => outside_by_key.get(k).map(|s| (*s).to_string()),
                            _ => None,
                        });
                        return Err(CycleError { path, outside_user });
                    }
                    0 => dfs(v, edges, state, stack, pool, outside_by_key)?,
                    _ => {}
                }
            }
        }
        stack.pop();
        state.insert(u.clone(), 2);
        Ok(())
    }

    for n in &nodes {
        if state.get(n).copied().unwrap_or(0) == 0 {
            dfs(n, &edges, &mut state, &mut stack, pool, &outside_by_key)?;
        }
    }

    Ok(excl)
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

//! Shared override chain stage types and formula-stage evaluator.
//!
//! Used by both Garage override chains (`caruspex-record` / `caruspex-app`) and
//! demo vehicle pack signal chains (`caruspex-demo`).

use std::collections::HashMap;

use crate::{
    EquationState, EquationValue, EquationValues, LookupTables, PackEvalContext, TorqueEquation,
};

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

/// Wraps an outer [`EquationValues`] with a stage's `INPUT()` value and its
/// stage-local helper results.
pub struct StageLocalValues<'a, V: EquationValues + ?Sized> {
    outer: &'a V,
    input: Option<f64>,
    locals: &'a HashMap<String, EquationValue>,
}

impl<'a, V: EquationValues + ?Sized> StageLocalValues<'a, V> {
    pub fn new(
        outer: &'a V,
        input: Option<f64>,
        locals: &'a HashMap<String, EquationValue>,
    ) -> Self {
        Self {
            outer,
            input,
            locals,
        }
    }
}

impl<V: EquationValues + ?Sized> EquationValues for StageLocalValues<'_, V> {
    fn baro_psi(&self) -> Option<f64> {
        self.outer.baro_psi()
    }
    fn named(&self, name: &str) -> Option<EquationValue> {
        if let Some(value) = self.locals.get(name) {
            return Some(value.clone());
        }
        self.outer.named(name)
    }
    fn previous_named(&self, name: &str) -> Option<EquationValue> {
        if let Some(value) = self.locals.get(name) {
            return Some(value.clone());
        }
        self.outer.previous_named(name)
    }
    fn by_pid(&self, pid: &str) -> Option<EquationValue> {
        self.outer.by_pid(pid)
    }
    fn knows(&self, reference: &str) -> bool {
        self.locals.contains_key(reference) || self.outer.knows(reference)
    }
    fn car_setting(&self, name: &str) -> Option<f64> {
        self.outer.car_setting(name)
    }
    fn car_value(&self, name: &str) -> Option<EquationValue> {
        self.outer.car_value(name)
    }
    fn input(&self) -> Option<EquationValue> {
        self.input
            .filter(|v| v.is_finite())
            .map(EquationValue::Number)
    }
    fn spn(&self, spn: u32) -> Option<EquationValue> {
        self.outer.spn(spn)
    }
    fn raw_pid(&self, pid: &str) -> Option<EquationValue> {
        self.outer.raw_pid(pid)
    }
    fn raw_spn(&self, spn: u32) -> Option<EquationValue> {
        self.outer.raw_spn(spn)
    }
    fn raw_named(&self, name: &str) -> Option<EquationValue> {
        self.outer.raw_named(name)
    }
}

/// Evaluate one compiled formula stage by running its local helpers in order,
/// then its stage formula, extracting a finite number, and applying `spec.scale`.
pub fn eval_formula_stage_with<T>(
    spec: &ChainStage,
    formula: &T,
    helpers: &[(String, T)],
    mut eval_one: impl FnMut(&T, &HashMap<String, EquationValue>) -> Option<EquationValue>,
) -> Option<f64> {
    let mut locals: HashMap<String, EquationValue> = HashMap::new();
    for (name, helper) in helpers {
        if let Some(value) = eval_one(helper, &locals) {
            locals.insert(name.clone(), value);
        }
    }
    eval_one(formula, &locals)
        .and_then(|v| v.number())
        .filter(|v| v.is_finite())
        .and_then(|v| spec.scale(v))
}

/// A compiled formula paired with its `EquationState` slot key.
#[derive(Clone, Debug)]
pub struct CompiledStageFormula {
    pub equation: TorqueEquation,
    pub state_key: i32,
}

/// Evaluate one compiled pack formula stage against an outer `EquationValues`,
/// supplying `input` as `INPUT()` and running local helpers in order.
#[allow(clippy::too_many_arguments)]
pub fn eval_pack_formula_stage<V: EquationValues + ?Sized>(
    spec: &ChainStage,
    formula: &CompiledStageFormula,
    helpers: &[(String, CompiledStageFormula)],
    input: Option<f64>,
    values: &V,
    mut state: Option<&mut EquationState>,
    now_secs: f64,
    tables: &LookupTables,
    pack: PackEvalContext,
) -> Option<f64> {
    eval_formula_stage_with(spec, formula, helpers, |item, locals| {
        let scoped = StageLocalValues::new(values, input, locals);
        let out = item.equation.value_for_pack(
            &scoped,
            state.as_deref_mut(),
            item.state_key,
            now_secs,
            tables,
            pack,
        );
        if out.is_err()
            && let Some(st) = state.as_deref_mut()
        {
            st.mark_gap(item.state_key);
        }
        out.ok()
    })
}

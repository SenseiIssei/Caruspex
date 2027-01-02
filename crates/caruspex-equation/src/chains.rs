//! Shared override chain stage types and formula-stage evaluator.
//!
//! Used by both Garage override chains (`caruspex-record` / `caruspex-app`) and
//! demo vehicle pack signal chains (`caruspex-demo`).

use std::collections::HashMap;

use crate::{
    EquationFault, EquationState, EquationValue, EquationValues, LookupTables, PackEvalContext,
    TorqueEquation,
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

/// What a chain stage gives: a number or a text, or no value.
#[derive(Clone, Debug, PartialEq)]
pub enum ChainValue {
    /// A number, or a text with or without a carried number.
    Value(EquationValue),
    /// There is no data, shown as "-".
    Missing,
    /// There is no valid result, such as arithmetic on a text, shown as "#".
    Invalid,
}

impl ChainValue {
    /// The value, if the stage gave one.
    pub fn value(&self) -> Option<&EquationValue> {
        match self {
            Self::Value(v) => Some(v),
            Self::Missing | Self::Invalid => None,
        }
    }

    /// The number a numerical consumer uses: the number, or the number a text
    /// carries. A text without a number gives none, never 0.
    pub fn number(&self) -> Option<f64> {
        self.value()
            .and_then(EquationValue::number)
            .filter(|v| v.is_finite())
    }

    /// The value as INPUT() of the next stage sees it.
    pub fn input(&self) -> Option<EquationValue> {
        self.value().cloned()
    }

    /// From a number that may be absent.
    pub fn from_number(value: Option<f64>) -> Self {
        match value.filter(|v| v.is_finite()) {
            Some(v) => Self::Value(EquationValue::Number(v)),
            None => Self::Missing,
        }
    }
}

impl From<Option<f64>> for ChainValue {
    fn from(value: Option<f64>) -> Self {
        Self::from_number(value)
    }
}

/// Whether the stage's factor and offset leave a value as it is.
pub fn stage_is_identity(spec: &ChainStage) -> bool {
    (spec.factor - 1.0).abs() <= f64::EPSILON && spec.offset == 0.0
}

/// The stage's linear conversion applied to what the stage gave.
///
/// A number is converted as before. A text passes unchanged when the factor is
/// 1 and the offset 0. Any other factor or offset is arithmetic: a text that
/// carries a number is converted with that number and gives a number, and a
/// text without one gives the invalid marker.
pub fn convert_stage_output(spec: &ChainStage, value: EquationValue) -> ChainValue {
    match value {
        EquationValue::Number(n) => ChainValue::from_number(spec.scale(n)),
        text @ EquationValue::Text { .. } => {
            if stage_is_identity(spec) {
                ChainValue::Value(text)
            } else {
                match text.number().filter(|v| v.is_finite()) {
                    Some(n) => ChainValue::from_number(spec.scale(n)),
                    None => ChainValue::Invalid,
                }
            }
        }
    }
}

/// Wraps an outer [`EquationValues`] with a stage's `INPUT()` value and its
/// stage-local helper results.
pub struct StageLocalValues<'a, V: EquationValues + ?Sized> {
    outer: &'a V,
    input: Option<EquationValue>,
    locals: &'a HashMap<String, EquationValue>,
}

impl<'a, V: EquationValues + ?Sized> StageLocalValues<'a, V> {
    pub fn new(
        outer: &'a V,
        input: Option<EquationValue>,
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
        self.input.clone()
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
/// then its stage formula, and applying the stage's conversion to the result.
/// The result keeps its text: a LABEL or quoted LOOKUP result stays a text
/// with its carried number.
pub fn eval_formula_stage_with<T>(
    spec: &ChainStage,
    formula: &T,
    helpers: &[(String, T)],
    mut eval_one: impl FnMut(
        &T,
        &HashMap<String, EquationValue>,
    ) -> Result<EquationValue, EquationFault>,
) -> ChainValue {
    let mut locals: HashMap<String, EquationValue> = HashMap::new();
    for (name, helper) in helpers {
        if let Ok(value) = eval_one(helper, &locals) {
            locals.insert(name.clone(), value);
        }
    }
    match eval_one(formula, &locals) {
        Ok(value) => convert_stage_output(spec, value),
        Err(EquationFault::Invalid(_)) => ChainValue::Invalid,
        Err(EquationFault::Missing(_) | EquationFault::Short(_)) => ChainValue::Missing,
    }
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
    input: Option<EquationValue>,
    values: &V,
    mut state: Option<&mut EquationState>,
    now_secs: f64,
    tables: &LookupTables,
    pack: PackEvalContext,
) -> ChainValue {
    eval_formula_stage_with(spec, formula, helpers, |item, locals| {
        let scoped = StageLocalValues::new(values, input.clone(), locals);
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
        out
    })
}

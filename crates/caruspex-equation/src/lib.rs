#![forbid(unsafe_code)]

//! Torque equations: the parser into a small tree and its evaluation on the
//! bytes of an answer.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Arc;
use std::time::Instant;

use caruspex_i18n::l;

/// Monotonic seconds since the program started. The app initializes this
/// shared clock at startup.
pub fn app_seconds() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

fn trim(text: &str) -> &str {
    text.trim_matches(|c: char| c.is_ascii_whitespace())
}

fn parse_number(text: &str) -> Option<f64> {
    let trimmed = trim(text);
    if trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<f64>().ok().filter(|n| n.is_finite())
}

pub mod chains;
mod kept;

pub use chains::{ChainStage, ChainValue, LocalHelper, convert_stage_output, stage_is_identity};
pub mod sampling;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Number,
    Byte,
    Negate,
    Add,
    Subtract,
    Multiply,
    Divide,
    ShiftLeft,
    ShiftRight,
    Signed8,
    Signed16,
    Signed24,
    Signed32,
    Int16,
    Int24,
    Int32,
    Min,
    Max,
    Clamp,
    Round,
    Mod,
    Time,
    Abs,
    Int,
    Exp,
    Ln,
    Sqrt,
    Sin,
    Cos,
    Tanh,
    Acos,
    Bit,
    BitAnd,
    BitOr,
    Power,
    Lookup,
    Interp,
    Baro,
    /// INPUT(): the value coming into this override chain stage.
    Input,
    /// val{Name}
    Named,
    /// spn{N}: a J1939 parameter by its SPN number.
    Spn,
    /// RAW(012F) or RAW([012F]): the vehicle's own decoded PID before overrides.
    RawPid,
    /// RAW(spn{N}): the vehicle's own decoded J1939 SPN before overrides.
    RawSpn,
    /// RAW(val{Name}): the original value before override stages.
    RawNamed,
    /// Stands where a folded pack signal was read. A stored pack signal gives
    /// its readers a finite number or nothing, so this passes a finite number
    /// through and turns a fault, a non-finite number, or text into Missing.
    StoredBoundary,
    /// car{Name}: a setting of the car in the garage, such as car{TankCapacity}.
    Car,
    /// [22C218]
    PidRef,
    Avg,
    Ravg,
    Tavg,
    Ewmaf,
    Rdly,
    Tdly,
    Tot,
    Integral,
    Rate,
    Rmin,
    Rmax,
    Slew,
    Tmed,
    /// RESET(expr:cond); `index` is the first node of `expr`.
    Reset,
    Hold,
    Latch,
    Random,
    Poisson,
    Binomial,
    Gamma,
    Keep,
    SmoothNoise,
    Feedback,
    State,
    StateTime,
    StatePrev,
    StateEntered,
    /// A text in single quotes.
    Text,
    /// if, then, else: two or three children.
    If,
    Or,
    And,
    Not,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Equal,
    NotEqual,
    Coalesce,
    Has,
    Str,
    Num,
    Label,
    Concat,
    Contains,
    Len,
    Lower,
    Upper,
}

impl Op {
    fn is_stateful(self) -> bool {
        matches!(
            self,
            Self::Avg
                | Self::Ravg
                | Self::Tavg
                | Self::Ewmaf
                | Self::Rdly
                | Self::Tdly
                | Self::Tot
                | Self::Integral
                | Self::Rate
                | Self::Rmin
                | Self::Rmax
                | Self::Slew
                | Self::Tmed
                | Self::Hold
                | Self::Latch
        )
    }

    fn has_slot_state(self) -> bool {
        self.is_stateful()
            || matches!(
                self,
                Self::Keep
                    | Self::Feedback
                    | Self::State
                    | Self::StateTime
                    | Self::StatePrev
                    | Self::StateEntered
            )
    }
}

/// What an equation gives: a number or a text.
#[derive(Clone, Debug, PartialEq)]
pub enum EquationValue {
    Number(f64),
    /// `number` is the input of a LOOKUP whose result is a quoted text. Torque
    /// shows the text and goes on calculating with the input, and so does
    /// every equation here that calculates with it.
    Text {
        text: String,
        number: Option<f64>,
        /// True when the number comes from LABEL. Only then do NUM and
        /// comparisons between a number and a text use this number.
        from_label: bool,
    },
}

impl EquationValue {
    fn text(text: String) -> Self {
        Self::Text {
            text,
            number: None,
            from_label: false,
        }
    }

    /// The number to calculate with, if there is one.
    pub fn number(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            Self::Text { number, .. } => *number,
        }
    }

    /// Whether this is a text whose carried number comes from LABEL.
    pub fn is_label(&self) -> bool {
        matches!(
            self,
            Self::Text {
                from_label: true,
                number: Some(_),
                ..
            }
        )
    }
}

/// Why an equation gave nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum EquationFault {
    /// Another value it needs is not there in this round, or the condition of
    /// an `if` without `else` is false.
    Missing(String),
    /// The car did not answer, or with fewer bytes than the equation reads.
    Short(String),
    /// There is no such result: a division by zero, a text where a number is
    /// needed, a number out of range.
    Invalid(String),
}

impl EquationFault {
    pub fn into_reason(self) -> String {
        match self {
            Self::Missing(why) | Self::Short(why) | Self::Invalid(why) => why,
        }
    }

    /// What COALESCE and HAS catch.
    pub fn is_missing(&self) -> bool {
        !matches!(self, Self::Invalid(_))
    }
}

/// Other values an equation can use besides the bytes of its own answer.
///
/// `BARO()` is the barometric pressure in psi. `val{Name}` is the current
/// value of the PID with that full or short name, and `[22C218]` the current
/// value of the PID with that ModeAndPID. `None` means the value is not
/// available in this round.
pub trait EquationValues {
    fn baro_psi(&self) -> Option<f64>;
    fn named(&self, name: &str) -> Option<EquationValue>;
    /// Previous simulation step's value for `FEEDBACK(x:start)`. Defaults to
    /// `named`.
    fn previous_named(&self, name: &str) -> Option<EquationValue> {
        self.named(name)
    }
    fn by_pid(&self, pid: &str) -> Option<EquationValue>;
    /// Whether a value of this name or ModeAndPID exists at all, for the
    /// message when it has nothing in this round.
    fn knows(&self, _reference: &str) -> bool {
        false
    }
    /// car{Name}: a setting stored for the connected car, such as its tank
    /// capacity. None when it is not set for this car.
    fn car_setting(&self, _name: &str) -> Option<f64> {
        None
    }
    /// car{Name} as a number or as a text.
    fn car_value(&self, name: &str) -> Option<EquationValue> {
        self.car_setting(name)
            .filter(|v| v.is_finite())
            .map(EquationValue::Number)
    }
    /// INPUT(): the value coming into the current override stage.
    fn input(&self) -> Option<EquationValue> {
        None
    }
    /// spn{N}: the delivered value of J1939 SPN `N`.
    fn spn(&self, _spn: u32) -> Option<EquationValue> {
        None
    }
    /// RAW(012F) / RAW([012F]): the vehicle's own decoded PID reading.
    fn raw_pid(&self, _pid: &str) -> Option<EquationValue> {
        None
    }
    /// RAW(spn{N}): the vehicle's own decoded J1939 SPN reading.
    fn raw_spn(&self, _spn: u32) -> Option<EquationValue> {
        None
    }
    /// RAW(val{Name}): the original decoded reading before override stages.
    fn raw_named(&self, _name: &str) -> Option<EquationValue> {
        None
    }
}

/// No other values: `BARO()`, `val{...}` and `[...]` cannot be evaluated.
pub struct NoValues;

impl EquationValues for NoValues {
    fn baro_psi(&self) -> Option<f64> {
        None
    }
    fn named(&self, _name: &str) -> Option<EquationValue> {
        None
    }
    fn by_pid(&self, _pid: &str) -> Option<EquationValue> {
        None
    }
}

struct FunctionSpec {
    name: &'static str,
    op: Op,
    min_args: usize,
    max_args: usize,
}

impl FunctionSpec {
    const fn fixed(name: &'static str, op: Op, arguments: usize) -> Self {
        Self {
            name,
            op,
            min_args: arguments,
            max_args: arguments,
        }
    }

    const fn range(name: &'static str, op: Op, min_args: usize, max_args: usize) -> Self {
        Self {
            name,
            op,
            min_args,
            max_args,
        }
    }
}

const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec::fixed("SIGNED", Op::Signed8, 1),
    FunctionSpec::fixed("SIGNED8", Op::Signed8, 1),
    FunctionSpec::fixed("SIGNED16", Op::Signed16, 1),
    FunctionSpec::fixed("SIGNED24", Op::Signed24, 1),
    FunctionSpec::fixed("SIGNED32", Op::Signed32, 1),
    FunctionSpec::fixed("INT16", Op::Int16, 2),
    FunctionSpec::fixed("INT24", Op::Int24, 3),
    FunctionSpec::fixed("INT32", Op::Int32, 4),
    FunctionSpec::fixed("MIN", Op::Min, 2),
    FunctionSpec::fixed("MAX", Op::Max, 2),
    FunctionSpec::fixed("CLAMP", Op::Clamp, 3),
    FunctionSpec::fixed("ABS", Op::Abs, 1),
    FunctionSpec::fixed("INT", Op::Int, 1),
    FunctionSpec::fixed("ROUND", Op::Round, 1),
    FunctionSpec::fixed("MOD", Op::Mod, 2),
    FunctionSpec::fixed("EXP", Op::Exp, 1),
    FunctionSpec::fixed("LN", Op::Ln, 1),
    FunctionSpec::fixed("SQRT", Op::Sqrt, 1),
    FunctionSpec::fixed("SIN", Op::Sin, 1),
    FunctionSpec::fixed("COS", Op::Cos, 1),
    FunctionSpec::fixed("TANH", Op::Tanh, 1),
    FunctionSpec::fixed("ACOS", Op::Acos, 1),
    FunctionSpec::fixed("BIT", Op::Bit, 2),
    FunctionSpec::fixed("AVG", Op::Avg, 2),
    FunctionSpec::fixed("RAVG", Op::Ravg, 1),
    FunctionSpec::fixed("TAVG", Op::Tavg, 2),
    FunctionSpec::fixed("EWMAF", Op::Ewmaf, 2),
    FunctionSpec::fixed("RDLY", Op::Rdly, 2),
    FunctionSpec::fixed("TDLY", Op::Tdly, 2),
    FunctionSpec::fixed("TOT", Op::Tot, 2),
    FunctionSpec::fixed("INTEGRAL", Op::Integral, 1),
    FunctionSpec::fixed("RATE", Op::Rate, 1),
    FunctionSpec::range("RMIN", Op::Rmin, 1, 2),
    FunctionSpec::range("RMAX", Op::Rmax, 1, 2),
    FunctionSpec::fixed("SLEW", Op::Slew, 2),
    FunctionSpec::fixed("TMED", Op::Tmed, 2),
    FunctionSpec::fixed("HOLD", Op::Hold, 2),
    FunctionSpec::fixed("LATCH", Op::Latch, 2),
    FunctionSpec::fixed("RESET", Op::Reset, 2),
    FunctionSpec::range("COALESCE", Op::Coalesce, 2, usize::MAX),
    FunctionSpec::fixed("HAS", Op::Has, 1),
    FunctionSpec::fixed("STR", Op::Str, 1),
    FunctionSpec::fixed("NUM", Op::Num, 1),
    FunctionSpec::fixed("LABEL", Op::Label, 2),
    FunctionSpec::range("CONCAT", Op::Concat, 2, usize::MAX),
    FunctionSpec::fixed("CONTAINS", Op::Contains, 2),
    FunctionSpec::fixed("LEN", Op::Len, 1),
    FunctionSpec::fixed("LOWER", Op::Lower, 1),
    FunctionSpec::fixed("UPPER", Op::Upper, 1),
];

/// The words between two operands that compare them.
const COMPARISONS: &[(&str, Op)] = &[
    ("LT", Op::Less),
    ("LE", Op::LessEqual),
    ("GT", Op::Greater),
    ("GE", Op::GreaterEqual),
    ("EQ", Op::Equal),
    ("NE", Op::NotEqual),
];

/// The longest text an equation may build, in bytes. Values that join each
/// other could double it with every row.
const MAX_TEXT: usize = 1024;

/// Upper bound on sample-count ring buffers (`AVG`, `RDLY`) so a bad CSV
/// cannot allocate unbounded memory.
const MAX_WINDOW_SAMPLES: usize = 1024;
/// Upper bound on the stored on-intervals of a windowed `TOT`. Intervals that
/// touch are joined, so the bound is only reached when the value switches
/// between zero and non-zero more often than this inside the window; then the
/// oldest intervals are joined into coarser ones (see `TotSegment`).
const MAX_TIME_QUEUE: usize = 1024;
/// Upper bound on the timed samples of `TDLY`, `TMED`, `RMIN` and `RMAX`. At ten
/// readings a second it holds almost two hours in one megabyte; a longer
/// window than that loses its oldest samples instead of growing without end.
const MAX_TIMED_SAMPLES: usize = 65_536;
/// One interval in which the value of `TOT` was not zero, from `start` to
/// `end`. `on` is the part of it that counts; it equals `end - start` unless
/// the interval limit joined several intervals, in which case the gaps
/// between them are not counted.
#[derive(Clone, Copy, Debug)]
struct TotSegment {
    start: f64,
    end: f64,
    on: f64,
}

impl TotSegment {
    /// Seconds of this interval inside the window that starts at `cutoff`.
    fn inside(&self, cutoff: f64) -> f64 {
        if self.end <= cutoff {
            return 0.0;
        }
        if self.start >= cutoff {
            return self.on;
        }
        let span = self.end - self.start;
        if span <= 0.0 {
            return 0.0;
        }
        if self.on >= span {
            // On for the whole interval: the part after the cutoff is exact.
            return self.end - cutoff;
        }
        // Joined intervals: assume the on-time is spread evenly.
        self.on * (self.end - cutoff) / span
    }
}

/// Drops the samples that left the window (before `cutoff`) from a
/// monotonic deque of `RMIN`/`RMAX` candidates, oldest first. The newest
/// sample stays even when the window is shorter than the time since it.
fn drop_expired(samples: &mut VecDeque<(f64, f64)>, cutoff: f64) {
    while samples.len() > 1 && samples.front().is_some_and(|&(t, _)| t < cutoff) {
        samples.pop_front();
    }
}

/// Adds a timed sample and drops the oldest one beyond [`MAX_TIMED_SAMPLES`].
fn push_sample(samples: &mut VecDeque<(f64, f64)>, now: f64, value: f64) {
    if samples.len() >= MAX_TIMED_SAMPLES {
        samples.pop_front();
    }
    samples.push_back((now, value));
}

/// The middle one of these readings, between the two middle ones when their
/// number is even.
fn median(samples: &VecDeque<(f64, f64)>) -> f64 {
    let mut values: Vec<f64> = samples.iter().map(|&(_, v)| v).collect();
    let middle = values.len() / 2;
    let even = values.len().is_multiple_of(2);
    let (below, &mut upper, _) = values.select_nth_unstable_by(middle, f64::total_cmp);
    if !even {
        return upper;
    }
    let lower = below.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    lower + (upper - lower) / 2.0
}

#[derive(Clone, Debug)]
enum SlotState {
    Avg(VecDeque<f64>),
    Ravg {
        mean: f64,
        count: u64,
    },
    Tavg {
        value: f64,
        last_time: f64,
    },
    Ewmaf {
        value: f64,
    },
    Rdly(VecDeque<f64>),
    Tdly {
        first_time: f64,
        /// Recent readings, oldest first, kept back to the delay.
        samples: VecDeque<(f64, f64)>,
    },
    Tot {
        total: f64,
        last_time: f64,
        segments: VecDeque<TotSegment>,
    },
    Integral {
        acc: f64,
        prev: f64,
        last_time: f64,
        /// False after any gap event (disconnect, pause, failed/invalid reading,
        /// no longer requested, explicit demo jump, or backwards clock).
        open: bool,
    },
    Rate {
        prev: f64,
        last_time: f64,
    },
    Rmin {
        best: f64,
        samples: VecDeque<(f64, f64)>,
    },
    Rmax {
        best: f64,
        samples: VecDeque<(f64, f64)>,
    },
    Slew {
        value: f64,
        last_time: f64,
    },
    Tmed(VecDeque<(f64, f64)>),
    /// The last output of HOLD, or what LATCH captured.
    Kept(EquationValue),
    /// Held value of pack-only KEEP(x:...).
    PackKeep {
        value: EquationValue,
        last_interval: Option<i64>,
        last_cond: bool,
    },
    /// Previous valid value of pack-only FEEDBACK(x:start).
    PackFeedback {
        last_valid: Option<EquationValue>,
    },
    /// Current state of pack-only STATE(start:cond1=next1:...).
    PackState {
        current: f64,
    },
    /// State and entry timestamp of pack-only STATETIME(x).
    PackStateTime {
        current: f64,
        entered_at: f64,
    },
    /// Current and previous state of pack-only STATEPREV(x).
    PackStatePrev {
        current: f64,
        prev: Option<f64>,
    },
    /// Last seen state of pack-only STATEENTERED(x[:target]).
    PackStateEntered {
        current: f64,
    },
}

/// Cross-round state for stateful equation functions (`AVG`, `RAVG`, `TAVG`,
/// `EWMAF`, `RDLY`, `TDLY`, `TOT`, `INTEGRAL`, `RATE`, `RMIN`, `RMAX`,
/// `SLEW`, `TMED`, `HOLD`, `LATCH`), keyed by `(pid_key, node_index)`.
#[derive(Clone, Debug)]
pub struct EquationState {
    origin: Instant,
    slots: HashMap<(i32, usize), SlotState>,
}

impl Default for EquationState {
    fn default() -> Self {
        Self::new()
    }
}

impl EquationState {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
            slots: HashMap::new(),
        }
    }

    /// Monotonic elapsed seconds since this state was created.
    pub fn elapsed_secs(&self) -> f64 {
        self.origin.elapsed().as_secs_f64()
    }

    /// Clears all history across every PID (disconnect, vehicle switch, or
    /// custom PID list reload).
    pub fn reset_all(&mut self) {
        self.slots.clear();
    }

    /// Clears all stateful slots for one PID so its next evaluation starts
    /// from scratch, ignoring older history.
    pub fn reset_pid(&mut self, pid_key: i32) {
        self.slots.retain(|&(key, _), _| key != pid_key);
    }

    /// Marks a gap event for one PID's `INTEGRAL(x)` slots: closes the open
    /// interval without changing the accumulated total, so nothing is added
    /// across the gap and the next good reading starts a new interval.
    pub fn mark_gap(&mut self, pid_key: i32) {
        self.close_integrals(Some(pid_key));
    }

    /// Closes the open `INTEGRAL(x)` intervals of one PID, or of every PID
    /// for `None`, without changing the accumulated totals.
    fn close_integrals(&mut self, pid_key: Option<i32>) {
        for (&(key, _), slot) in &mut self.slots {
            if pid_key.is_none_or(|pid| key == pid)
                && let SlotState::Integral { open, .. } = slot
            {
                *open = false;
            }
        }
    }

    /// An input that is no longer requested is not a gap: nobody asks for it
    /// any more. Its open `INTEGRAL(x)` interval is closed all the same, so
    /// the time it was not requested adds nothing, and the value that
    /// integrates it is worked out anew once it is requested again.
    pub fn mark_not_requested(&mut self, pid_key: i32) {
        self.close_integrals(Some(pid_key));
    }

    /// Marks a gap event for every `INTEGRAL(x)` slot (disconnect, pause,
    /// exclusive scan, or explicit demo-clock jump).
    pub fn mark_gap_all(&mut self) {
        self.close_integrals(None);
    }

    /// Clears the slots of these nodes, for RESET.
    fn reset_nodes(&mut self, pid_key: i32, nodes: std::ops::RangeInclusive<usize>) {
        self.slots
            .retain(|&(key, node), _| key != pid_key || !nodes.contains(&node));
    }

    /// Whether anything is stored for this PID.
    pub fn has(&self, pid_key: i32) -> bool {
        self.slots.keys().any(|&(key, _)| key == pid_key)
    }

    /// Whether no stateful slots are currently stored.
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}

/// Deeper than any sensible equation, shallow enough for the stack.
const MAX_DEPTH: i32 = 64;
/// The most levels of the parsed tree. Evaluation walks it recursively,
/// and a chain like A+A+...+A adds a level per operator without any
/// parenthesis, so `MAX_DEPTH` alone does not bound it.
const MAX_HEIGHT: usize = 128;

fn byte_name(index: usize) -> String {
    if index < 26 {
        return ((b'A' + index as u8) as char).to_string();
    }
    let index = index - 26;
    format!(
        "{}{}",
        (b'A' + (index / 26) as u8) as char,
        (b'A' + (index % 26) as u8) as char
    )
}

/// One `key=value` or `low~high=value` entry of LOOKUP.
#[derive(Clone, Copy, Debug)]
struct LookupEntry {
    low: usize,
    /// `Some(node)` for a `low~high` range, `None` for an exact `key` match.
    high: Option<usize>,
    /// The node of the result.
    value: usize,
}

/// The table of a LOOKUP call.
#[derive(Debug)]
struct LookupTable {
    /// The default after the first colon; `None` when it is empty, and then
    /// the input itself is the default, as in Torque.
    default: Option<usize>,
    entries: Vec<LookupEntry>,
}

/// How a curve maps an input between consecutive points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurveKind {
    #[default]
    Linear,
    Step,
}

/// Context for evaluating pack formulas (`RANDOM`, `POISSON`, `BINOMIAL`,
/// `GAMMA`, `SMOOTHNOISE`, `FEEDBACK`, `KEEP`).
#[derive(Clone, Copy, Debug, Default)]
pub struct PackEvalContext {
    pub stream_seed: u64,
    pub counter: u64,
}

#[derive(Clone, Copy, Debug)]
enum KeepMode {
    Interval(usize),
    Run,
    Until(usize),
}

#[derive(Debug)]
struct ParsedInlineCurve {
    kind: CurveKind,
    exprs: Vec<(usize, usize)>,
    const_points: Option<Vec<[f64; 2]>>,
}

#[derive(Debug)]
enum PackCallSpec {
    Random {
        kind: sampling::RandomKind,
        curve_name: Option<String>,
        inline_curve: Option<(Vec<[f64; 2]>, CurveKind)>,
        inline_curve_exprs: Vec<(usize, usize)>,
        inline_curve_kind: CurveKind,
        limits: Option<(usize, usize)>,
        call_index: usize,
    },
    Dist {
        limits: Option<(usize, usize)>,
        call_index: usize,
    },
    Keep(KeepMode),
}

#[derive(Debug)]
struct Node {
    op: Op,
    /// Number
    number: f64,
    /// Byte; Reset: the first node of what is wrapped.
    index: usize,
    /// Children, by position in the node list.
    args: Vec<usize>,
    /// Levels of the tree below and including this node.
    height: usize,
    /// Lookup
    lookup: Option<Box<LookupTable>>,
    /// Interp: dynamic inline points whose `x` or `y` is an expression.
    interp: Vec<(usize, usize)>,
    /// Interp: constant inline points validated and sorted once at parse time.
    interp_const: Option<Vec<[f64; 2]>>,
    curve_kind: CurveKind,
    pack_call: Option<Box<PackCallSpec>>,
    /// Named, PidRef: the name or the ModeAndPID, as written. Text: the text.
    text: String,
    /// Whether this node was explicitly wrapped in parentheses.
    parenthesized: bool,
}

impl Node {
    /// The function name and the position of its start argument, for functions
    /// that cannot produce their defined result without a start value.
    /// Future functions with the same requirement belong here.
    /// HOLD, LATCH, STATEPREV, RDLY and TDLY are not listed: they legitimately
    /// have no value until data arrives.
    fn required_start_argument(&self) -> Option<(&'static str, Option<usize>)> {
        let (name, arg) = match self.op {
            Op::Feedback => ("FEEDBACK", 1),
            Op::State => ("STATE", 0),
            _ => return None,
        };
        Some((name, self.args.get(arg).copied()))
    }

    fn new(op: Op) -> Self {
        Self {
            op,
            number: 0.0,
            index: 0,
            args: Vec::new(),
            height: 1,
            lookup: None,
            interp: Vec::new(),
            interp_const: None,
            curve_kind: CurveKind::Linear,
            pack_call: None,
            text: String::new(),
            parenthesized: false,
        }
    }
}

/// The parsed form of an equation.
#[derive(Debug)]
struct Program {
    nodes: Vec<Node>,
    root: usize,
    ambiguous_power: bool,
    has_stateful: bool,
}

/// Recursive descent over the grammar
///
/// Operator precedence as Torque reads equations. The operators themselves
/// are listed publicly: the Torque wiki page "Equations"
/// (https://wiki.torque-bhp.com/view/Equations) and the Torque forum thread
/// "Comprehensive list of PID operators and functions". The precedence is
/// the one observed by trying equations in Torque: '^' binds loosest of
/// all, so `2*3^2` is `(2*3)^2`, and a leading minus belongs to the left
/// operand, so `-2^2` is `(-2)^2`. '^' is right-associative (`2^3^2` is
/// 512), and '&' binds looser than the shifts and than '+' and '*'. The
/// public lists name no '|'; it is taken as bitwise OR, binding as tightly
/// as '&'.
///
/// The words are ours, Torque has none. They are only read as words where an
/// operator is due (or an operand, for `not` and for an `if` that is followed
/// by `then`), because LT, GT, OR and IF are byte names as well.
///
/// ```text
///   expr    := and ('or' and)*
///   and     := not ('and' not)*
///   not     := 'not' not | compare
///   compare := power (('lt'|'le'|'gt'|'ge'|'eq'|'ne') power)?
///   power   := bitwise ('^' power)?
///   bitwise := shift (('&' | '|') shift)*
///   shift   := sum (('<' | '>') sum)*
///   sum     := product (('+' | '-') product)*
///   product := unary (('*' | '/') unary)*
///   unary   := ('-' | '+') unary | primary
///   primary := number | byte | '(' expr ')' | '{' expr ':' expr '}'
///            | function '(' expr (':' expr)* ')' | lookup | quoted
///            | 'if' expr 'then' expr ('else' expr)?
///   lookup  := 'LOOKUP' '(' expr ':' default (':' entry)* ')'
///   interp  := 'INTERP' '(' expr ':' point (':' point)* ')'
///            | 'INTERP' '(' expr ':' quoted ')'
///   point   := expr '=' expr
///   default := empty | expr
///   entry   := expr '=' value | expr '~' expr '=' value
///   value   := expr
///   quoted  := "'" text "'"
/// ```
struct Parser<'a> {
    s: &'a [u8],
    nodes: Vec<Node>,
    pos: usize,
    bytes_needed: usize,
    /// The `if` at this level whose `then` is still to come.
    open_ifs: usize,
    error: String,
    pack_mode: bool,
    random_calls: usize,
    ambiguous_power: bool,
}

type Parsed = Option<usize>;

impl<'a> Parser<'a> {
    fn with_mode(text: &'a str, pack_mode: bool) -> Self {
        Self {
            s: text.as_bytes(),
            nodes: Vec::new(),
            pos: 0,
            bytes_needed: 0,
            open_ifs: 0,
            error: String::new(),
            pack_mode,
            random_calls: 0,
            ambiguous_power: false,
        }
    }

    fn parse(mut self) -> Result<(Program, usize), String> {
        let root = self.expression(0);
        if root.is_some() {
            self.skip_space();
            if self.pos < self.s.len() {
                self.fail(l("Unerwartetes Zeichen", "Unexpected character"));
            }
        }
        match root {
            Some(root) if self.error.is_empty() => Ok((
                Program {
                    has_stateful: self
                        .nodes
                        .iter()
                        .any(|n| n.op.has_slot_state() || n.op == Op::Reset),
                    nodes: self.nodes,
                    root,
                    ambiguous_power: self.ambiguous_power,
                },
                self.bytes_needed,
            )),
            _ => Err(self.error),
        }
    }

    fn skip_space(&mut self) {
        while self.pos < self.s.len() && is_space(self.s[self.pos]) {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> u8 {
        self.skip_space();
        self.s.get(self.pos).copied().unwrap_or(0)
    }

    fn fail(&mut self, what: &str) -> Parsed {
        if self.error.is_empty() {
            self.error = format!(
                "{what}{}{}",
                l(" an Stelle ", " at position "),
                self.pos + 1
            );
        }
        None
    }

    fn add(&mut self, mut node: Node) -> Parsed {
        node.height = 1 + node
            .args
            .iter()
            .map(|&a| self.nodes[a].height)
            .max()
            .unwrap_or(0);
        if node.height > MAX_HEIGHT {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        self.nodes.push(node);
        Some(self.nodes.len() - 1)
    }

    fn binary(&mut self, op: Op, a: usize, b: usize) -> Parsed {
        let mut n = Node::new(op);
        n.args = vec![a, b];
        self.add(n)
    }

    /// The word at the current place, upper case, without taking it.
    fn word(&mut self) -> String {
        self.skip_space();
        let rest = &self.s[self.pos..];
        let end = rest
            .iter()
            .position(|c| !c.is_ascii_alphanumeric())
            .unwrap_or(rest.len());
        String::from_utf8_lossy(&rest[..end]).to_ascii_uppercase()
    }

    /// Takes this word if it is the next one.
    fn take_word(&mut self, word: &str) -> bool {
        let there = self.word() == word;
        if there {
            self.pos += word.len();
        }
        there
    }

    /// An expression of its own, in parentheses or as an argument.
    fn expression(&mut self, depth: i32) -> Parsed {
        let open = std::mem::take(&mut self.open_ifs);
        let parsed = self.disjunction(depth);
        self.open_ifs = open;
        parsed
    }

    fn disjunction(&mut self, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        let mut left = self.conjunction(depth)?;
        while self.take_word("OR") {
            let right = self.conjunction(depth)?;
            left = self.binary(Op::Or, left, right)?;
        }
        Some(left)
    }

    fn conjunction(&mut self, depth: i32) -> Parsed {
        let mut left = self.negation(depth)?;
        while self.take_word("AND") {
            let right = self.negation(depth)?;
            left = self.binary(Op::And, left, right)?;
        }
        Some(left)
    }

    fn negation(&mut self, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        if !self.take_word("NOT") {
            return self.comparison(depth);
        }
        let inner = self.negation(depth + 1)?;
        let mut n = Node::new(Op::Not);
        n.args = vec![inner];
        self.add(n)
    }

    fn comparing_word(&mut self) -> Option<Op> {
        let word = self.word();
        let found = COMPARISONS.iter().find(|(name, _)| *name == word)?;
        Some(found.1)
    }

    fn comparison(&mut self, depth: i32) -> Parsed {
        let left = self.power(depth)?;
        let Some(op) = self.comparing_word() else {
            return Some(left);
        };
        self.pos += 2;
        let right = self.power(depth)?;
        if self.comparing_word().is_some() {
            return self.fail(l(
                "Zwei Vergleiche hintereinander: verbinde sie mit and",
                "Two comparisons in a row: join them with and",
            ));
        }
        self.binary(op, left, right)
    }

    /// Whether the IF just read starts a condition. IF is a byte name as well:
    /// it is one when an operator follows, or when no `then` is left for it.
    fn starts_condition(&mut self) -> bool {
        let start = self.pos;
        let next = self.peek();
        let word = self.word();
        self.pos += word.len();
        let after = self.peek();
        let second = self.word();
        self.pos = start;
        let between =
            |w: &str| matches!(w, "AND" | "OR") || COMPARISONS.iter().any(|(name, _)| *name == w);
        let operand = if second.is_empty() {
            matches!(after, b'(' | b'\'' | b'{' | b'[' | b'-' | b'.')
        } else {
            !between(&second) && second != "THEN"
        };
        let operator = b"+*/<>&|^".contains(&next)
            || matches!(word.as_str(), "THEN" | "ELSE")
            || between(&word) && operand;
        !operator && self.thens_ahead() > self.open_ifs
    }

    /// How many `then` follow at this level, so not inside parentheses and not
    /// behind the end of the argument.
    fn thens_ahead(&self) -> usize {
        let mut found = 0;
        let mut level = 0;
        let mut i = self.pos;
        while let Some(&c) = self.s.get(i) {
            let rest = &self.s[i..];
            match c {
                b'\'' => {
                    let Some(end) = rest[1..].iter().position(|&c| c == b'\'') else {
                        break;
                    };
                    i += end + 2;
                    continue;
                }
                b'(' | b'{' | b'[' => level += 1,
                b')' | b'}' | b']' if level == 0 => break,
                b')' | b'}' | b']' => level -= 1,
                b':' | b',' | b'=' | b'~' if level == 0 => break,
                _ if c.is_ascii_alphanumeric() => {
                    let len = rest
                        .iter()
                        .position(|c| !c.is_ascii_alphanumeric())
                        .unwrap_or(rest.len());
                    let word = &rest[..len];
                    if level == 0 && word.eq_ignore_ascii_case(b"then") {
                        found += 1;
                    }
                    i += len;
                    // The name in val{...} is free text.
                    if word.eq_ignore_ascii_case(b"val") && self.s.get(i) == Some(&b'{') {
                        let Some(end) = self.s[i..].iter().position(|&c| c == b'}') else {
                            break;
                        };
                        i += end + 1;
                    }
                    continue;
                }
                _ => {}
            }
            i += 1;
        }
        found
    }

    /// `if cond then a else b`, behind the `if`.
    fn condition(&mut self, depth: i32) -> Parsed {
        let mut n = Node::new(Op::If);
        self.open_ifs += 1;
        n.args.push(self.disjunction(depth + 1)?);
        self.open_ifs -= 1;
        if !self.take_word("THEN") {
            return self.fail(l("„then“ fehlt", "\"then\" is missing"));
        }
        n.args.push(self.disjunction(depth + 1)?);
        if self.take_word("ELSE") {
            n.args.push(self.disjunction(depth + 1)?);
        }
        self.add(n)
    }

    fn power(&mut self, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        let left = self.bitwise(depth)?;
        if self.peek() != b'^' {
            return Some(left);
        }
        self.pos += 1;
        let right = self.power(depth + 1)?;
        let is_ambig = |n: &Node| {
            !n.parenthesized
                && matches!(
                    n.op,
                    Op::Add | Op::Subtract | Op::Multiply | Op::Divide | Op::Negate
                )
        };
        if is_ambig(&self.nodes[left]) || is_ambig(&self.nodes[right]) {
            self.ambiguous_power = true;
        }
        self.binary(Op::Power, left, right)
    }

    fn bitwise(&mut self, depth: i32) -> Parsed {
        let mut left = self.shift(depth)?;
        loop {
            let c = self.peek();
            if c != b'&' && c != b'|' {
                return Some(left);
            }
            self.pos += 1;
            let right = self.shift(depth)?;
            left = self.binary(if c == b'&' { Op::BitAnd } else { Op::BitOr }, left, right)?;
        }
    }

    fn shift(&mut self, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        let mut left = self.sum(depth)?;
        loop {
            let c = self.peek();
            if c != b'<' && c != b'>' {
                return Some(left);
            }
            self.pos += 1;
            let right = self.sum(depth)?;
            left = self.binary(
                if c == b'<' {
                    Op::ShiftLeft
                } else {
                    Op::ShiftRight
                },
                left,
                right,
            )?;
        }
    }

    fn sum(&mut self, depth: i32) -> Parsed {
        let mut left = self.product(depth)?;
        loop {
            let c = self.peek();
            if c != b'+' && c != b'-' {
                return Some(left);
            }
            self.pos += 1;
            let right = self.product(depth)?;
            left = self.binary(if c == b'+' { Op::Add } else { Op::Subtract }, left, right)?;
        }
    }

    fn product(&mut self, depth: i32) -> Parsed {
        let mut left = self.unary(depth)?;
        loop {
            let c = self.peek();
            if c != b'*' && c != b'/' {
                return Some(left);
            }
            self.pos += 1;
            let right = self.unary(depth)?;
            left = self.binary(
                if c == b'*' { Op::Multiply } else { Op::Divide },
                left,
                right,
            )?;
        }
    }

    fn unary(&mut self, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        let c = self.peek();
        if c == b'+' {
            self.pos += 1;
            return self.unary(depth + 1);
        }
        if c == b'-' {
            self.pos += 1;
            let inner = self.unary(depth + 1)?;
            let mut n = Node::new(Op::Negate);
            n.args = vec![inner];
            return self.add(n);
        }
        self.primary(depth)
    }

    fn byte_node(&mut self, index: usize) -> Parsed {
        self.bytes_needed = self.bytes_needed.max(index + 1);
        let mut n = Node::new(Op::Byte);
        n.index = index;
        self.add(n)
    }

    /// A text in single quotes.
    fn quoted(&mut self) -> Parsed {
        self.pos += 1; // opening quote
        let start = self.pos;
        while self.pos < self.s.len() && self.s[self.pos] != b'\'' {
            self.pos += 1;
        }
        if self.pos >= self.s.len() {
            return self.fail(l(
                "Schließendes Anführungszeichen fehlt",
                "Missing closing quote",
            ));
        }
        let mut n = Node::new(Op::Text);
        n.text = String::from_utf8_lossy(&self.s[start..self.pos]).into_owned();
        self.pos += 1;
        self.add(n)
    }

    /// A LOOKUP key: an expression, or a range `low~high` of expressions.
    fn lookup_key(&mut self, depth: i32) -> Option<(usize, Option<usize>)> {
        let low = self.expression(depth + 1)?;
        if self.peek() == b'~' {
            self.pos += 1;
            let high = self.expression(depth + 1)?;
            Some((low, Some(high)))
        } else {
            Some((low, None))
        }
    }

    /// `LOOKUP(expr:default:key=value:...)`, `start` at the name.
    fn lookup(&mut self, start: usize, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        self.pos += 1; // '('
        let input = self.expression(depth + 1)?;
        if self.peek() != b':' {
            self.pos = start;
            return self.fail(l("Doppelpunkt erwartet", "Colon expected"));
        }
        self.pos += 1;
        let mut table = LookupTable {
            default: None,
            entries: Vec::new(),
        };
        // The default: empty, a quoted text or an expression.
        let c = self.peek();
        if c != b':' && c != b')' {
            table.default = Some(self.expression(depth + 1)?);
        }
        loop {
            let sep = self.peek();
            if sep == b')' {
                self.pos += 1;
                break;
            }
            if sep != b':' {
                return self.fail(l(
                    "Schliessende Klammer fehlt",
                    "Missing closing parenthesis",
                ));
            }
            self.pos += 1;
            if self.peek() == b')' {
                // A trailing colon before ')' adds no entry and is ignored.
                self.pos += 1;
                break;
            }
            let (low, high) = self.lookup_key(depth)?;
            if self.peek() != b'=' {
                return self.fail(l("Unerwartetes Zeichen", "Unexpected character"));
            }
            self.pos += 1;
            let value = self.expression(depth + 1)?;
            table.entries.push(LookupEntry { low, high, value });
        }
        let mut call = Node::new(Op::Lookup);
        call.args = vec![input];
        call.args.extend(table.default);
        for entry in &table.entries {
            call.args.push(entry.low);
            if let Some(high) = entry.high {
                call.args.push(high);
            }
            call.args.push(entry.value);
        }
        call.lookup = Some(Box::new(table));
        self.add(call)
    }

    /// `INTERP(expr:x1=y1:x2=y2:...)` or `INTERP(expr:'name')`, `start` at
    /// the name.
    fn interp(&mut self, start: usize, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        self.pos += 1; // '('
        let input = self.expression(depth + 1)?;
        if self.peek() != b':' {
            self.pos = start;
            return self.fail(l("Doppelpunkt erwartet", "Colon expected"));
        }
        self.pos += 1;
        let mut call = Node::new(Op::Interp);
        call.args = vec![input];
        let mut inline = true;
        if self.peek() == b'\'' {
            let quoted = self.quoted()?;
            let word = self.nodes[quoted].text.trim().to_string();
            if self.peek() == b':' {
                // A curve type marker before inline points, e.g. INTERP(a:'step':0=1:1=2).
                call.curve_kind = match word.to_ascii_lowercase().as_str() {
                    "linear" => CurveKind::Linear,
                    "step" => CurveKind::Step,
                    _ => {
                        self.pos = start;
                        return self.fail(l("Unbekannter Kurventyp", "Unknown curve type"));
                    }
                };
                self.pos += 1;
            } else {
                // A table stored by name, e.g. INTERP(a:'step').
                if word.is_empty() {
                    self.pos = start;
                    return self.fail(l("Unbekannter Name", "Unknown name"));
                }
                call.text = word;
                inline = false;
            }
        }
        if inline {
            loop {
                let x = self.expression(depth + 1)?;
                if self.peek() != b'=' {
                    return self.fail(l("Unerwartetes Zeichen", "Unexpected character"));
                }
                self.pos += 1;
                let y = self.expression(depth + 1)?;
                call.interp.push((x, y));
                call.args.push(x);
                call.args.push(y);
                let sep = self.peek();
                if sep == b')' {
                    break;
                }
                if sep != b':' {
                    return self.fail(l(
                        "Schliessende Klammer fehlt",
                        "Missing closing parenthesis",
                    ));
                }
                self.pos += 1;
            }
            if call.interp.len() < 2 {
                self.pos = start;
                return self.fail(l(
                    "Eine INTERP-Tabelle braucht mindestens zwei Punkte.",
                    "An INTERP table needs at least two points.",
                ));
            }
            if let Some(const_points) = call
                .interp
                .iter()
                .map(|&(px, py)| {
                    Some([
                        const_number(&self.nodes, px)?,
                        const_number(&self.nodes, py)?,
                    ])
                })
                .collect::<Option<Vec<[f64; 2]>>>()
            {
                match prepare_points(const_points) {
                    Ok(sorted) => {
                        call.interp_const = Some(sorted);
                        call.interp.clear();
                    }
                    Err((de, en)) => {
                        self.pos = start;
                        return self.fail(l(de, en));
                    }
                }
            }
        }
        if self.peek() != b')' {
            return self.fail(l(
                "Schliessende Klammer fehlt",
                "Missing closing parenthesis",
            ));
        }
        self.pos += 1;
        self.add(call)
    }

    /// Parses RAW(012F), RAW([012F]), RAW(spn{185}), or RAW(val{Name}).
    fn raw_ref(&mut self, start: usize) -> Parsed {
        self.pos += 1; // '('
        let c = self.peek();
        let node = if c == b'[' {
            self.pos += 1;
            self.skip_space();
            let hex_start = self.pos;
            while self.pos < self.s.len() && self.s[self.pos].is_ascii_hexdigit() {
                self.pos += 1;
            }
            let text = String::from_utf8_lossy(&self.s[hex_start..self.pos]).into_owned();
            self.skip_space();
            if text.is_empty() || self.s.get(self.pos) != Some(&b']') {
                self.pos = start;
                return self.fail(l("Unbekannter Name", "Unknown name"));
            }
            self.pos += 1;
            let mut n = Node::new(Op::RawPid);
            n.text = text.to_ascii_uppercase();
            n
        } else {
            let word_start = self.pos;
            while self.pos < self.s.len() && self.s[self.pos].is_ascii_alphanumeric() {
                self.pos += 1;
            }
            let word = String::from_utf8_lossy(&self.s[word_start..self.pos]).into_owned();
            let upper = word.to_ascii_uppercase();
            if self.peek() == b'{' && (upper == "VAL" || upper == "SPN") {
                self.pos += 1;
                let inner_start = self.pos;
                while self.pos < self.s.len() && self.s[self.pos] != b'}' {
                    self.pos += 1;
                }
                if self.pos >= self.s.len() {
                    return self.fail(l("Schließende Klammer fehlt", "Missing closing brace"));
                }
                let inner = String::from_utf8_lossy(&self.s[inner_start..self.pos])
                    .trim()
                    .to_string();
                self.pos += 1;
                if inner.is_empty() || (upper == "SPN" && inner.parse::<u32>().is_err()) {
                    self.pos = start;
                    return self.fail(l("Unbekannter Name", "Unknown name"));
                }
                let mut n = Node::new(if upper == "SPN" {
                    Op::RawSpn
                } else {
                    Op::RawNamed
                });
                n.text = inner;
                n
            } else if !word.is_empty() && word.bytes().all(|b| b.is_ascii_hexdigit()) {
                let mut n = Node::new(Op::RawPid);
                n.text = upper;
                n
            } else {
                self.pos = start;
                return self.fail(l("Unbekannter Name", "Unknown name"));
            }
        };
        if self.peek() != b')' {
            return self.fail(l(
                "Schließende Klammer fehlt",
                "Missing closing parenthesis",
            ));
        }
        self.pos += 1;
        self.add(node)
    }

    fn parse_limits(&mut self, depth: i32) -> Option<(usize, usize)> {
        let low = self.expression(depth + 1)?;
        if self.peek() != b'~' {
            self.fail(l("Bereich mit '~' erwartet", "Range with '~' expected"));
            return None;
        }
        self.pos += 1;
        let high = self.expression(depth + 1)?;
        if let (Some(a), Some(b)) = (
            const_number(&self.nodes, low),
            const_number(&self.nodes, high),
        ) && a > b
        {
            self.fail(l(
                "Untergrenze größer als Obergrenze",
                "Lower limit is greater than upper limit",
            ));
            return None;
        }
        Some((low, high))
    }

    fn parse_named_arg_prefix(&mut self, name: &str) -> bool {
        let saved = self.pos;
        self.skip_space();
        let id = self.identifier().to_ascii_lowercase();
        if id == name && self.peek() == b'=' {
            self.pos += 1;
            true
        } else {
            self.pos = saved;
            false
        }
    }

    fn parse_inline_curve(&mut self, start: usize, depth: i32) -> Option<ParsedInlineCurve> {
        if self.peek() != b'(' {
            self.fail(l(
                "Öffnende Klammer erwartet",
                "Opening parenthesis expected",
            ));
            return None;
        }
        self.pos += 1;
        let mut kind = CurveKind::Linear;
        if self.peek() == b'\'' {
            let quoted = self.quoted()?;
            let word = self.nodes[quoted].text.trim().to_ascii_lowercase();
            kind = match word.as_str() {
                "linear" => CurveKind::Linear,
                "step" => CurveKind::Step,
                _ => {
                    self.pos = start;
                    self.fail(l("Unbekannter Kurventyp", "Unknown curve type"));
                    return None;
                }
            };
            if self.peek() != b':' {
                self.pos = start;
                self.fail(l("Doppelpunkt erwartet", "Colon expected"));
                return None;
            }
            self.pos += 1;
        }
        let mut pairs = Vec::new();
        loop {
            let x = self.expression(depth + 1)?;
            if self.peek() != b'=' {
                self.fail(l("Unerwartetes Zeichen", "Unexpected character"));
                return None;
            }
            self.pos += 1;
            let y = self.expression(depth + 1)?;
            pairs.push((x, y));
            let sep = self.peek();
            if sep == b')' {
                self.pos += 1;
                break;
            }
            if sep != b':' {
                self.fail(l(
                    "Schliessende Klammer fehlt",
                    "Missing closing parenthesis",
                ));
                return None;
            }
            self.pos += 1;
            if self.peek() == b')' {
                self.pos += 1;
                break;
            }
        }
        let const_pts = pairs
            .iter()
            .map(|&(px, py)| {
                Some([
                    const_number(&self.nodes, px)?,
                    const_number(&self.nodes, py)?,
                ])
            })
            .collect::<Option<Vec<[f64; 2]>>>();
        let sorted = match const_pts {
            Some(pts) => match prepare_points(pts) {
                Ok(s) => {
                    pairs.clear();
                    Some(s)
                }
                Err((de, en)) => {
                    self.pos = start;
                    self.fail(l(de, en));
                    return None;
                }
            },
            None => None,
        };
        Some(ParsedInlineCurve {
            kind,
            exprs: pairs,
            const_points: sorted,
        })
    }

    fn parse_random(&mut self, start: usize, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        self.pos += 1; // '('
        let mut kind = sampling::RandomKind::Uniform;
        let mut kind_set = false;
        let mut curve_name: Option<String> = None;
        let mut inline_curve: Option<(Vec<[f64; 2]>, CurveKind)> = None;
        let mut inline_curve_exprs: Vec<(usize, usize)> = Vec::new();
        let mut inline_curve_kind = CurveKind::Linear;
        let mut has_curve = false;
        let mut limits: Option<(usize, usize)> = None;
        let mut args = Vec::new();

        if self.peek() == b')' {
            self.pos += 1;
        } else {
            let mut first = true;
            loop {
                if self.parse_named_arg_prefix("curve") {
                    if has_curve {
                        self.pos = start;
                        return self.fail(l("Doppeltes Argument", "Duplicate argument"));
                    }
                    has_curve = true;
                    if self.peek() == b'\'' {
                        let q = self.quoted()?;
                        let name = self.nodes[q].text.trim().to_string();
                        if name.is_empty() {
                            self.pos = start;
                            return self.fail(l("Unbekannter Name", "Unknown name"));
                        }
                        curve_name = Some(name);
                    } else if self.peek() == b'(' {
                        let ParsedInlineCurve {
                            kind: ck,
                            exprs,
                            const_points: const_pts,
                        } = self.parse_inline_curve(start, depth)?;
                        inline_curve_kind = ck;
                        for &(px, py) in &exprs {
                            args.push(px);
                            args.push(py);
                        }
                        inline_curve_exprs = exprs;
                        if let Some(pts) = const_pts {
                            inline_curve = Some((pts, ck));
                        }
                    } else {
                        self.pos = start;
                        return self.fail(l("Kurve erwartet", "Curve expected"));
                    }
                } else if self.parse_named_arg_prefix("limits") {
                    if limits.is_some() {
                        self.pos = start;
                        return self.fail(l("Doppeltes Argument", "Duplicate argument"));
                    }
                    let (lo, hi) = self.parse_limits(depth)?;
                    args.push(lo);
                    args.push(hi);
                    limits = Some((lo, hi));
                } else if first && !kind_set && self.peek() == b'\'' {
                    let q = self.quoted()?;
                    let word = self.nodes[q].text.trim().to_ascii_lowercase();
                    kind = match word.as_str() {
                        "uniform" => sampling::RandomKind::Uniform,
                        "normal" => sampling::RandomKind::Normal,
                        _ => {
                            self.pos = start;
                            return self.fail(l("Unbekannter Zufallstyp", "Unknown random type"));
                        }
                    };
                    kind_set = true;
                } else {
                    self.pos = start;
                    return self.fail(l("Unerwartetes Argument", "Unexpected argument"));
                }
                first = false;
                let sep = self.peek();
                if sep == b')' {
                    self.pos += 1;
                    break;
                }
                if sep == b':' || sep == b',' {
                    self.pos += 1;
                    continue;
                }
                return self.fail(l(
                    "Schließende Klammer fehlt",
                    "Missing closing parenthesis",
                ));
            }
        }
        let call_index = self.random_calls;
        self.random_calls += 1;
        let mut call = Node::new(Op::Random);
        call.args = args;
        call.pack_call = Some(Box::new(PackCallSpec::Random {
            kind,
            curve_name,
            inline_curve,
            inline_curve_exprs,
            inline_curve_kind,
            limits,
            call_index,
        }));
        self.add(call)
    }

    fn parse_dist(&mut self, start: usize, op: Op, param_count: usize, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        self.pos += 1; // '('
        let mut args = Vec::with_capacity(param_count + 2);
        for i in 0..param_count {
            let a = self.expression(depth + 1)?;
            args.push(a);
            if i + 1 < param_count {
                let sep = self.peek();
                if sep != b':' && sep != b',' {
                    self.pos = start;
                    return self.fail(l(
                        "Falsche Anzahl von Argumenten",
                        "Wrong number of arguments",
                    ));
                }
                self.pos += 1;
            }
        }
        // Validate constant parameters at parse time per design Validation section.
        match op {
            Op::Poisson => {
                if let Some(m) = const_number(&self.nodes, args[0])
                    && !(0.0..=1_000_000.0).contains(&m)
                {
                    self.pos = start;
                    return self.fail(l(
                        "Parameter außerhalb des Bereichs",
                        "Parameter out of range",
                    ));
                }
            }
            Op::Binomial => {
                if let Some(n) = const_number(&self.nodes, args[0])
                    && (!(0.0..=1_000_000.0).contains(&n) || n.fract() != 0.0)
                {
                    self.pos = start;
                    return self.fail(l(
                        "Parameter außerhalb des Bereichs",
                        "Parameter out of range",
                    ));
                }
                if let Some(p) = const_number(&self.nodes, args[1])
                    && !(0.0..=1.0).contains(&p)
                {
                    self.pos = start;
                    return self.fail(l(
                        "Parameter außerhalb des Bereichs",
                        "Parameter out of range",
                    ));
                }
            }
            Op::Gamma => {
                if let Some(sh) = const_number(&self.nodes, args[0])
                    && sh <= 0.0
                {
                    self.pos = start;
                    return self.fail(l(
                        "Parameter außerhalb des Bereichs",
                        "Parameter out of range",
                    ));
                }
                if let Some(sc) = const_number(&self.nodes, args[1])
                    && sc <= 0.0
                {
                    self.pos = start;
                    return self.fail(l(
                        "Parameter außerhalb des Bereichs",
                        "Parameter out of range",
                    ));
                }
            }
            _ => {}
        }
        let mut limits = None;
        let sep = self.peek();
        if sep == b':' || sep == b',' {
            self.pos += 1;
            if !self.parse_named_arg_prefix("limits") {
                self.pos = start;
                return self.fail(l("Unerwartetes Argument", "Unexpected argument"));
            }
            let (lo, hi) = self.parse_limits(depth)?;
            args.push(lo);
            args.push(hi);
            limits = Some((lo, hi));
        }
        if self.peek() != b')' {
            return self.fail(l(
                "Schließende Klammer fehlt",
                "Missing closing parenthesis",
            ));
        }
        self.pos += 1;
        let call_index = self.random_calls;
        self.random_calls += 1;
        let mut call = Node::new(op);
        call.args = args;
        call.pack_call = Some(Box::new(PackCallSpec::Dist { limits, call_index }));
        self.add(call)
    }

    fn parse_keep(&mut self, start: usize, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        self.pos += 1; // '('
        let x = self.expression(depth + 1)?;
        let sep = self.peek();
        if sep != b':' && sep != b',' {
            self.pos = start;
            return self.fail(l(
                "Falsche Anzahl von Argumenten",
                "Wrong number of arguments",
            ));
        }
        self.pos += 1;
        let mut args = vec![x];
        let mode = if self.parse_named_arg_prefix("until") {
            let cond = self.expression(depth + 1)?;
            args.push(cond);
            KeepMode::Until(cond)
        } else if self.peek() == b'\'' {
            let q = self.quoted()?;
            if self.nodes[q].text.trim().eq_ignore_ascii_case("run") {
                KeepMode::Run
            } else {
                self.pos = start;
                return self.fail(l("Unbekannter KEEP-Modus", "Unknown KEEP mode"));
            }
        } else {
            let period = self.expression(depth + 1)?;
            if let Some(v) = const_number(&self.nodes, period)
                && v <= 0.0
            {
                self.pos = start;
                return self.fail(l(
                    "Zeitraum muss größer als 0 sein",
                    "Period must be greater than 0",
                ));
            }
            args.push(period);
            KeepMode::Interval(period)
        };
        if self.peek() != b')' {
            return self.fail(l(
                "Schließende Klammer fehlt",
                "Missing closing parenthesis",
            ));
        }
        self.pos += 1;
        let mut call = Node::new(Op::Keep);
        call.args = args;
        call.pack_call = Some(Box::new(PackCallSpec::Keep(mode)));
        self.add(call)
    }

    fn parse_smoothnoise(&mut self, start: usize, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        self.pos += 1; // '('
        let expr_start = self.nodes.len();
        let x = self.expression(depth + 1)?;
        let expr_end = self.nodes.len();
        let sep = self.peek();
        if sep != b':' && sep != b',' {
            self.pos = start;
            return self.fail(l(
                "Falsche Anzahl von Argumenten",
                "Wrong number of arguments",
            ));
        }
        self.pos += 1;
        let period = self.expression(depth + 1)?;
        if let Some(v) = const_number(&self.nodes, period)
            && v <= 0.0
        {
            self.pos = start;
            return self.fail(l(
                "Zeitraum muss größer als 0 sein",
                "Period must be greater than 0",
            ));
        }
        if self.peek() != b')' {
            return self.fail(l(
                "Schließende Klammer fehlt",
                "Missing closing parenthesis",
            ));
        }
        self.pos += 1;
        // Validate that x only uses random draws, constants, math, and constant/named curves.
        for n in &self.nodes[expr_start..expr_end] {
            let allowed = match n.op {
                Op::Number
                | Op::Text
                | Op::Negate
                | Op::Add
                | Op::Subtract
                | Op::Multiply
                | Op::Divide
                | Op::Power
                | Op::Abs
                | Op::Int
                | Op::Round
                | Op::Mod
                | Op::Exp
                | Op::Ln
                | Op::Sqrt
                | Op::Sin
                | Op::Cos
                | Op::Tanh
                | Op::Acos
                | Op::Min
                | Op::Max
                | Op::Clamp
                | Op::Random
                | Op::Poisson
                | Op::Binomial
                | Op::Gamma
                | Op::If
                | Op::Equal
                | Op::NotEqual
                | Op::Less
                | Op::LessEqual
                | Op::Greater
                | Op::GreaterEqual
                | Op::And
                | Op::Or
                | Op::Not => true,
                Op::Interp => n.interp.is_empty(),
                _ => false,
            };
            if !allowed {
                self.pos = start;
                return self.fail(l(
                    "SMOOTHNOISE erlaubt nur Zufallszahlen, Konstanten, Mathematik und feste Kurven",
                    "SMOOTHNOISE allows only random draws, constants, math, and constant curves",
                ));
            }
        }
        let mut call = Node::new(Op::SmoothNoise);
        call.args = vec![x, period];
        self.add(call)
    }

    fn parse_feedback(&mut self, start: usize, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        self.pos += 1; // '('
        let x = self.expression(depth + 1)?;
        let sep = self.peek();
        if sep != b':' && sep != b',' {
            self.pos = start;
            return self.fail(l(
                "Falsche Anzahl von Argumenten",
                "Wrong number of arguments",
            ));
        }
        self.pos += 1;
        let initial = self.expression(depth + 1)?;
        if self.peek() != b')' {
            return self.fail(l(
                "Schließende Klammer fehlt",
                "Missing closing parenthesis",
            ));
        }
        self.pos += 1;
        let mut call = Node::new(Op::Feedback);
        call.args = vec![x, initial];
        self.add(call)
    }

    fn parse_state(&mut self, start: usize, depth: i32) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        self.pos += 1; // '('
        let initial = self.expression(depth + 1)?;
        if self.peek() != b':' {
            self.pos = start;
            return self.fail(l("Doppelpunkt erwartet", "Colon expected"));
        }
        let mut args = vec![initial];
        loop {
            self.pos += 1; // ':'
            let cond = self.expression(depth + 1)?;
            if self.peek() != b'=' {
                return self.fail(l("Unerwartetes Zeichen", "Unexpected character"));
            }
            self.pos += 1; // '='
            let next = self.expression(depth + 1)?;
            args.push(cond);
            args.push(next);
            let sep = self.peek();
            if sep == b')' {
                self.pos += 1;
                break;
            }
            if sep != b':' {
                return self.fail(l(
                    "Schließende Klammer fehlt",
                    "Missing closing parenthesis",
                ));
            }
        }
        let mut call = Node::new(Op::State);
        call.args = args;
        self.add(call)
    }

    fn parse_state_query(
        &mut self,
        start: usize,
        op: Op,
        min_args: usize,
        max_args: usize,
        depth: i32,
    ) -> Parsed {
        if depth > MAX_DEPTH {
            return self.fail(l(
                "Gleichung zu tief verschachtelt",
                "Equation nested too deeply",
            ));
        }
        self.pos += 1; // '('
        let mut args = Vec::new();
        loop {
            args.push(self.expression(depth + 1)?);
            let sep = self.peek();
            if sep == b':' || sep == b',' {
                self.pos += 1;
                continue;
            }
            if sep == b')' {
                self.pos += 1;
                break;
            }
            return self.fail(l(
                "Schließende Klammer fehlt",
                "Missing closing parenthesis",
            ));
        }
        if args.len() < min_args || args.len() > max_args {
            self.pos = start;
            return self.fail(l("Falsche Anzahl Parameter", "Wrong number of arguments"));
        }
        let mut call = Node::new(op);
        call.args = args;
        self.add(call)
    }

    fn identifier(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.s.len() && self.s[self.pos].is_ascii_alphanumeric() {
            self.pos += 1;
        }
        String::from_utf8_lossy(&self.s[start..self.pos]).into_owned()
    }

    fn primary(&mut self, depth: i32) -> Parsed {
        let c = self.peek();
        if c == 0 {
            return self.fail(l("Gleichung endet zu früh", "Equation ends too early"));
        }
        if c == b'[' {
            // [22C218]: the value of the PID with this ModeAndPID.
            self.pos += 1;
            self.skip_space();
            let start = self.pos;
            while self.pos < self.s.len() && self.s[self.pos].is_ascii_hexdigit() {
                self.pos += 1;
            }
            let text = String::from_utf8_lossy(&self.s[start..self.pos]).into_owned();
            self.skip_space();
            if text.is_empty() || self.s.get(self.pos) != Some(&b']') {
                return self.fail(l("Unbekannter Name", "Unknown name"));
            }
            self.pos += 1;
            let mut n = Node::new(Op::PidRef);
            n.text = text.to_ascii_uppercase();
            return self.add(n);
        }
        if c == b'\'' {
            return self.quoted();
        }
        if c == b'(' {
            self.pos += 1;
            let inner = self.expression(depth + 1)?;
            if self.peek() != b')' {
                return self.fail(l(
                    "Schließende Klammer fehlt",
                    "Missing closing parenthesis",
                ));
            }
            self.pos += 1;
            self.nodes[inner].parenthesized = true;
            return Some(inner);
        }
        if c.is_ascii_digit() || c == b'.' {
            let start = self.pos;
            while self.pos < self.s.len()
                && (self.s[self.pos].is_ascii_digit() || self.s[self.pos] == b'.')
            {
                self.pos += 1;
            }
            let text = String::from_utf8_lossy(&self.s[start..self.pos]).into_owned();
            let Some(value) = parse_number(&text) else {
                self.pos = start;
                return self.fail(l("Ungültige Zahl", "Invalid number"));
            };
            let mut n = Node::new(Op::Number);
            n.number = value;
            return self.add(n);
        }
        if c == b'{' {
            // {expr:bit}: bit `bit` of `expr`, equivalent to BIT(expr:bit).
            self.pos += 1;
            let value = self.expression(depth + 1)?;
            if self.peek() != b':' {
                return self.fail(l("Doppelpunkt erwartet", "Colon expected"));
            }
            self.pos += 1;
            let bit = self.expression(depth + 1)?;
            if self.peek() != b'}' {
                return self.fail(l("Schließende Klammer fehlt", "Missing closing brace"));
            }
            self.pos += 1;
            return self.binary(Op::Bit, value, bit);
        }
        if c.is_ascii_alphabetic() {
            let start = self.pos;
            let name = self.identifier().to_ascii_uppercase();
            if name == "IF" && self.starts_condition() {
                return self.condition(depth);
            }
            let next = self.peek();
            if name == "IF" && (next == b'(' || next == b'\'') {
                return self.fail(l("„then“ fehlt", "\"then\" is missing"));
            }
            if next == b'{' && name == "CAR" {
                // car{Name}: a setting of the connected car in the garage.
                self.pos += 1;
                let name_start = self.pos;
                while self.pos < self.s.len() && self.s[self.pos] != b'}' {
                    self.pos += 1;
                }
                if self.pos >= self.s.len() {
                    return self.fail(l("Schließende Klammer fehlt", "Missing closing brace"));
                }
                let text = String::from_utf8_lossy(&self.s[name_start..self.pos])
                    .trim()
                    .to_string();
                self.pos += 1;
                if !CarSetting::known(&text) {
                    self.pos = start;
                    return self.fail(l("Unbekannter Name", "Unknown name"));
                }
                let mut n = Node::new(Op::Car);
                n.text = text;
                return self.add(n);
            }
            if next == b'{' && name == "SPN" {
                // spn{185}: a J1939 parameter by its SPN number.
                self.pos += 1;
                let name_start = self.pos;
                while self.pos < self.s.len() && self.s[self.pos] != b'}' {
                    self.pos += 1;
                }
                if self.pos >= self.s.len() {
                    return self.fail(l("Schließende Klammer fehlt", "Missing closing brace"));
                }
                let text = String::from_utf8_lossy(&self.s[name_start..self.pos])
                    .trim()
                    .to_string();
                self.pos += 1;
                if text.is_empty() || text.parse::<u32>().is_err() {
                    self.pos = start;
                    return self.fail(l("Unbekannter Name", "Unknown name"));
                }
                let mut n = Node::new(Op::Spn);
                n.text = text;
                return self.add(n);
            }
            if next == b'{' {
                if name != "VAL" {
                    self.pos = start;
                    return self.fail(l("Unbekannter Name", "Unknown name"));
                }
                // val{Name}: the value of the PID with this full or short name.
                self.pos += 1;
                let name_start = self.pos;
                while self.pos < self.s.len() && self.s[self.pos] != b'}' {
                    self.pos += 1;
                }
                if self.pos >= self.s.len() {
                    return self.fail(l("Schließende Klammer fehlt", "Missing closing brace"));
                }
                let text = String::from_utf8_lossy(&self.s[name_start..self.pos])
                    .trim()
                    .to_string();
                self.pos += 1;
                if text.is_empty() {
                    self.pos = start;
                    return self.fail(l("Unbekannter Name", "Unknown name"));
                }
                let mut n = Node::new(Op::Named);
                n.text = text;
                return self.add(n);
            }
            if next != b'(' {
                let Some(index) = TorqueEquation::byte_index(&name) else {
                    self.pos = start;
                    return self.fail(l("Unbekannter Name", "Unknown name"));
                };
                return self.byte_node(index);
            }
            if name == "LOOKUP" {
                return self.lookup(start, depth);
            }
            if name == "INTERP" {
                return self.interp(start, depth);
            }
            if matches!(
                name.as_str(),
                "RANDOM"
                    | "POISSON"
                    | "BINOMIAL"
                    | "GAMMA"
                    | "KEEP"
                    | "SMOOTHNOISE"
                    | "FEEDBACK"
                    | "STATE"
                    | "STATETIME"
                    | "STATEPREV"
                    | "STATEENTERED"
            ) {
                if !self.pack_mode {
                    self.pos = start;
                    return self.fail(l(
                        "Funktion nur in Fahrzeugpaketen verfügbar",
                        "Function is only available in vehicle packs",
                    ));
                }
                return match name.as_str() {
                    "RANDOM" => self.parse_random(start, depth),
                    "POISSON" => self.parse_dist(start, Op::Poisson, 1, depth),
                    "BINOMIAL" => self.parse_dist(start, Op::Binomial, 2, depth),
                    "GAMMA" => self.parse_dist(start, Op::Gamma, 2, depth),
                    "KEEP" => self.parse_keep(start, depth),
                    "SMOOTHNOISE" => self.parse_smoothnoise(start, depth),
                    "FEEDBACK" => self.parse_feedback(start, depth),
                    "STATE" => self.parse_state(start, depth),
                    "STATETIME" => self.parse_state_query(start, Op::StateTime, 1, 1, depth),
                    "STATEPREV" => self.parse_state_query(start, Op::StatePrev, 1, 1, depth),
                    "STATEENTERED" => self.parse_state_query(start, Op::StateEntered, 1, 2, depth),
                    _ => unreachable!(),
                };
            }
            if name == "BARO" || name == "INPUT" || name == "TIME" {
                self.pos += 1; // '('
                if self.peek() != b')' {
                    self.pos = start;
                    return self.fail(l(
                        "Falsche Anzahl von Argumenten",
                        "Wrong number of arguments",
                    ));
                }
                self.pos += 1;
                let op = match name.as_str() {
                    "BARO" => Op::Baro,
                    "INPUT" => Op::Input,
                    _ => Op::Time,
                };
                return self.add(Node::new(op));
            }
            if name == "RAW" {
                return self.raw_ref(start);
            }
            let Some(spec) = FUNCTIONS.iter().rev().find(|f| f.name == name) else {
                self.pos = start;
                return self.fail(l("Unbekannte Funktion", "Unknown function"));
            };
            self.pos += 1; // '('
            let mut call = Node::new(spec.op);
            // The nodes of the first argument lie between here and itself.
            call.index = self.nodes.len();
            loop {
                let arg = self.expression(depth + 1)?;
                call.args.push(arg);
                let sep = self.peek();
                // Torque separates arguments with ':'; a comma is taken too.
                if sep == b':' || sep == b',' {
                    self.pos += 1;
                    continue;
                }
                if sep == b')' {
                    self.pos += 1;
                    break;
                }
                return self.fail(l(
                    "Schließende Klammer fehlt",
                    "Missing closing parenthesis",
                ));
            }
            if call.args.len() < spec.min_args || call.args.len() > spec.max_args {
                self.pos = start;
                return self.fail(l(
                    "Falsche Anzahl von Argumenten",
                    "Wrong number of arguments",
                ));
            }
            return self.add(call);
        }
        self.fail(l("Unerwartetes Zeichen", "Unexpected character"))
    }
}

/// Whole number part as a 64-bit integer, if it fits comfortably.
fn to_integer(v: f64) -> Option<i64> {
    if !v.is_finite() || v.abs() >= 9.0e18 {
        return None;
    }
    Some(v.trunc() as i64)
}

/// One evaluation of a curve (named `INTERP(expr:'name')` or inline `INTERP`):
/// the curve name (empty for an inline curve), the input `x` of the call,
/// the key of the value or stage formula that holds the call, and the owning
/// standard PID when evaluated inside a chain stage.
#[derive(Clone, Debug, PartialEq)]
pub struct CurveSample {
    /// Table name for a named curve; empty for an inline curve.
    pub name: String,
    /// Input x passed to `INTERP`.
    pub x: f64,
    /// Key of the custom PID or stage formula that evaluated `INTERP`.
    pub pid_key: i32,
    /// Owning standard PID when evaluated inside a chain stage (e.g. `0x2F`),
    /// otherwise `pid_key`.
    pub owner: i32,
}

thread_local! {
    static CURVE_SAMPLES: RefCell<Option<Vec<CurveSample>>> = const { RefCell::new(None) };
    static CURVE_OWNER: Cell<Option<i32>> = const { Cell::new(None) };
}

/// While the returned guard lives, noted curves belong to the standard PID
/// `owner` (the target of the chain whose stage is evaluated).
pub fn curve_owner(owner: i32) -> CurveOwner {
    let was = CURVE_OWNER.with(|o| o.replace(Some(owner)));
    CurveOwner { was }
}

pub struct CurveOwner {
    was: Option<i32>,
}

impl Drop for CurveOwner {
    fn drop(&mut self) {
        let was = self.was;
        CURVE_OWNER.with(|o| o.set(was));
    }
}

/// Starts noting the curves this thread evaluates. Samples noted before and
/// not taken are dropped.
pub fn start_curve_samples() {
    CURVE_SAMPLES.with(|s| *s.borrow_mut() = Some(Vec::new()));
}

/// Stops noting and returns the curve inputs noted since [`start_curve_samples`].
pub fn take_curve_samples() -> Vec<CurveSample> {
    CURVE_SAMPLES
        .with(|s| s.borrow_mut().take())
        .unwrap_or_default()
}

fn note_curve_sample(name: &str, x: f64, pid_key: i32) {
    if !x.is_finite() {
        return;
    }
    CURVE_SAMPLES.with(|s| {
        if let Some(list) = s.borrow_mut().as_mut() {
            let owner = CURVE_OWNER.with(|o| o.get()).unwrap_or(pid_key);
            list.push(CurveSample {
                name: name.to_string(),
                x,
                pid_key,
                owner,
            });
        }
    });
}

struct Evaluator<'a> {
    program: &'a Program,
    data: &'a [u8],
    values: &'a dyn EquationValues,
    state: Option<&'a mut EquationState>,
    pid_key: i32,
    now_secs: f64,
    simulation_time: bool,
    /// The named tables of the car, for `INTERP(expr:'name')`.
    tables: &'a BTreeMap<String, PreparedTable>,
    pack: PackEvalContext,
    in_feedback: bool,
    memo: Vec<Option<Evaluated>>,
}

/// A named table checked and sorted once when stored.
#[derive(Clone, Debug, PartialEq)]
enum PreparedTable {
    Sorted {
        points: Vec<[f64; 2]>,
        kind: CurveKind,
    },
    Invalid(&'static str, &'static str),
}

/// No named tables.
static NO_TABLES: BTreeMap<String, PreparedTable> = BTreeMap::new();

/// The named tables of a car: each table is checked and sorted once when
/// stored so every reading only searches a sorted list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LookupTables {
    tables: Arc<BTreeMap<String, PreparedTable>>,
}

impl LookupTables {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_raw(raw: BTreeMap<String, Vec<[f64; 2]>>) -> Self {
        let tables = raw
            .into_iter()
            .map(|(name, points)| (name, prepare_table(points)))
            .collect();
        Self {
            tables: Arc::new(tables),
        }
    }

    pub fn insert(&mut self, name: String, points: Vec<[f64; 2]>) {
        self.insert_with_kind(name, points, CurveKind::Linear);
    }

    pub fn insert_with_kind(&mut self, name: String, points: Vec<[f64; 2]>, kind: CurveKind) {
        Arc::make_mut(&mut self.tables).insert(name, prepare_table_with_kind(points, kind));
    }

    pub fn is_empty(&self) -> bool {
        self.tables.is_empty()
    }

    /// The validated, x-sorted points of a named table, or `None` when
    /// absent or invalid.
    pub fn points(&self, name: &str) -> Option<&[[f64; 2]]> {
        self.curve(name).map(|(points, _)| points)
    }

    /// The validated, x-sorted points and curve kind of a named table, or
    /// None when absent or invalid.
    pub fn curve(&self, name: &str) -> Option<(&[[f64; 2]], CurveKind)> {
        match self.tables.get(name) {
            Some(PreparedTable::Sorted { points, kind }) => Some((points, *kind)),
            _ => None,
        }
    }
}

impl From<BTreeMap<String, Vec<[f64; 2]>>> for LookupTables {
    fn from(raw: BTreeMap<String, Vec<[f64; 2]>>) -> Self {
        Self::from_raw(raw)
    }
}

impl<const N: usize> From<[(String, Vec<[f64; 2]>); N]> for LookupTables {
    fn from(items: [(String, Vec<[f64; 2]>); N]) -> Self {
        let tables = items
            .into_iter()
            .map(|(name, points)| (name, prepare_table(points)))
            .collect();
        Self {
            tables: Arc::new(tables),
        }
    }
}

type Evaluated = Result<EquationValue, EquationFault>;
type Calculated = Result<f64, EquationFault>;

fn fail(de: &'static str, en: &'static str) -> EquationFault {
    EquationFault::Invalid(l(de, en).to_string())
}

fn not_finite() -> EquationFault {
    fail(
        "Ergebnis ist keine endliche Zahl.",
        "Result is not a finite number.",
    )
}

/// The number to calculate with.
fn as_number(v: &EquationValue) -> Calculated {
    v.number().ok_or_else(|| {
        fail(
            "Text, wo eine Zahl gebraucht wird.",
            "A text where a number is needed.",
        )
    })
}

fn as_text(v: EquationValue) -> Result<String, EquationFault> {
    match v {
        EquationValue::Text { text, .. } => Ok(text),
        EquationValue::Number(_) => Err(fail(
            "Zahl, wo ein Text gebraucht wird. STR macht einen daraus.",
            "A number where a text is needed. STR turns it into one.",
        )),
    }
}

/// A value as text: the shortest form that reads back as the same number.
fn written(v: EquationValue) -> String {
    match v {
        EquationValue::Text { text, .. } => text,
        EquationValue::Number(n) => n.to_string(),
    }
}

fn bounded(text: String) -> Evaluated {
    if text.len() > MAX_TEXT {
        return Err(fail("Text zu lang.", "Text too long."));
    }
    Ok(EquationValue::text(text))
}

/// Numbers with numbers, texts with texts in the order of their characters.
fn compare(
    a: &EquationValue,
    b: &EquationValue,
) -> Result<Option<std::cmp::Ordering>, EquationFault> {
    use EquationValue::{Number, Text};
    match (a, b) {
        (Number(a), Number(b)) => Ok(a.partial_cmp(b)),
        (
            Number(a),
            Text {
                number: Some(b),
                from_label: true,
                ..
            },
        ) => Ok(a.partial_cmp(b)),
        (
            Text {
                number: Some(a),
                from_label: true,
                ..
            },
            Number(b),
        ) => Ok(a.partial_cmp(b)),
        (Text { text: a, .. }, Text { text: b, .. }) => Ok(Some(a.cmp(b))),
        _ => Err(fail(
            "Zahl und Text lassen sich nicht vergleichen. STR oder NUM wandelt um.",
            "A number and a text cannot be compared. STR or NUM converts one.",
        )),
    }
}

fn integer(v: f64) -> Result<i64, EquationFault> {
    to_integer(v).ok_or_else(|| {
        fail(
            "Zahl zu groß für eine Bitoperation.",
            "Number too large for a bit operation.",
        )
    })
}

fn signed_bits(v: f64, bits: u32) -> Calculated {
    let n = integer(v)?;
    let mask = (1u64 << bits) - 1;
    let raw = (n as u64) & mask;
    let sign = 1u64 << (bits - 1);
    Ok(if raw >= sign {
        raw as f64 - 2.0_f64.powi(bits as i32)
    } else {
        raw as f64
    })
}

fn shift_count(v: f64) -> Result<i32, EquationFault> {
    let n = integer(v)?;
    if !(0..=62).contains(&n) {
        return Err(fail(
            "Verschiebung außerhalb von 0 bis 62 Bit.",
            "Shift outside 0 to 62 bits.",
        ));
    }
    Ok(n as i32)
}

impl Evaluator<'_> {
    fn join_bytes(&mut self, node: &Node) -> Calculated {
        let mut total = 0.0;
        for &arg in &node.args {
            let n = integer(self.number(arg)?)?;
            total = total * 256.0 + ((n as u64) & 0xFF) as f64;
        }
        Ok(total)
    }

    /// The number this node gives.
    fn number(&mut self, index: usize) -> Calculated {
        as_number(&self.eval(index)?)
    }

    fn is_true(&mut self, index: usize) -> Result<bool, EquationFault> {
        Ok(self.number(index)? != 0.0)
    }

    /// A condition without a value counts as not met. One reading that is
    /// missing must not wipe or stop what was gathered over weeks.
    fn is_known_true(&mut self, index: usize) -> Result<bool, EquationFault> {
        match self.is_true(index) {
            Err(e) if e.is_missing() => Ok(false),
            other => other,
        }
    }

    fn advance_lookup(&mut self, index: usize) {
        let node = &self.program.nodes[index];
        let Some(table) = node.lookup.as_deref() else {
            return;
        };
        let entries: Vec<(usize, Option<usize>, usize)> = table
            .entries
            .iter()
            .map(|entry| (entry.low, entry.high, entry.value))
            .collect();
        let default = table.default;
        let Some(&input_idx) = node.args.first() else {
            return;
        };
        self.advance_stateful(input_idx);
        let Ok(input) = self.eval(input_idx) else {
            return;
        };
        for &(low, high, _value) in &entries {
            self.advance_stateful(low);
            if let Some(high) = high {
                self.advance_stateful(high);
            }
        }
        for &(low, high, value) in &entries {
            if high.is_none() {
                let hit = match self.eval(low) {
                    Ok(EquationValue::Number(key)) => input.number() == Some(key),
                    Ok(key) => compare(&key, &input).is_ok_and(|o| o.is_some_and(|o| o.is_eq())),
                    Err(_) => false,
                };
                if hit {
                    self.advance_stateful(value);
                    return;
                }
            }
        }
        if let Some(number) = input.number() {
            for &(low, high, value) in &entries {
                if let Some(high_node) = high {
                    let (Ok(a), Ok(b)) = (self.number(low), self.number(high_node)) else {
                        continue;
                    };
                    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                    if number >= lo && number <= hi {
                        self.advance_stateful(value);
                        return;
                    }
                }
            }
        }
        if let Some(default) = default {
            self.advance_stateful(default);
        }
    }

    fn advance_stateful(&mut self, index: usize) {
        if self.memo[index].is_some() {
            return;
        }
        let op = self.program.nodes[index].op;
        match op {
            Op::Reset => {
                let cond = self.program.nodes[index].args[1];
                let expr = self.program.nodes[index].args[0];
                let range_start = self.program.nodes[index].index;
                self.advance_stateful(cond);
                match self.is_known_true(cond) {
                    Ok(again) => {
                        if again && let Some(state) = self.state.as_deref_mut() {
                            state.reset_nodes(self.pid_key, range_start..=expr);
                        }
                        self.advance_stateful(expr);
                        let res = self.eval(expr);
                        self.memo[index] = Some(res);
                    }
                    Err(e) => {
                        self.advance_stateful(expr);
                        self.memo[index] = Some(Err(e));
                    }
                }
            }
            Op::Feedback => {
                let start_arg = self.program.nodes[index].args[1];
                self.advance_stateful(start_arg);
                let res = self.eval_node(index);
                self.memo[index] = Some(res);
            }
            Op::Keep => {
                let n_args = self.program.nodes[index].args.len();
                for i in 0..n_args {
                    let child = self.program.nodes[index].args[i];
                    self.advance_stateful(child);
                }
                if let Some(PackCallSpec::Keep(mode)) =
                    self.program.nodes[index].pack_call.as_deref()
                {
                    match *mode {
                        KeepMode::Interval(p) => self.advance_stateful(p),
                        KeepMode::Until(c) => self.advance_stateful(c),
                        KeepMode::Run => {}
                    }
                }
                let res = self.eval_node(index);
                self.memo[index] = Some(res);
            }
            _ if op.has_slot_state() => {
                let n_args = self.program.nodes[index].args.len();
                for i in 0..n_args {
                    let child = self.program.nodes[index].args[i];
                    self.advance_stateful(child);
                }
                let res = self.eval_node(index);
                self.memo[index] = Some(res);
            }
            Op::If => {
                let cond = self.program.nodes[index].args[0];
                self.advance_stateful(cond);
                match self.is_true(cond) {
                    Ok(true) => {
                        if let Some(&then) = self.program.nodes[index].args.get(1) {
                            self.advance_stateful(then);
                        }
                    }
                    Ok(false) => {
                        if let Some(&otherwise) = self.program.nodes[index].args.get(2) {
                            self.advance_stateful(otherwise);
                        }
                    }
                    Err(_) => {}
                }
            }
            Op::Coalesce => {
                let args = self.program.nodes[index].args.clone();
                for arg in args {
                    self.advance_stateful(arg);
                    if !matches!(self.eval(arg), Err(e) if e.is_missing()) {
                        break;
                    }
                }
            }
            Op::Lookup => {
                self.advance_lookup(index);
            }
            _ => {
                let n_args = self.program.nodes[index].args.len();
                for i in 0..n_args {
                    let child = self.program.nodes[index].args[i];
                    self.advance_stateful(child);
                }
                let n_interp = self.program.nodes[index].interp.len();
                for i in 0..n_interp {
                    let (x, y) = self.program.nodes[index].interp[i];
                    self.advance_stateful(x);
                    self.advance_stateful(y);
                }
            }
        }
    }

    fn eval(&mut self, index: usize) -> Evaluated {
        if let Some(cached) = self.memo.get(index).and_then(|m| m.as_ref()) {
            return cached.clone();
        }
        self.eval_node(index)
    }

    fn eval_node(&mut self, index: usize) -> Evaluated {
        let node = &self.program.nodes[index];
        let truth = |yes: bool| Ok(EquationValue::Number(f64::from(u8::from(yes))));
        match node.op {
            Op::Car => self.values.car_value(&node.text).ok_or_else(|| {
                EquationFault::Missing(format!(
                    "{}: car{{{}}}",
                    l("Kein Wert in dieser Runde", "No value in this round"),
                    node.text
                ))
            }),
            Op::Input => self.values.input().ok_or_else(|| {
                EquationFault::Missing(format!(
                    "{}: INPUT()",
                    l("Kein Wert in dieser Runde", "No value in this round")
                ))
            }),
            Op::Spn => {
                let spn = node.text.parse::<u32>().unwrap_or(0);
                self.values.spn(spn).ok_or_else(|| {
                    EquationFault::Missing(format!(
                        "{}: spn{{{}}}",
                        l("Kein Wert in dieser Runde", "No value in this round"),
                        node.text
                    ))
                })
            }
            Op::RawPid => self.values.raw_pid(&node.text).ok_or_else(|| {
                EquationFault::Missing(format!(
                    "{}: RAW({})",
                    l("Kein Wert in dieser Runde", "No value in this round"),
                    node.text
                ))
            }),
            Op::RawSpn => {
                let spn = node.text.parse::<u32>().unwrap_or(0);
                self.values.raw_spn(spn).ok_or_else(|| {
                    EquationFault::Missing(format!(
                        "{}: RAW(spn{{{}}})",
                        l("Kein Wert in dieser Runde", "No value in this round"),
                        node.text
                    ))
                })
            }
            Op::RawNamed => self.values.raw_named(&node.text).ok_or_else(|| {
                EquationFault::Missing(format!(
                    "{}: RAW(val{{{}}})",
                    l("Kein Wert in dieser Runde", "No value in this round"),
                    node.text
                ))
            }),
            Op::Named | Op::PidRef => {
                let found = if node.op == Op::Named {
                    if self.in_feedback {
                        self.values.previous_named(&node.text)
                    } else {
                        self.values.named(&node.text)
                    }
                } else {
                    self.values.by_pid(&node.text)
                };
                found.ok_or_else(|| {
                    let why = if self.values.knows(&node.text) {
                        l("Kein Wert in dieser Runde", "No value in this round")
                    } else {
                        l("Unbekannter Name", "Unknown name")
                    };
                    EquationFault::Missing(format!("{why}: {}", node.text))
                })
            }
            Op::StoredBoundary => {
                let missing = || {
                    EquationFault::Missing(
                        l("Kein Wert in dieser Runde", "No value in this round").to_string(),
                    )
                };
                match self.eval(node.args[0]) {
                    Ok(EquationValue::Number(n)) if n.is_finite() => Ok(EquationValue::Number(n)),
                    Ok(text @ EquationValue::Text { .. }) => Ok(text),
                    Ok(EquationValue::Number(_)) | Err(_) => Err(missing()),
                }
            }
            Op::Text => Ok(EquationValue::text(node.text.clone())),
            Op::Lookup => self.lookup(node),
            Op::Interp => self.interp(node),
            Op::If => {
                if self.is_true(node.args[0])? {
                    self.eval(node.args[1])
                } else if let Some(&otherwise) = node.args.get(2) {
                    self.eval(otherwise)
                } else {
                    Err(EquationFault::Missing(
                        l(
                            "Die Bedingung trifft nicht zu, und es gibt kein else.",
                            "The condition is not met, and there is no else.",
                        )
                        .to_string(),
                    ))
                }
            }
            Op::Or => {
                let left = self.is_true(node.args[0]);
                let right = self.is_true(node.args[1]);
                match left {
                    Ok(true) => truth(true),
                    Ok(false) => right.and_then(truth),
                    Err(e) => {
                        let _ = right;
                        Err(e)
                    }
                }
            }
            Op::And => {
                let left = self.is_true(node.args[0]);
                let right = self.is_true(node.args[1]);
                match left {
                    Ok(false) => truth(false),
                    Ok(true) => right.and_then(truth),
                    Err(e) => {
                        let _ = right;
                        Err(e)
                    }
                }
            }
            Op::Not => truth(!self.is_true(node.args[0])?),
            Op::Less
            | Op::LessEqual
            | Op::Greater
            | Op::GreaterEqual
            | Op::Equal
            | Op::NotEqual => {
                let a = self.eval(node.args[0])?;
                let b = self.eval(node.args[1])?;
                let order = compare(&a, &b)?;
                truth(match node.op {
                    Op::Less => order.is_some_and(std::cmp::Ordering::is_lt),
                    Op::LessEqual => order.is_some_and(std::cmp::Ordering::is_le),
                    Op::Greater => order.is_some_and(std::cmp::Ordering::is_gt),
                    Op::GreaterEqual => order.is_some_and(std::cmp::Ordering::is_ge),
                    Op::Equal => order.is_some_and(std::cmp::Ordering::is_eq),
                    _ => !order.is_some_and(std::cmp::Ordering::is_eq),
                })
            }
            Op::Coalesce => {
                let mut found = self.eval(node.args[0]);
                for &next in &node.args[1..] {
                    if !matches!(&found, Err(e) if e.is_missing()) {
                        break;
                    }
                    found = self.eval(next);
                }
                found
            }
            Op::Has => match self.eval(node.args[0]) {
                Err(e) if e.is_missing() => truth(false),
                other => other.and_then(|_| truth(true)),
            },
            Op::Str => bounded(written(self.eval(node.args[0])?)),
            Op::Num => match self.eval(node.args[0])? {
                EquationValue::Text {
                    number: Some(n),
                    from_label: true,
                    ..
                } => Ok(EquationValue::Number(n)),
                EquationValue::Text { text, .. } => parse_number(&text)
                    .map(EquationValue::Number)
                    .ok_or_else(|| {
                        EquationFault::Invalid(format!(
                            "{}{text}",
                            l("Keine Zahl: ", "Not a number: ")
                        ))
                    }),
                number => Ok(number),
            },
            Op::Label => {
                let n = self.number(node.args[0])?;
                if !n.is_finite() {
                    return Err(not_finite());
                }
                let text = as_text(self.eval(node.args[1])?)?;
                if text.len() > MAX_TEXT {
                    return Err(fail("Text ist zu lang.", "Text is too long."));
                }
                Ok(EquationValue::Text {
                    text,
                    number: Some(n),
                    from_label: true,
                })
            }
            Op::Concat => {
                let mut text = String::new();
                for &part in &node.args {
                    text.push_str(&written(self.eval(part)?));
                    if text.len() > MAX_TEXT {
                        break; // refused below
                    }
                }
                bounded(text)
            }
            Op::Contains => {
                let text = as_text(self.eval(node.args[0])?)?;
                let part = as_text(self.eval(node.args[1])?)?;
                truth(text.contains(&part))
            }
            Op::Len => {
                let text = as_text(self.eval(node.args[0])?)?;
                Ok(EquationValue::Number(text.chars().count() as f64))
            }
            Op::Lower => bounded(as_text(self.eval(node.args[0])?)?.to_lowercase()),
            Op::Upper => bounded(as_text(self.eval(node.args[0])?)?.to_uppercase()),
            Op::Reset => {
                let again = self.is_known_true(node.args[1])?;
                if let Some(state) = self.state.as_deref_mut()
                    && again
                {
                    state.reset_nodes(self.pid_key, node.index..=node.args[0]);
                }
                self.eval(node.args[0])
            }
            Op::Hold | Op::Latch => self.keep(index, node),
            Op::Keep => self.eval_pack_keep(index, node),
            Op::Feedback => self.eval_feedback(index, node),
            Op::State => self.eval_pack_state(index, node).map(EquationValue::Number),
            Op::StateTime => self
                .eval_pack_state_time(index, node)
                .map(EquationValue::Number),
            Op::StatePrev => self
                .eval_pack_state_prev(index, node)
                .map(EquationValue::Number),
            Op::StateEntered => self
                .eval_pack_state_entered(index, node)
                .map(EquationValue::Number),
            Op::SmoothNoise => self.eval_smoothnoise(node).map(EquationValue::Number),
            Op::Random => self.eval_random(node).map(EquationValue::Number),
            Op::Poisson | Op::Binomial | Op::Gamma => {
                self.eval_dist(node).map(EquationValue::Number)
            }
            _ => self.calculate(index, node).map(EquationValue::Number),
        }
    }

    /// HOLD(expr:freeze) stands still while `freeze` is not 0. LATCH(expr:take)
    /// takes the value while `take` is not 0 and gives it back afterwards.
    /// Before there is anything to give back, both have no value.
    fn keep(&mut self, index: usize, node: &Node) -> Evaluated {
        let latch = node.op == Op::Latch;
        let follow = if latch {
            self.is_known_true(node.args[1])?
        } else {
            !self.is_true(node.args[1])?
        };
        let key = (self.pid_key, index);
        if follow {
            match self.eval(node.args[0]) {
                Ok(value) => {
                    if value.number().is_some_and(|n| !n.is_finite()) {
                        return Err(not_finite());
                    }
                    if let Some(state) = self.state.as_deref_mut() {
                        state.slots.insert(key, SlotState::Kept(value.clone()));
                    }
                    return Ok(value);
                }
                // Nothing to take right now: what was taken before stays.
                Err(e) if latch && e.is_missing() => {}
                Err(e) => return Err(e),
            }
        }
        match self.state.as_deref().and_then(|s| s.slots.get(&key)) {
            Some(SlotState::Kept(value)) => Ok(value.clone()),
            _ => Err(EquationFault::Missing(
                l("Noch nichts gemerkt.", "Nothing kept yet.").to_string(),
            )),
        }
    }

    /// Everything that gives a number.
    fn calculate(&mut self, index: usize, node: &Node) -> Calculated {
        match node.op {
            Op::Number => return Ok(node.number),
            Op::Baro => return self.values.baro_psi().ok_or_else(not_finite),
            Op::Byte => {
                return match self.data.get(node.index) {
                    Some(&b) => Ok(f64::from(b)),
                    None => Err(EquationFault::Short(format!(
                        "{}{}{}{}{}",
                        l("Antwort zu kurz: Byte ", "Answer too short: byte "),
                        byte_name(node.index),
                        l(" fehlt (", " is missing ("),
                        self.data.len(),
                        l(" Datenbytes erhalten).", " data bytes received).")
                    ))),
                };
            }
            Op::Negate => return Ok(-self.number(node.args[0])?),
            Op::Signed8 | Op::Signed16 | Op::Signed24 | Op::Signed32 => {
                let a = self.number(node.args[0])?;
                let bits = match node.op {
                    Op::Signed8 => 8,
                    Op::Signed16 => 16,
                    Op::Signed24 => 24,
                    _ => 32,
                };
                return signed_bits(a, bits);
            }
            Op::Int16 | Op::Int24 | Op::Int32 => return self.join_bytes(node),
            Op::Abs => return Ok(self.number(node.args[0])?.abs()),
            Op::Int => return Ok(self.number(node.args[0])?.trunc()),
            Op::Round => return Ok(self.number(node.args[0])?.round()),
            Op::Time => {
                let time = if self.simulation_time {
                    self.now_secs
                } else {
                    app_seconds()
                };
                return if time.is_finite() {
                    Ok(time)
                } else {
                    Err(not_finite())
                };
            }
            Op::Exp => {
                let r = self.number(node.args[0])?.exp();
                return if r.is_finite() {
                    Ok(r)
                } else {
                    Err(not_finite())
                };
            }
            Op::Ln => {
                let v = self.number(node.args[0])?;
                return if v > 0.0 && v.is_finite() {
                    Ok(v.ln())
                } else {
                    Err(not_finite())
                };
            }
            Op::Sqrt => {
                let v = self.number(node.args[0])?;
                return if v >= 0.0 && v.is_finite() {
                    Ok(v.sqrt())
                } else {
                    Err(not_finite())
                };
            }
            Op::Sin => {
                let v = self.number(node.args[0])?;
                return if v.is_finite() {
                    Ok(v.sin())
                } else {
                    Err(not_finite())
                };
            }
            Op::Cos => {
                let v = self.number(node.args[0])?;
                return if v.is_finite() {
                    Ok(v.cos())
                } else {
                    Err(not_finite())
                };
            }
            Op::Tanh => {
                let v = self.number(node.args[0])?;
                return if v.is_finite() {
                    Ok(v.tanh())
                } else {
                    Err(not_finite())
                };
            }
            Op::Acos => {
                let v = self.number(node.args[0])?;
                return if v.is_finite() && (-1.0..=1.0).contains(&v) {
                    Ok(v.acos())
                } else {
                    Err(not_finite())
                };
            }
            Op::Clamp => {
                let x = self.number(node.args[0])?;
                let lo = self.number(node.args[1])?;
                let hi = self.number(node.args[2])?;
                return if x.is_finite() && lo.is_finite() && hi.is_finite() && lo <= hi {
                    Ok(x.clamp(lo, hi))
                } else {
                    Err(not_finite())
                };
            }
            op if op.is_stateful() => return self.eval_stateful(index, node),
            _ => {}
        }
        // Everything else takes two arguments.
        let a = self.number(node.args[0])?;
        let b = self.number(node.args[1])?;
        match node.op {
            Op::Add => Ok(a + b),
            Op::Subtract => Ok(a - b),
            Op::Multiply => Ok(a * b),
            Op::Divide => {
                if b == 0.0 {
                    return Err(fail("Division durch null.", "Division by zero."));
                }
                Ok(a / b)
            }
            Op::Mod => {
                if b <= 0.0 || !b.is_finite() || !a.is_finite() {
                    return Err(not_finite());
                }
                Ok(a.rem_euclid(b))
            }
            Op::ShiftLeft | Op::ShiftRight => {
                let n = integer(a)?;
                let count = shift_count(b)?;
                // Scaling by a power of two is exact for these magnitudes and
                // avoids the undefined behaviour of shifting negative numbers;
                // floor makes the right shift arithmetic, as on two's
                // complement integers.
                Ok(if node.op == Op::ShiftLeft {
                    n as f64 * 2.0_f64.powi(count)
                } else {
                    (n as f64 * 2.0_f64.powi(-count)).floor()
                })
            }
            Op::Min => Ok(a.min(b)),
            Op::Max => Ok(a.max(b)),
            Op::Bit => {
                let n = integer(a)?;
                let count = shift_count(b)?;
                Ok((((n as u64) >> count) & 1) as f64)
            }
            Op::BitAnd | Op::BitOr => {
                // Bitwise AND and OR work on whole numbers, so both operands are
                // truncated toward zero first.
                let x = integer(a)?;
                let y = integer(b)?;
                Ok(if node.op == Op::BitAnd { x & y } else { x | y } as f64)
            }
            Op::Power => Ok(a.powf(b)),
            _ => Err(fail("Unbekannte Operation.", "Unknown operation.")),
        }
    }

    fn eval_stateful(&mut self, index: usize, node: &Node) -> Calculated {
        let close_integral_on_gap = |state: &mut Option<&mut EquationState>, key: (i32, usize)| {
            if node.op == Op::Integral
                && let Some(st) = state.as_deref_mut()
                && let Some(SlotState::Integral { open, .. }) = st.slots.get_mut(&key)
            {
                *open = false;
            }
        };
        let slot_key = (self.pid_key, index);
        let (param, val) = if node.args.len() == 1 {
            let v = match self.number(node.args[0]) {
                Ok(v) if v.is_finite() => v,
                Ok(_) => {
                    close_integral_on_gap(&mut self.state, slot_key);
                    return Err(not_finite());
                }
                Err(e) => {
                    close_integral_on_gap(&mut self.state, slot_key);
                    return Err(e);
                }
            };
            (0.0, v)
        } else {
            let p = self.number(node.args[0])?;
            let v = self.number(node.args[1])?;
            if !p.is_finite() || !v.is_finite() {
                return Err(not_finite());
            }
            (p, v)
        };

        let Some(state) = self.state.as_deref_mut() else {
            // Stateless fallback (e.g. one-shot scan): first-sample semantics.
            return Ok(match node.op {
                Op::Tot | Op::Integral | Op::Rate | Op::Tdly => 0.0,
                _ => val,
            });
        };

        let key = (self.pid_key, index);
        let now = self.now_secs;

        match node.op {
            Op::Avg => {
                let cap = param.clamp(1.0, MAX_WINDOW_SAMPLES as f64).trunc() as usize;
                let slot = state
                    .slots
                    .entry(key)
                    .or_insert_with(|| SlotState::Avg(VecDeque::new()));
                if !matches!(slot, SlotState::Avg(_)) {
                    *slot = SlotState::Avg(VecDeque::new());
                }
                let SlotState::Avg(buf) = slot else {
                    unreachable!()
                };
                buf.push_back(val);
                while buf.len() > cap {
                    buf.pop_front();
                }
                let sum: f64 = buf.iter().sum();
                Ok(sum / buf.len() as f64)
            }
            Op::Ravg => {
                let slot = state.slots.entry(key).or_insert(SlotState::Ravg {
                    mean: 0.0,
                    count: 0,
                });
                if !matches!(slot, SlotState::Ravg { .. }) {
                    *slot = SlotState::Ravg {
                        mean: 0.0,
                        count: 0,
                    };
                }
                let SlotState::Ravg { mean, count } = slot else {
                    unreachable!()
                };
                *count = count.saturating_add(1);
                *mean += (val - *mean) / (*count as f64);
                Ok(*mean)
            }
            Op::Tavg => {
                let tau = param;
                match state.slots.get_mut(&key) {
                    Some(SlotState::Tavg { value, last_time }) if tau > 0.0 => {
                        let dt = (now - *last_time).max(0.0);
                        if dt > 0.0 {
                            let alpha = 1.0 - (-dt / tau).exp();
                            *value += alpha * (val - *value);
                        }
                        *last_time = now;
                        Ok(*value)
                    }
                    _ => {
                        state.slots.insert(
                            key,
                            SlotState::Tavg {
                                value: val,
                                last_time: now,
                            },
                        );
                        Ok(val)
                    }
                }
            }
            Op::Ewmaf => {
                let w = param.clamp(0.0, 1.0);
                match state.slots.get_mut(&key) {
                    Some(SlotState::Ewmaf { value }) => {
                        *value = w * val + (1.0 - w) * *value;
                        Ok(*value)
                    }
                    _ => {
                        state.slots.insert(key, SlotState::Ewmaf { value: val });
                        Ok(val)
                    }
                }
            }
            Op::Rdly => {
                let delay = param.clamp(0.0, MAX_WINDOW_SAMPLES as f64).trunc() as usize;
                if delay == 0 {
                    state
                        .slots
                        .insert(key, SlotState::Rdly(VecDeque::from([val])));
                    return Ok(val);
                }
                let slot = state
                    .slots
                    .entry(key)
                    .or_insert_with(|| SlotState::Rdly(VecDeque::new()));
                if !matches!(slot, SlotState::Rdly(_)) {
                    *slot = SlotState::Rdly(VecDeque::new());
                }
                let SlotState::Rdly(buf) = slot else {
                    unreachable!()
                };
                buf.push_back(val);
                while buf.len() > delay + 1 {
                    buf.pop_front();
                }
                Ok(buf.front().copied().unwrap_or(val))
            }
            Op::Tdly => {
                // TDLY(seconds:value): the value as it was `seconds` ago.
                // The Torque wiki (https://wiki.torque-bhp.com/view/Equations)
                // describes it as "Time based delay - causes data to be delayed
                // by 'seconds' amount before being returned. Returns 0 until
                // data buffer is full".
                let delay = param.max(0.0);
                let slot = state.slots.entry(key).or_insert_with(|| SlotState::Tdly {
                    first_time: now,
                    samples: VecDeque::new(),
                });
                if !matches!(slot, SlotState::Tdly { .. }) {
                    *slot = SlotState::Tdly {
                        first_time: now,
                        samples: VecDeque::new(),
                    };
                }
                let SlotState::Tdly {
                    first_time,
                    samples,
                } = slot
                else {
                    unreachable!()
                };
                push_sample(samples, now, val);
                let cutoff = now - delay;
                // Keep the newest sample at or before the cutoff, and drop
                // everything older than it.
                while samples.len() > 1 && samples.get(1).is_some_and(|&(t, _)| t <= cutoff) {
                    samples.pop_front();
                }
                if delay <= 0.0 {
                    Ok(val)
                } else if now - *first_time < delay {
                    Ok(0.0)
                } else {
                    Ok(samples
                        .iter()
                        .rev()
                        .find(|&&(t, _)| t <= cutoff)
                        .map_or(0.0, |&(_, v)| v))
                }
            }
            Op::Tot => {
                let window = param;
                match state.slots.get_mut(&key) {
                    Some(SlotState::Tot {
                        total,
                        last_time,
                        segments,
                    }) => {
                        let dt = (now - *last_time).max(0.0);
                        if val != 0.0 && dt > 0.0 {
                            *total += dt;
                            match segments.back_mut() {
                                // Still on since the last interval ended:
                                // lengthen it instead of storing another one.
                                Some(last) if last.end >= *last_time => {
                                    last.end = now;
                                    last.on += dt;
                                }
                                _ => segments.push_back(TotSegment {
                                    start: *last_time,
                                    end: now,
                                    on: dt,
                                }),
                            }
                            while segments.len() > MAX_TIME_QUEUE {
                                let Some(oldest) = segments.pop_front() else {
                                    break;
                                };
                                if let Some(next) = segments.front_mut() {
                                    next.start = oldest.start;
                                    next.on += oldest.on;
                                }
                            }
                        }
                        *last_time = now;
                        if window <= 0.0 {
                            Ok(*total)
                        } else {
                            let cutoff = now - window;
                            while segments.front().is_some_and(|s| s.end <= cutoff) {
                                segments.pop_front();
                            }
                            Ok(segments.iter().map(|s| s.inside(cutoff)).sum())
                        }
                    }
                    _ => {
                        state.slots.insert(
                            key,
                            SlotState::Tot {
                                total: 0.0,
                                last_time: now,
                                segments: VecDeque::new(),
                            },
                        );
                        Ok(0.0)
                    }
                }
            }
            Op::Integral => match state.slots.get_mut(&key) {
                Some(SlotState::Integral {
                    acc,
                    prev,
                    last_time,
                    open,
                }) => {
                    // Only count intervals between consecutive good readings.
                    // Any gap event (open == false) or backwards clock (now < last_time)
                    // adds nothing; this good reading opens a new interval.
                    if *open && now > *last_time {
                        *acc += 0.5 * (*prev + val) * (now - *last_time);
                    }
                    *prev = val;
                    *last_time = now;
                    *open = true;
                    Ok(*acc)
                }
                _ => {
                    state.slots.insert(
                        key,
                        SlotState::Integral {
                            acc: 0.0,
                            prev: val,
                            last_time: now,
                            open: true,
                        },
                    );
                    Ok(0.0)
                }
            },
            Op::Rate => match state.slots.get_mut(&key) {
                Some(SlotState::Rate { prev, last_time }) => {
                    let dt = now - *last_time;
                    let rate = if dt > 0.0 { (val - *prev) / dt } else { 0.0 };
                    *prev = val;
                    *last_time = now;
                    Ok(rate)
                }
                _ => {
                    state.slots.insert(
                        key,
                        SlotState::Rate {
                            prev: val,
                            last_time: now,
                        },
                    );
                    Ok(0.0)
                }
            },
            Op::Rmin => {
                let window = param;
                let slot = state.slots.entry(key).or_insert_with(|| SlotState::Rmin {
                    best: val,
                    samples: VecDeque::new(),
                });
                if !matches!(slot, SlotState::Rmin { .. }) {
                    *slot = SlotState::Rmin {
                        best: val,
                        samples: VecDeque::new(),
                    };
                }
                let SlotState::Rmin { best, samples } = slot else {
                    unreachable!()
                };
                if window <= 0.0 {
                    if val < *best {
                        *best = val;
                    }
                    Ok(*best)
                } else {
                    let cutoff = now - window;
                    drop_expired(samples, cutoff);
                    // Monotonic deque: an older sample that is not smaller
                    // than this one can never be the minimum again while
                    // this newer one is in the window.
                    while samples.back().is_some_and(|&(_, v)| v >= val) {
                        samples.pop_back();
                    }
                    push_sample(samples, now, val);
                    drop_expired(samples, cutoff);
                    Ok(samples.front().map_or(val, |&(_, v)| v))
                }
            }
            Op::Rmax => {
                let window = param;
                let slot = state.slots.entry(key).or_insert_with(|| SlotState::Rmax {
                    best: val,
                    samples: VecDeque::new(),
                });
                if !matches!(slot, SlotState::Rmax { .. }) {
                    *slot = SlotState::Rmax {
                        best: val,
                        samples: VecDeque::new(),
                    };
                }
                let SlotState::Rmax { best, samples } = slot else {
                    unreachable!()
                };
                if window <= 0.0 {
                    if val > *best {
                        *best = val;
                    }
                    Ok(*best)
                } else {
                    let cutoff = now - window;
                    drop_expired(samples, cutoff);
                    // Monotonic deque: an older sample that is not larger
                    // than this one can never be the maximum again while
                    // this newer one is in the window.
                    while samples.back().is_some_and(|&(_, v)| v <= val) {
                        samples.pop_back();
                    }
                    push_sample(samples, now, val);
                    drop_expired(samples, cutoff);
                    Ok(samples.front().map_or(val, |&(_, v)| v))
                }
            }
            Op::Tmed => {
                // TMED(seconds:value): the median of the readings of the last
                // `seconds`, of all of them with 0.
                let window = param;
                if window < 0.0 {
                    return Err(fail("Zeitspanne unter null.", "Time window below zero."));
                }
                let slot = state
                    .slots
                    .entry(key)
                    .or_insert_with(|| SlotState::Tmed(VecDeque::new()));
                if !matches!(slot, SlotState::Tmed(_)) {
                    *slot = SlotState::Tmed(VecDeque::new());
                }
                let SlotState::Tmed(samples) = slot else {
                    unreachable!()
                };
                push_sample(samples, now, val);
                if window > 0.0 {
                    drop_expired(samples, now - window);
                }
                Ok(median(samples))
            }
            Op::Slew => {
                let max_per_sec = param;
                match state.slots.get_mut(&key) {
                    Some(SlotState::Slew { value, last_time }) => {
                        let dt = (now - *last_time).max(0.0);
                        if max_per_sec > 0.0 && dt > 0.0 {
                            let limit = max_per_sec * dt;
                            let step = (val - *value).clamp(-limit, limit);
                            *value += step;
                        }
                        *last_time = now;
                        Ok(*value)
                    }
                    _ => {
                        state.slots.insert(
                            key,
                            SlotState::Slew {
                                value: val,
                                last_time: now,
                            },
                        );
                        Ok(val)
                    }
                }
            }
            _ => Err(fail("Unbekannte Operation.", "Unknown operation.")),
        }
    }

    /// INTERP: the input looked up in the inline points or in the named
    /// table of the car, interpolated between the points and held at the
    /// `y` of the nearest end outside them. A named table without points
    /// passes the input through.
    fn eval_limits(
        &mut self,
        limits: Option<(usize, usize)>,
    ) -> Result<sampling::Limits, EquationFault> {
        let Some((lo, hi)) = limits else {
            return Ok(sampling::Limits::default());
        };
        let low = self.number(lo)?;
        let high = self.number(hi)?;
        Ok(sampling::Limits {
            low: Some(low),
            high: Some(high),
        })
    }

    fn eval_random(&mut self, node: &Node) -> Result<f64, EquationFault> {
        let Some(spec) = node.pack_call.as_deref() else {
            return Err(not_finite());
        };
        let PackCallSpec::Random {
            kind,
            curve_name,
            inline_curve,
            inline_curve_exprs,
            inline_curve_kind,
            limits,
            call_index,
        } = spec
        else {
            return Err(not_finite());
        };
        let lim = self.eval_limits(*limits)?;
        let mut stream =
            sampling::DrawStream::new(self.pack.stream_seed, self.pack.counter, *call_index);
        let result = if let Some(name) = curve_name {
            match self.tables.get(name) {
                None => {
                    return Err(EquationFault::Missing(format!(
                        "{}: {}",
                        l("Unbekannte Kurve", "Unknown curve"),
                        name
                    )));
                }
                Some(PreparedTable::Invalid(de, en)) => {
                    return Err(EquationFault::Invalid(l(de, en).to_string()));
                }
                Some(PreparedTable::Sorted { points, kind: ck }) => {
                    sampling::sample_random(&mut stream, *kind, Some((points, *ck)), lim)
                }
            }
        } else if let Some((pts, ck)) = inline_curve {
            sampling::sample_random(&mut stream, *kind, Some((pts, *ck)), lim)
        } else if !inline_curve_exprs.is_empty() {
            let mut pts = Vec::with_capacity(inline_curve_exprs.len());
            for &(px, py) in inline_curve_exprs {
                pts.push([self.number(px)?, self.number(py)?]);
            }
            match prepare_points(pts) {
                Ok(sorted) => sampling::sample_random(
                    &mut stream,
                    *kind,
                    Some((&sorted, *inline_curve_kind)),
                    lim,
                ),
                Err((de, en)) => return Err(EquationFault::Invalid(l(de, en).to_string())),
            }
        } else {
            sampling::sample_random(&mut stream, *kind, None, lim)
        };
        result.map_err(|_| not_finite())
    }

    fn note_costly_distribution(&self, node: &Node, name: &str, value: f64) {
        if value < COSTLY_DISTRIBUTION_PARAMETER {
            return;
        }
        if node
            .args
            .first()
            .is_some_and(|&id| constant_expr(&self.program.nodes, id).is_some())
        {
            return;
        }
        if PACK_COST_DEPTH.with(|depth| depth.get() == 0) {
            return;
        }
        let text = format!(
            "{name} used parameter {value}, which is costly (at least {COSTLY_DISTRIBUTION_PARAMETER})"
        );
        PACK_COST_HITS.with(|hits| {
            let mut hits = hits.borrow_mut();
            if !hits.contains(&text) {
                hits.push(text);
            }
        });
    }

    fn eval_dist(&mut self, node: &Node) -> Result<f64, EquationFault> {
        let Some(PackCallSpec::Dist { limits, call_index }) = node.pack_call.as_deref() else {
            return Err(not_finite());
        };
        let lim = self.eval_limits(*limits)?;
        let mut stream =
            sampling::DrawStream::new(self.pack.stream_seed, self.pack.counter, *call_index);
        let result = match node.op {
            Op::Poisson => {
                let mean = self.number(node.args[0])?;
                self.note_costly_distribution(node, "POISSON", mean);
                sampling::sample_poisson(&mut stream, mean, lim)
            }
            Op::Binomial => {
                let n = self.number(node.args[0])?;
                self.note_costly_distribution(node, "BINOMIAL", n);
                let p = self.number(node.args[1])?;
                sampling::sample_binomial(&mut stream, n, p, lim)
            }
            Op::Gamma => {
                let shape = self.number(node.args[0])?;
                self.note_costly_distribution(node, "GAMMA", shape);
                let scale = self.number(node.args[1])?;
                sampling::sample_gamma(&mut stream, shape, scale, lim)
            }
            _ => unreachable!(),
        };
        result.map_err(|_| not_finite())
    }

    fn eval_pack_keep(&mut self, index: usize, node: &Node) -> Evaluated {
        let Some(PackCallSpec::Keep(mode)) = node.pack_call.as_deref() else {
            return Err(not_finite());
        };
        let mode = *mode;
        let key = (self.pid_key, index);
        match mode {
            KeepMode::Run => {
                if let Some(SlotState::PackKeep { value, .. }) =
                    self.state.as_deref().and_then(|s| s.slots.get(&key))
                {
                    return Ok(value.clone());
                }
                let val = self.eval(node.args[0])?;
                if let Some(state) = self.state.as_deref_mut() {
                    state.slots.insert(
                        key,
                        SlotState::PackKeep {
                            value: val.clone(),
                            last_interval: None,
                            last_cond: false,
                        },
                    );
                }
                Ok(val)
            }
            KeepMode::Interval(period_node) => {
                let period = self.number(period_node)?;
                if !(period > 0.0 && period.is_finite()) {
                    return Err(not_finite());
                }
                let interval = ((self.now_secs / period) + 1e-9).floor() as i64;
                if let Some(SlotState::PackKeep {
                    value,
                    last_interval: Some(prev),
                    ..
                }) = self.state.as_deref().and_then(|s| s.slots.get(&key))
                    && *prev == interval
                {
                    return Ok(value.clone());
                }
                let val = self.eval(node.args[0])?;
                if let Some(state) = self.state.as_deref_mut() {
                    state.slots.insert(
                        key,
                        SlotState::PackKeep {
                            value: val.clone(),
                            last_interval: Some(interval),
                            last_cond: false,
                        },
                    );
                }
                Ok(val)
            }
            KeepMode::Until(cond_node) => {
                let cond_now = self.is_known_true(cond_node)?;
                let existing = self.state.as_deref().and_then(|s| match s.slots.get(&key) {
                    Some(SlotState::PackKeep {
                        value, last_cond, ..
                    }) => Some((value.clone(), *last_cond)),
                    _ => None,
                });
                match existing {
                    Some((prev_val, prev_cond)) => {
                        let refresh = cond_now && !prev_cond;
                        let val = if refresh {
                            self.eval(node.args[0])?
                        } else {
                            prev_val
                        };
                        if let Some(state) = self.state.as_deref_mut() {
                            state.slots.insert(
                                key,
                                SlotState::PackKeep {
                                    value: val.clone(),
                                    last_interval: None,
                                    last_cond: cond_now,
                                },
                            );
                        }
                        Ok(val)
                    }
                    None => {
                        let val = self.eval(node.args[0])?;
                        if let Some(state) = self.state.as_deref_mut() {
                            state.slots.insert(
                                key,
                                SlotState::PackKeep {
                                    value: val.clone(),
                                    last_interval: None,
                                    last_cond: cond_now,
                                },
                            );
                        }
                        Ok(val)
                    }
                }
            }
        }
    }

    fn eval_smoothnoise(&mut self, node: &Node) -> Result<f64, EquationFault> {
        let period = self.number(node.args[1])?;
        if !(period > 0.0 && period.is_finite()) {
            return Err(not_finite());
        }
        let pos = self.now_secs / period;
        let idx = (pos + 1e-9).floor();
        let frac = (pos - idx).clamp(0.0, 1.0);
        let c0 = idx as i64 as u64;
        let c1 = (idx as i64).wrapping_add(1) as u64;
        let saved_counter = self.pack.counter;
        self.pack.counter = c0;
        let v0 = self.number(node.args[0]);
        self.pack.counter = c1;
        let v1 = self.number(node.args[0]);
        self.pack.counter = saved_counter;
        let v0 = v0?;
        let v1 = v1?;
        let out = v0 + frac * (v1 - v0);
        if out.is_finite() {
            Ok(out)
        } else {
            Err(not_finite())
        }
    }

    fn eval_feedback(&mut self, index: usize, node: &Node) -> Evaluated {
        let key = (self.pid_key, index);
        let existing = self.state.as_deref().and_then(|s| match s.slots.get(&key) {
            Some(SlotState::PackFeedback { last_valid }) => Some(last_valid.clone()),
            _ => None,
        });
        match existing {
            None => {
                // First step (or right after RESET): mark initialized and return start.
                if let Some(state) = self.state.as_deref_mut() {
                    state
                        .slots
                        .insert(key, SlotState::PackFeedback { last_valid: None });
                }
                self.eval(node.args[1])
            }
            Some(last_valid) => {
                let saved = self.in_feedback;
                self.in_feedback = true;
                let prev = self.eval(node.args[0]);
                self.in_feedback = saved;
                match prev {
                    Ok(v) => {
                        if let Some(state) = self.state.as_deref_mut() {
                            state.slots.insert(
                                key,
                                SlotState::PackFeedback {
                                    last_valid: Some(v.clone()),
                                },
                            );
                        }
                        Ok(v)
                    }
                    Err(_) => match last_valid {
                        Some(kept) => Ok(kept),
                        None => self.eval(node.args[1]),
                    },
                }
            }
        }
    }

    fn eval_pack_state(&mut self, index: usize, node: &Node) -> Result<f64, EquationFault> {
        let key = (self.pid_key, index);
        let existing = self.state.as_deref().and_then(|s| match s.slots.get(&key) {
            Some(&SlotState::PackState { current }) => Some(current),
            _ => None,
        });
        let Some(current) = existing else {
            let start = self.number(node.args[0])?;
            if !start.is_finite() {
                return Err(not_finite());
            }
            if let Some(state) = self.state.as_deref_mut() {
                state
                    .slots
                    .insert(key, SlotState::PackState { current: start });
            }
            return Ok(start);
        };
        for pair in node.args[1..].as_chunks::<2>().0 {
            let cond = self.number(pair[0])?;
            if !cond.is_finite() {
                return Err(not_finite());
            }
            if cond != 0.0 {
                let next = self.number(pair[1])?;
                if !next.is_finite() {
                    return Err(not_finite());
                }
                if let Some(state) = self.state.as_deref_mut() {
                    state
                        .slots
                        .insert(key, SlotState::PackState { current: next });
                }
                return Ok(next);
            }
        }
        Ok(current)
    }

    fn eval_pack_state_time(&mut self, index: usize, node: &Node) -> Result<f64, EquationFault> {
        let val = self.number(node.args[0])?;
        if !val.is_finite() {
            return Err(not_finite());
        }
        let key = (self.pid_key, index);
        let existing = self.state.as_deref().and_then(|s| match s.slots.get(&key) {
            Some(&SlotState::PackStateTime {
                current,
                entered_at,
            }) => Some((current, entered_at)),
            _ => None,
        });
        match existing {
            Some((current, entered_at)) if current == val => {
                Ok((self.now_secs - entered_at).max(0.0))
            }
            _ => {
                if let Some(state) = self.state.as_deref_mut() {
                    state.slots.insert(
                        key,
                        SlotState::PackStateTime {
                            current: val,
                            entered_at: self.now_secs,
                        },
                    );
                }
                Ok(0.0)
            }
        }
    }

    fn eval_pack_state_prev(&mut self, index: usize, node: &Node) -> Result<f64, EquationFault> {
        let val = self.number(node.args[0])?;
        if !val.is_finite() {
            return Err(not_finite());
        }
        let key = (self.pid_key, index);
        let existing = self.state.as_deref().and_then(|s| match s.slots.get(&key) {
            Some(&SlotState::PackStatePrev { current, prev }) => Some((current, prev)),
            _ => None,
        });
        match existing {
            None => {
                if let Some(state) = self.state.as_deref_mut() {
                    state.slots.insert(
                        key,
                        SlotState::PackStatePrev {
                            current: val,
                            prev: None,
                        },
                    );
                }
                Err(fail("Kein vorheriger Zustand.", "No previous state."))
            }
            Some((current, prev)) => {
                if val != current {
                    if let Some(state) = self.state.as_deref_mut() {
                        state.slots.insert(
                            key,
                            SlotState::PackStatePrev {
                                current: val,
                                prev: Some(current),
                            },
                        );
                    }
                    Ok(current)
                } else if let Some(p) = prev {
                    Ok(p)
                } else {
                    Err(fail("Kein vorheriger Zustand.", "No previous state."))
                }
            }
        }
    }

    fn eval_pack_state_entered(&mut self, index: usize, node: &Node) -> Result<f64, EquationFault> {
        let val = self.number(node.args[0])?;
        if !val.is_finite() {
            return Err(not_finite());
        }
        let target = if let Some(&target_node) = node.args.get(1) {
            let t = self.number(target_node)?;
            if !t.is_finite() {
                return Err(not_finite());
            }
            Some(t)
        } else {
            None
        };
        let key = (self.pid_key, index);
        let existing = self.state.as_deref().and_then(|s| match s.slots.get(&key) {
            Some(&SlotState::PackStateEntered { current }) => Some(current),
            _ => None,
        });
        match existing {
            None => {
                if let Some(state) = self.state.as_deref_mut() {
                    state
                        .slots
                        .insert(key, SlotState::PackStateEntered { current: val });
                }
                Ok(0.0)
            }
            Some(current) => {
                let changed = val != current;
                if let Some(state) = self.state.as_deref_mut() {
                    state
                        .slots
                        .insert(key, SlotState::PackStateEntered { current: val });
                }
                let matched = changed && target.is_none_or(|t| val == t);
                Ok(if matched { 1.0 } else { 0.0 })
            }
        }
    }

    fn interp(&mut self, node: &Node) -> Evaluated {
        let input = self.eval(node.args[0])?;
        let x = as_number(&input)?;
        // A root of a negative number for example. It has no place in the
        // table, and looking for one would end the program.
        if x.is_nan() {
            return Err(not_finite());
        }
        if !node.text.is_empty() {
            let out = match self.tables.get(&node.text) {
                None => Err(EquationFault::Invalid(format!(
                    "{}: {}",
                    l("Unbekannte INTERP-Tabelle", "Unknown INTERP table"),
                    node.text
                ))),
                Some(PreparedTable::Invalid(de, en)) => Err(EquationFault::Invalid(format!(
                    "{}: {}",
                    l(de, en),
                    node.text
                ))),
                Some(PreparedTable::Sorted { points, kind }) => {
                    Ok(EquationValue::Number(evaluate_curve(x, points, *kind)))
                }
            };
            if out.is_ok() {
                note_curve_sample(&node.text, x, self.pid_key);
            }
            return out;
        }
        let out = if let Some(points) = &node.interp_const {
            Ok(EquationValue::Number(evaluate_curve(
                x,
                points,
                node.curve_kind,
            )))
        } else {
            let mut points = Vec::with_capacity(node.interp.len());
            for &(px, py) in &node.interp {
                points.push([self.number(px)?, self.number(py)?]);
            }
            match prepare_points(points) {
                Ok(sorted) => Ok(EquationValue::Number(evaluate_curve(
                    x,
                    &sorted,
                    node.curve_kind,
                ))),
                Err((de, en)) => Err(EquationFault::Invalid(l(de, en).to_string())),
            }
        };
        if out.is_ok() {
            note_curve_sample("", x, self.pid_key);
        }
        out
    }

    /// The result of a LOOKUP. A quoted text keeps the number of the input.
    fn lookup_result(&mut self, node: usize, input: &EquationValue) -> Evaluated {
        let result = &self.program.nodes[node];
        if result.op == Op::Text {
            return Ok(EquationValue::Text {
                text: result.text.clone(),
                number: input.number(),
                from_label: false,
            });
        }
        self.eval(node)
    }

    /// LOOKUP: an exact key first, then a range (both ends included), then
    /// the default, as Torque searches its table.
    fn lookup(&mut self, node: &Node) -> Evaluated {
        let Some(table) = &node.lookup else {
            return Err(fail("Unbekannte Operation.", "Unknown operation."));
        };
        let input = self.eval(node.args[0])?;
        for entry in &table.entries {
            if entry.high.is_none() {
                let hit = match self.eval(entry.low)? {
                    EquationValue::Number(key) => input.number() == Some(key),
                    key => compare(&key, &input).is_ok_and(|o| o.is_some_and(|o| o.is_eq())),
                };
                if hit {
                    return self.lookup_result(entry.value, &input);
                }
            }
        }
        if let Some(number) = input.number() {
            for entry in &table.entries {
                if let Some(high_node) = entry.high {
                    let a = self.number(entry.low)?;
                    let b = self.number(high_node)?;
                    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                    if number >= lo && number <= hi {
                        return self.lookup_result(entry.value, &input);
                    }
                }
            }
        }
        match table.default {
            Some(default) => self.lookup_result(default, &input),
            None => Ok(input),
        }
    }
}

/// Parameter at or above which POISSON, GAMMA and BINOMIAL are costly.
pub const COSTLY_DISTRIBUTION_PARAMETER: f64 = 10_000.0;

thread_local! {
    static PACK_COST_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static PACK_COST_HITS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn begin_pack_cost_watch() {
    PACK_COST_DEPTH.with(|depth| {
        if depth.get() == 0 {
            PACK_COST_HITS.with(|hits| hits.borrow_mut().clear());
        }
        depth.set(depth.get() + 1);
    });
}

fn end_pack_cost_watch() {
    PACK_COST_DEPTH.with(|depth| depth.set(depth.get().saturating_sub(1)));
}

/// Costly distribution calls seen while evaluating pack formulas since the
/// outermost pack evaluation started, for arguments that are not constant.
pub fn take_pack_cost_warnings() -> Vec<String> {
    PACK_COST_HITS.with(|hits| hits.borrow_mut().drain(..).collect())
}

fn constant_expr(nodes: &[Node], id: usize) -> Option<f64> {
    let node = nodes.get(id)?;
    let arg = |i: usize| {
        node.args
            .get(i)
            .and_then(|&child| constant_expr(nodes, child))
    };
    match node.op {
        Op::Number => Some(node.number),
        Op::Negate => arg(0).map(|v| -v),
        Op::Add => Some(arg(0)? + arg(1)?),
        Op::Subtract => Some(arg(0)? - arg(1)?),
        Op::Multiply => Some(arg(0)? * arg(1)?),
        Op::Divide => {
            let b = arg(1)?;
            if b == 0.0 { None } else { Some(arg(0)? / b) }
        }
        _ => None,
    }
}

fn distribution_cost_parameter(nodes: &[Node], node: &Node) -> Option<(&'static str, Option<f64>)> {
    let (name, arg) = match node.op {
        Op::Poisson => ("POISSON", 0),
        Op::Binomial => ("BINOMIAL", 0),
        Op::Gamma => ("GAMMA", 0),
        _ => return None,
    };
    let value = node.args.get(arg).and_then(|&id| constant_expr(nodes, id));
    Some((name, value))
}

impl TorqueEquation {
    /// Distribution calls whose constant parameter is costly.
    pub fn costly_constant_distribution_calls(&self) -> Vec<String> {
        let Some(program) = &self.program else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for node in &program.nodes {
            if let Some((name, Some(value))) = distribution_cost_parameter(&program.nodes, node)
                && value >= COSTLY_DISTRIBUTION_PARAMETER
            {
                let text = format!(
                    "{name} has constant parameter {value}, which is costly (at least {COSTLY_DISTRIBUTION_PARAMETER})"
                );
                if !out.contains(&text) {
                    out.push(text);
                }
            }
        }
        out
    }
}

/// Value of a plain constant number node (including unary negation), or
/// `None` when the node is a general expression.
fn const_number(nodes: &[Node], id: usize) -> Option<f64> {
    let node = &nodes[id];
    match node.op {
        Op::Number => Some(node.number),
        Op::Negate => const_number(nodes, node.args[0]).map(|v| -v),
        _ => None,
    }
}

/// Validates and sorts a table of `[x, y]` points once.
fn prepare_points(
    mut points: Vec<[f64; 2]>,
) -> Result<Vec<[f64; 2]>, (&'static str, &'static str)> {
    if points.is_empty() {
        return Ok(points);
    }
    if points.len() < 2 {
        return Err((
            "Eine INTERP-Tabelle braucht mindestens zwei Punkte.",
            "An INTERP table needs at least two points.",
        ));
    }
    if points.iter().flatten().any(|v| !v.is_finite()) {
        return Err((
            "Eine INTERP-Tabelle hat einen Punkt, der keine endliche Zahl ist.",
            "An INTERP table has a point that is not a finite number.",
        ));
    }
    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
    if points.windows(2).any(|w| w[0][0] == w[1][0]) {
        return Err((
            "Eine INTERP-Tabelle hat zwei Punkte mit demselben x.",
            "An INTERP table has two points with the same x.",
        ));
    }
    Ok(points)
}

fn prepare_table(points: Vec<[f64; 2]>) -> PreparedTable {
    prepare_table_with_kind(points, CurveKind::Linear)
}

fn prepare_table_with_kind(points: Vec<[f64; 2]>, kind: CurveKind) -> PreparedTable {
    match prepare_points(points) {
        Ok(sorted) => PreparedTable::Sorted {
            points: sorted,
            kind,
        },
        Err((de, en)) => PreparedTable::Invalid(de, en),
    }
}

/// The value of a pre-validated, x-sorted table at `x`: linear between the
/// two points around `x`, the `y` of the nearest end outside them. No points
/// pass `x` through.
pub(crate) fn evaluate_curve(x: f64, sorted: &[[f64; 2]], kind: CurveKind) -> f64 {
    if sorted.is_empty() {
        return x;
    }
    let first = sorted[0];
    let last = sorted[sorted.len() - 1];
    if x <= first[0] {
        return first[1];
    }
    if x >= last[0] {
        return last[1];
    }
    match kind {
        CurveKind::Linear => {
            let i = sorted.partition_point(|p| p[0] <= x);
            let a = sorted[i - 1];
            let b = sorted[i];
            a[1] + (x - a[0]) * (b[1] - a[1]) / (b[0] - a[0])
        }
        CurveKind::Step => {
            for w in sorted.windows(2) {
                if x >= w[0][0] && x <= w[1][0] {
                    return w[0][1];
                }
            }
            last[1]
        }
    }
}

fn only_number(value: Evaluated) -> Result<f64, String> {
    value
        .and_then(|v| as_number(&v))
        .map_err(EquationFault::into_reason)
}

/// A parsed equation. Parse once, evaluate for every answer.
#[derive(Clone, Debug, Default)]
pub struct TorqueEquation {
    program: Option<Arc<Program>>,
    bytes_needed: usize,
    text: String,
    error: String,
}

impl TorqueEquation {
    pub fn new(text: &str) -> Self {
        Self::parse_with_mode(text, false)
    }

    /// Parse a formula for a demo vehicle pack, enabling `RANDOM`, `POISSON`,
    /// `BINOMIAL`, `GAMMA`, `KEEP`, `SMOOTHNOISE`, and `FEEDBACK`.
    pub fn new_for_pack(text: &str) -> Self {
        Self::parse_with_mode(text, true)
    }

    fn parse_with_mode(text: &str, pack_mode: bool) -> Self {
        let mut eq = Self {
            text: text.to_string(),
            ..Self::default()
        };
        let trimmed = trim(text);
        if trimmed.is_empty() {
            eq.error = l("Leere Gleichung", "Empty equation").to_string();
            return eq;
        }
        match Parser::with_mode(trimmed, pack_mode).parse() {
            Ok((program, bytes_needed)) => {
                eq.program = Some(Arc::new(program));
                eq.bytes_needed = bytes_needed;
            }
            Err(error) => eq.error = error,
        }
        eq
    }

    /// Names of functions in this equation that need a start value to produce
    /// their defined result and were written without one.
    /// FEEDBACK and STATE already require a start value at parse time.
    pub fn missing_start_value_functions(&self) -> Vec<&'static str> {
        let Some(program) = &self.program else {
            return Vec::new();
        };
        let mut out = Vec::new();
        // All nodes are checked, including those in branches that are not taken.
        for n in &program.nodes {
            if let Some((name, start)) = n.required_start_argument()
                && start.is_none_or(|i| program.nodes.get(i).is_none())
                && !out.contains(&name)
            {
                out.push(name);
            }
        }
        out
    }

    /// True when `^` sits directly next to `+`, `-`, `*` or `/` without
    /// parentheses making the grouping explicit. Torque evaluates `^` loosest
    /// of all (`1 - x^2` means `(1 - x)^2`, `2 * 3^2` means `(2 * 3)^2`).
    pub fn has_ambiguous_power(&self) -> bool {
        self.program.as_ref().is_some_and(|p| p.ambiguous_power)
    }

    /// Named curves referenced by INTERP(x:'name') or RANDOM(curve='name').
    pub fn referenced_curves(&self) -> Vec<String> {
        let Some(program) = &self.program else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for n in &program.nodes {
            if n.op == Op::Interp && !n.text.is_empty() {
                out.push(n.text.clone());
            } else if n.op == Op::Random
                && let Some(PackCallSpec::Random {
                    curve_name: Some(name),
                    ..
                }) = n.pack_call.as_deref()
            {
                out.push(name.clone());
            }
        }
        out
    }

    /// Whether the equation contains vehicle-only references (`[...]`, `A`..`ZZ`,
    /// `BARO()`, `car{...}`) that have no meaning in a demo pack.
    pub fn has_disallowed_pack_refs(&self) -> bool {
        self.uses(|op| matches!(op, Op::Byte | Op::PidRef | Op::Baro | Op::Car))
    }
}

/// Copies equation trees so that one pack signal can be replaced by the
/// formula that computes it.
mod fold {
    use super::{KeepMode, LookupEntry, LookupTable, MAX_HEIGHT, Node, Op, PackCallSpec};
    use std::collections::BTreeMap;

    /// A child copier: maps a node index of the source tree to its copy.
    type CopyChild<'a> = &'a mut dyn FnMut(usize, &mut Vec<Node>) -> Option<usize>;

    fn height_of(n: &Node, out: &[Node]) -> usize {
        let mut below = n.args.iter().map(|&a| out[a].height).max().unwrap_or(0);
        for &(x, y) in &n.interp {
            below = below.max(out[x].height).max(out[y].height);
        }
        if let Some(PackCallSpec::Random {
            inline_curve_exprs, ..
        }) = n.pack_call.as_deref()
        {
            for &(x, y) in inline_curve_exprs {
                below = below.max(out[x].height).max(out[y].height);
            }
        }
        below + 1
    }

    fn push(mut n: Node, out: &mut Vec<Node>) -> Option<usize> {
        n.height = height_of(&n, out);
        if n.height > MAX_HEIGHT {
            return None;
        }
        out.push(n);
        Some(out.len() - 1)
    }

    /// Copies `n` with its children, lookup entries, interpolation points and
    /// pack-call subexpressions replaced through `copy_child`. The copy keeps
    /// `index`, `call_index`, and all other fields.
    fn rebuild(n: &Node, copy_child: CopyChild<'_>, out: &mut Vec<Node>) -> Option<Node> {
        let mut args = Vec::with_capacity(n.args.len());
        for &a in &n.args {
            args.push(copy_child(a, out)?);
        }
        let lookup = match &n.lookup {
            None => None,
            Some(table) => {
                let default = match table.default {
                    Some(d) => Some(copy_child(d, out)?),
                    None => None,
                };
                let mut entries = Vec::with_capacity(table.entries.len());
                for e in &table.entries {
                    entries.push(LookupEntry {
                        low: copy_child(e.low, out)?,
                        high: match e.high {
                            Some(h) => Some(copy_child(h, out)?),
                            None => None,
                        },
                        value: copy_child(e.value, out)?,
                    });
                }
                Some(Box::new(LookupTable { default, entries }))
            }
        };
        let mut interp = Vec::with_capacity(n.interp.len());
        for &(x, y) in &n.interp {
            interp.push((copy_child(x, out)?, copy_child(y, out)?));
        }
        let pack_call = match n.pack_call.as_deref() {
            None => None,
            Some(PackCallSpec::Random {
                kind,
                curve_name,
                inline_curve,
                inline_curve_exprs,
                inline_curve_kind,
                limits,
                call_index,
            }) => {
                let mut exprs = Vec::with_capacity(inline_curve_exprs.len());
                for &(x, y) in inline_curve_exprs {
                    exprs.push((copy_child(x, out)?, copy_child(y, out)?));
                }
                let limits = match limits {
                    Some((lo, hi)) => Some((copy_child(*lo, out)?, copy_child(*hi, out)?)),
                    None => None,
                };
                Some(Box::new(PackCallSpec::Random {
                    kind: *kind,
                    curve_name: curve_name.clone(),
                    inline_curve: inline_curve.clone(),
                    inline_curve_exprs: exprs,
                    inline_curve_kind: *inline_curve_kind,
                    limits,
                    call_index: *call_index,
                }))
            }
            Some(PackCallSpec::Dist { limits, call_index }) => {
                let limits = match limits {
                    Some((lo, hi)) => Some((copy_child(*lo, out)?, copy_child(*hi, out)?)),
                    None => None,
                };
                Some(Box::new(PackCallSpec::Dist {
                    limits,
                    call_index: *call_index,
                }))
            }
            Some(PackCallSpec::Keep(mode)) => {
                let mode = match *mode {
                    KeepMode::Run => KeepMode::Run,
                    KeepMode::Interval(p) => KeepMode::Interval(copy_child(p, out)?),
                    KeepMode::Until(c) => KeepMode::Until(copy_child(c, out)?),
                };
                Some(Box::new(PackCallSpec::Keep(mode)))
            }
        };
        Some(Node {
            op: n.op,
            number: n.number,
            index: n.index,
            args,
            height: 1,
            lookup,
            interp,
            interp_const: n.interp_const.clone(),
            curve_kind: n.curve_kind,
            pack_call,
            text: n.text.clone(),
            parenthesized: n.parenthesized,
        })
    }

    /// Copies the subtree at `idx` of `src` unchanged (children shared within
    /// the tree stay shared through `memo`).
    pub(super) fn copy_plain(
        src: &[Node],
        idx: usize,
        memo: &mut BTreeMap<usize, usize>,
        out: &mut Vec<Node>,
    ) -> Option<usize> {
        if let Some(&done) = memo.get(&idx) {
            return Some(done);
        }
        let mut child = |old: usize, out: &mut Vec<Node>| copy_plain(src, old, memo, out);
        let copied = rebuild(&src[idx], &mut child, out)?;
        let new_idx = push(copied, out)?;
        memo.insert(idx, new_idx);
        Some(new_idx)
    }

    /// Copies the subtree at `idx` of `src`, replacing every `val{target}`
    /// outside the first argument of FEEDBACK by `repl` wrapped in
    /// `Op::StoredBoundary`.
    pub(super) fn copy_inlined(
        src: &[Node],
        idx: usize,
        in_feedback: bool,
        target: &str,
        repl: (&[Node], usize),
        out: &mut Vec<Node>,
    ) -> Option<usize> {
        let n = &src[idx];
        if n.op == Op::Named && !in_feedback && n.text == target {
            let mut memo = BTreeMap::new();
            let inner = copy_plain(repl.0, repl.1, &mut memo, out)?;
            let mut boundary = Node::new(Op::StoredBoundary);
            boundary.args = vec![inner];
            return push(boundary, out);
        }
        if n.op == Op::Feedback {
            let first = copy_inlined(src, n.args[0], true, target, repl, out)?;
            let second = copy_inlined(src, n.args[1], in_feedback, target, repl, out)?;
            let mut copied = Node::new(Op::Feedback);
            copied.args = vec![first, second];
            return push(copied, out);
        }
        // RESET clears the slots of the nodes from `index` to its first
        // argument, so the copy starts its range where its subtree starts.
        let range_start = out.len();
        let mut child = |old: usize, out: &mut Vec<Node>| {
            copy_inlined(src, old, in_feedback, target, repl, out)
        };
        let mut copied = rebuild(n, &mut child, out)?;
        if n.op == Op::Reset {
            copied.index = range_start;
        }
        push(copied, out)
    }
}

impl TorqueEquation {
    /// True when this formula has no random draws and no state over time, so
    /// evaluating it again at the same step gives the same result.
    pub fn is_foldable_candidate(&self) -> bool {
        let Some(program) = &self.program else {
            return false;
        };
        !program.nodes.iter().any(|n| {
            n.op.is_stateful()
                || matches!(
                    n.op,
                    Op::Random
                        | Op::Poisson
                        | Op::Binomial
                        | Op::Gamma
                        | Op::SmoothNoise
                        | Op::Feedback
                        | Op::Keep
                        | Op::Time
                        | Op::State
                        | Op::StateTime
                        | Op::StatePrev
                        | Op::StateEntered
                        | Op::Reset
                )
        })
    }

    fn subtree_has_stateful(nodes: &[Node], idx: usize) -> bool {
        let n = &nodes[idx];
        if n.op.has_slot_state() || n.op == Op::Reset {
            return true;
        }
        n.args.iter().any(|&a| Self::subtree_has_stateful(nodes, a))
            || n.interp.iter().any(|&(x, y)| {
                Self::subtree_has_stateful(nodes, x) || Self::subtree_has_stateful(nodes, y)
            })
    }

    /// True when the root is `KEEP(x:'run')` (constant after the first valid step).
    pub fn is_top_level_keep_run(&self) -> bool {
        let Some(program) = &self.program else {
            return false;
        };
        let root = &program.nodes[program.root];
        root.op == Op::Keep
            && matches!(
                root.pack_call.as_deref(),
                Some(PackCallSpec::Keep(KeepMode::Run))
            )
            && root
                .args
                .first()
                .is_none_or(|&x| !Self::subtree_has_stateful(&program.nodes, x))
    }

    /// When the root is `KEEP(x:until=c)` and `c` is a `val{name}` or an `or`
    /// tree of `val{name}` nodes, returns those signal names.
    pub fn top_level_keep_until_signals(&self) -> Option<Vec<String>> {
        let program = self.program.as_ref()?;
        let root = &program.nodes[program.root];
        if root.op != Op::Keep
            || root
                .args
                .first()
                .is_some_and(|&x| Self::subtree_has_stateful(&program.nodes, x))
        {
            return None;
        }
        let Some(PackCallSpec::Keep(KeepMode::Until(cond_idx))) = root.pack_call.as_deref() else {
            return None;
        };
        fn collect_or_named(nodes: &[Node], idx: usize, out: &mut Vec<String>) -> bool {
            let n = &nodes[idx];
            match n.op {
                Op::Named => {
                    out.push(n.text.clone());
                    true
                }
                Op::Or => n.args.iter().all(|&a| collect_or_named(nodes, a, out)),
                _ => false,
            }
        }
        let mut names = Vec::new();
        if collect_or_named(&program.nodes, *cond_idx, &mut names) && !names.is_empty() {
            Some(names)
        } else {
            None
        }
    }

    /// When the root is `FEEDBACK(val{name}:start)`, returns `name`.
    pub fn top_level_feedback_signal(&self) -> Option<&str> {
        let program = self.program.as_ref()?;
        let root = &program.nodes[program.root];
        if root.op != Op::Feedback {
            return None;
        }
        let first = &program.nodes[*root.args.first()?];
        (first.op == Op::Named).then_some(first.text.as_str())
    }

    /// Names read through `val{name}` on paths that are always evaluated:
    /// not inside a branch of `if`, not after the first operand of `and`,
    /// `or` or `COALESCE`, not in LOOKUP entries or its default, not in
    /// FEEDBACK or KEEP, and not in the value argument of HOLD or LATCH.
    pub fn unconditional_pack_reads(&self) -> Vec<String> {
        let Some(program) = &self.program else {
            return Vec::new();
        };
        fn walk(nodes: &[Node], idx: usize, out: &mut Vec<String>) {
            let n = &nodes[idx];
            match n.op {
                Op::Named => out.push(n.text.clone()),
                Op::If | Op::And | Op::Or | Op::Coalesce | Op::Lookup => {
                    if let Some(&first) = n.args.first() {
                        walk(nodes, first, out);
                    }
                }
                Op::Feedback | Op::Keep | Op::State => {}
                Op::Hold | Op::Latch => {
                    if let Some(&cond) = n.args.get(1) {
                        walk(nodes, cond, out);
                    }
                }
                _ => {
                    for &a in &n.args {
                        walk(nodes, a, out);
                    }
                    for &(x, y) in &n.interp {
                        walk(nodes, x, out);
                        walk(nodes, y, out);
                    }
                }
            }
        }
        let mut out = Vec::new();
        walk(&program.nodes, program.root, &mut out);
        out
    }

    /// A copy of this equation in which every `val{target}` outside the first
    /// argument of FEEDBACK is replaced by `replacement`, wrapped so that it
    /// gives what a stored pack signal gives (a finite number, a text, or nothing).
    /// Draw call indices are kept. `None` when either equation did not parse
    /// or the result would be deeper than the parser allows.
    pub fn inline_pack_signal(&self, target: &str, replacement: &Self) -> Option<Self> {
        let (Some(src), Some(repl)) = (&self.program, &replacement.program) else {
            return None;
        };
        let mut nodes = Vec::with_capacity(src.nodes.len() + repl.nodes.len() + 1);
        let root = fold::copy_inlined(
            &src.nodes,
            src.root,
            false,
            target,
            (&repl.nodes, repl.root),
            &mut nodes,
        )?;
        Some(TorqueEquation {
            program: Some(Arc::new(Program {
                has_stateful: nodes
                    .iter()
                    .any(|n| n.op.has_slot_state() || n.op == Op::Reset),
                nodes,
                root,
                ambiguous_power: src.ambiguous_power || repl.ambiguous_power,
            })),
            bytes_needed: self.bytes_needed,
            text: self.text.clone(),
            error: String::new(),
        })
    }
}

impl TorqueEquation {
    /// Signal names referenced via `val{name}` outside `FEEDBACK`'s first argument
    /// (current-step dependencies) and inside `FEEDBACK`'s first argument
    /// (previous-step dependencies).
    pub fn pack_signal_refs(&self) -> (Vec<String>, Vec<String>) {
        let Some(program) = &self.program else {
            return (Vec::new(), Vec::new());
        };
        let mut current = Vec::new();
        let mut feedback = Vec::new();
        fn walk(
            nodes: &[Node],
            idx: usize,
            in_fb: bool,
            current: &mut Vec<String>,
            feedback: &mut Vec<String>,
        ) {
            let n = &nodes[idx];
            if n.op == Op::Named {
                if in_fb {
                    feedback.push(n.text.clone());
                } else {
                    current.push(n.text.clone());
                }
                return;
            }
            if n.op == Op::Feedback {
                walk(nodes, n.args[0], true, current, feedback);
                walk(nodes, n.args[1], in_fb, current, feedback);
                return;
            }
            for &a in &n.args {
                walk(nodes, a, in_fb, current, feedback);
            }
            for &(px, py) in &n.interp {
                walk(nodes, px, in_fb, current, feedback);
                walk(nodes, py, in_fb, current, feedback);
            }
        }
        walk(
            &program.nodes,
            program.root,
            false,
            &mut current,
            &mut feedback,
        );
        (current, feedback)
    }

    pub fn ok(&self) -> bool {
        self.program.is_some()
    }

    /// Why parsing failed, active language. Empty if `ok()`.
    pub fn error(&self) -> &str {
        &self.error
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Number of data bytes the equation reads at most (highest letter + 1).
    pub fn bytes_needed(&self) -> usize {
        self.bytes_needed
    }

    /// Evaluates against the data bytes (A = data[0]). `Err` with a message if
    /// a byte is missing, a division by zero happens or the result is not a
    /// finite number. A text of LOOKUP counts as its input, any other text is
    /// an error.
    pub fn evaluate(&self, data: &[u8]) -> Result<f64, String> {
        self.evaluate_with(data, &NoValues)
    }

    /// [`Self::evaluate`], with the other values that `BARO()`, `val{Name}`
    /// and `[pid]` refer to.
    pub fn evaluate_with(&self, data: &[u8], values: &dyn EquationValues) -> Result<f64, String> {
        only_number(self.value(data, values, None, 0, 0.0))
    }

    /// [`Self::evaluate`], with persistent cross-round state and a caller-supplied
    /// timestamp in seconds (for deterministic tests).
    pub fn evaluate_at(
        &self,
        data: &[u8],
        state: &mut EquationState,
        pid_key: i32,
        now_secs: f64,
    ) -> Result<f64, String> {
        only_number(self.value(data, &NoValues, Some(state), pid_key, now_secs))
    }

    /// The number or text the equation gives, or why it gives none. With
    /// `state` the functions over time go on from the rounds before, at
    /// `now_secs`.
    pub fn value(
        &self,
        data: &[u8],
        values: &dyn EquationValues,
        state: Option<&mut EquationState>,
        pid_key: i32,
        now_secs: f64,
    ) -> Result<EquationValue, EquationFault> {
        self.evaluate_with_tables(data, values, state, pid_key, now_secs, &NO_TABLES)
    }

    /// [`Self::value`], with the named tables of the car for
    /// `INTERP(expr:'name')`.
    pub fn value_with_tables(
        &self,
        data: &[u8],
        values: &dyn EquationValues,
        state: Option<&mut EquationState>,
        pid_key: i32,
        now_secs: f64,
        tables: &LookupTables,
    ) -> Result<EquationValue, EquationFault> {
        self.evaluate_with_tables(data, values, state, pid_key, now_secs, &tables.tables)
    }

    /// Evaluate a pack formula with its deterministic draw context and named curves.
    pub fn value_for_pack(
        &self,
        values: &dyn EquationValues,
        state: Option<&mut EquationState>,
        pid_key: i32,
        now_secs: f64,
        tables: &LookupTables,
        pack: PackEvalContext,
    ) -> Result<EquationValue, EquationFault> {
        begin_pack_cost_watch();
        let result = self.evaluate_with_clock(
            &[],
            values,
            state,
            pid_key,
            now_secs,
            &tables.tables,
            pack,
            true,
        );
        end_pack_cost_watch();
        result
    }

    fn evaluate_with_tables(
        &self,
        data: &[u8],
        values: &dyn EquationValues,
        state: Option<&mut EquationState>,
        pid_key: i32,
        now_secs: f64,
        tables: &BTreeMap<String, PreparedTable>,
    ) -> Result<EquationValue, EquationFault> {
        self.evaluate_with_tables_and_pack(
            data,
            values,
            state,
            pid_key,
            now_secs,
            tables,
            PackEvalContext::default(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn evaluate_with_tables_and_pack(
        &self,
        data: &[u8],
        values: &dyn EquationValues,
        state: Option<&mut EquationState>,
        pid_key: i32,
        now_secs: f64,
        tables: &BTreeMap<String, PreparedTable>,
        pack: PackEvalContext,
    ) -> Result<EquationValue, EquationFault> {
        self.evaluate_with_clock(data, values, state, pid_key, now_secs, tables, pack, false)
    }

    #[allow(clippy::too_many_arguments)]
    fn evaluate_with_clock(
        &self,
        data: &[u8],
        values: &dyn EquationValues,
        state: Option<&mut EquationState>,
        pid_key: i32,
        now_secs: f64,
        tables: &BTreeMap<String, PreparedTable>,
        pack: PackEvalContext,
        simulation_time: bool,
    ) -> Result<EquationValue, EquationFault> {
        let Some(program) = &self.program else {
            return Err(EquationFault::Invalid(self.error.clone()));
        };
        let mut ev = Evaluator {
            program,
            data,
            values,
            state,
            pid_key,
            now_secs,
            simulation_time,
            tables,
            pack,
            in_feedback: false,
            memo: if program.has_stateful {
                vec![None; program.nodes.len()]
            } else {
                Vec::new()
            },
        };
        if program.has_stateful {
            ev.advance_stateful(program.root);
        }
        let result = ev.eval(program.root)?;
        if result.number().is_some_and(|n| !n.is_finite()) {
            return Err(not_finite());
        }
        Ok(result)
    }

    fn uses(&self, wanted: impl Fn(Op) -> bool) -> bool {
        self.program
            .as_ref()
            .is_some_and(|p| p.nodes.iter().any(|n| wanted(n.op)))
    }

    /// Whether the equation says what to do without a value (`COALESCE`,
    /// `HAS`): then it is worked out also when the car did not answer.
    pub fn catches_missing(&self) -> bool {
        self.uses(|op| matches!(op, Op::Coalesce | Op::Has))
    }

    /// Whether the equation uses any stateful over-time function.
    pub fn uses_state(&self) -> bool {
        self.uses(Op::is_stateful)
    }

    /// Whether the equation uses `BARO()`.
    pub fn uses_baro(&self) -> bool {
        self.uses(|op| op == Op::Baro)
    }

    /// Whether the equation uses `INPUT()`.
    pub fn uses_input(&self) -> bool {
        self.uses(|op| op == Op::Input)
    }

    /// Whether the equation uses `TIME()`.
    pub fn uses_time(&self) -> bool {
        self.uses(|op| op == Op::Time)
    }

    /// Whether a pack chain stage needs storage between simulation steps.
    pub fn uses_chain_state(&self) -> bool {
        self.uses(Op::has_slot_state)
    }

    /// Whether a stage starts with a random value kept for the whole run.
    pub fn uses_run_keep(&self) -> bool {
        self.program.as_ref().is_some_and(|p| {
            p.nodes.iter().any(|n| {
                matches!(
                    n.pack_call.as_deref(),
                    Some(PackCallSpec::Keep(KeepMode::Run))
                )
            })
        })
    }

    /// Whether the equation uses any random-draw function.
    pub fn uses_random(&self) -> bool {
        self.uses(|op| {
            matches!(
                op,
                Op::Random | Op::Poisson | Op::Binomial | Op::Gamma | Op::SmoothNoise
            )
        })
    }

    /// Whether the equation refers to other values (`val{...}`, `[pid]`,
    /// `spn{...}`, `car{...}`, `INPUT()`, or `RAW(...)`).
    pub fn uses_references(&self) -> bool {
        self.uses(|op| {
            matches!(
                op,
                Op::Named
                    | Op::PidRef
                    | Op::Car
                    | Op::Input
                    | Op::Spn
                    | Op::RawPid
                    | Op::RawSpn
                    | Op::RawNamed
            )
        })
    }

    /// Parsed `[pid]` references (outside quotes and `RAW(...)`).
    pub fn pid_refs(&self) -> Vec<String> {
        self.node_texts(Op::PidRef)
    }

    /// Parsed `spn{N}` references (outside quotes and `RAW(...)`).
    pub fn spn_refs(&self) -> Vec<u32> {
        self.node_texts(Op::Spn)
            .into_iter()
            .filter_map(|t| t.parse().ok())
            .collect()
    }

    /// Parsed `val{Name}` references (outside quotes and `RAW(...)`).
    pub fn named_refs(&self) -> Vec<String> {
        self.node_texts(Op::Named)
    }

    /// Parsed `RAW(pid)` / `RAW([pid])` references.
    pub fn raw_pid_refs(&self) -> Vec<String> {
        self.node_texts(Op::RawPid)
    }

    /// Parsed `RAW(spn{N})` references.
    pub fn raw_spn_refs(&self) -> Vec<u32> {
        self.node_texts(Op::RawSpn)
            .into_iter()
            .filter_map(|t| t.parse().ok())
            .collect()
    }

    /// Parsed `RAW(val{Name})` references.
    pub fn raw_named_refs(&self) -> Vec<String> {
        self.node_texts(Op::RawNamed)
    }

    /// Whether the result can be a text, judged from the formula alone.
    /// `reference` tells whether a referenced value is a text: its kind is
    /// "pid" for [..] and RAW(012F), "name" for val{...} and RAW(val{Name}).
    pub fn may_give_text(&self, reference: &mut dyn FnMut(&str, &str) -> bool) -> bool {
        let Some(program) = &self.program else {
            return false;
        };
        fn walk(nodes: &[Node], idx: usize, reference: &mut dyn FnMut(&str, &str) -> bool) -> bool {
            let Some(n) = nodes.get(idx) else {
                return false;
            };
            let mut any = |indices: &[usize]| indices.iter().any(|&i| walk(nodes, i, reference));
            match n.op {
                Op::Text | Op::Str | Op::Label | Op::Concat | Op::Lower | Op::Upper => true,
                Op::If => any(n.args.get(1..).unwrap_or(&[])),
                Op::Coalesce => any(&n.args),
                Op::Reset | Op::Hold | Op::Latch | Op::Keep => any(n.args.get(..1).unwrap_or(&[])),
                Op::StoredBoundary => any(&n.args),
                Op::Lookup => {
                    let Some(t) = &n.lookup else {
                        return false;
                    };
                    let mut results: Vec<usize> = t.entries.iter().map(|e| e.value).collect();
                    match t.default {
                        Some(d) => results.push(d),
                        None => results.extend(n.args.first().copied()),
                    }
                    any(&results)
                }
                Op::Named | Op::RawNamed => reference("name", &n.text),
                Op::PidRef | Op::RawPid => reference("pid", &n.text),
                _ => false,
            }
        }
        walk(&program.nodes, program.root, reference)
    }

    fn node_texts(&self, wanted: Op) -> Vec<String> {
        let Some(program) = &self.program else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for node in &program.nodes {
            if node.op == wanted && !out.contains(&node.text) {
                out.push(node.text.clone());
            }
        }
        out
    }

    /// Index of a byte name: "A" -> 0, "Z" -> 25, "AA" -> 26. `None` if it is
    /// not one or two letters.
    pub fn byte_index(name: &str) -> Option<usize> {
        let n = name.to_ascii_uppercase();
        let b = n.as_bytes();
        let letter = |c: u8| c.is_ascii_uppercase();
        match b {
            [a] if letter(*a) => Some(usize::from(a - b'A')),
            [a, c] if letter(*a) && letter(*c) => {
                Some(26 + usize::from(a - b'A') * 26 + usize::from(c - b'A'))
            }
            _ => None,
        }
    }
}

/// A value of the active vehicle as an equation or a tile reads it.
#[derive(Clone, Debug, PartialEq)]
pub enum CarValue {
    Number(f64),
    Text(String),
}

/// The settings of the connected car that equations read with car{Name}
/// and that can be shown as values of their own. They come from the car's
/// record in the garage; a setting that is not stored there has no value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CarSettings {
    /// Tank capacity in litres (tankLitres of the garage car).
    pub tank_litres: Option<f64>,
    /// Fuel of the engine, 1 petrol, 2 diesel (engineFuel).
    pub engine_fuel: Option<f64>,
    /// Engine displacement in litres (displacementLitres).
    pub displacement_litres: Option<f64>,
    /// The other values of the same car, by the name used in car{Name}.
    pub other: std::collections::BTreeMap<String, CarValue>,
}

macro_rules! car_settings {
    ($($variant:ident => $de:literal, $en:literal, $unit:literal;)*) => {
        /// One setting of the car, with the key it is shown under. Keys are
        /// fixed by the order; new settings go at the end.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum CarSetting {
            $($variant,)*
        }

        impl CarSetting {
            pub const ALL: [CarSetting; 20] = [$(CarSetting::$variant,)*];

            /// The name inside car{...}.
            pub fn name(self) -> &'static str {
                match self {
                    $(CarSetting::$variant => stringify!($variant),)*
                }
            }

            pub fn label(self) -> (String, &'static str) {
                match self {
                    $(CarSetting::$variant => (l($de, $en).to_string(), $unit),)*
                }
            }
        }
    };
}

car_settings! {
    TankCapacity => "Tankgröße", "Fuel tank size", "l";
    FuelType => "Kraftstoff", "Fuel", "";
    Displacement => "Hubraum", "Engine size", "l";
    FuelLogConsumption => "Verbrauch laut Tankbuch", "Consumption from the fuel log", "l/100 km";
    TankSizeSource => "Herkunft der Tankgröße", "Source of the fuel tank size", "";
    Name => "Bezeichnung", "Name", "";
    Description => "Beschreibung", "Description", "";
    Note => "Hinweis", "Note", "";
    Model => "Modell", "Model", "";
    BodyStyle => "Karosserie", "Body", "";
    FuelSource => "Quelle des Tankstands", "Fuel level source", "";
    ConnectionProtocol => "Protokoll", "Protocol", "";
    LookupTables => "Nachschlagetabellen", "Lookup tables", "";
    Boards => "Anzeigetafeln", "Boards", "";
    OwnValues => "Auswahl der Werte", "Selection of values", "";
    DedicatedAdapters => "Feste Adapter", "Dedicated adapters", "";
    XrayModel => "Eigenes 3D-Modell", "Own 3D model", "";
    AirFuelRatio => "Luft-Kraftstoff-Verhältnis", "Air-fuel ratio", "";
    FuelDensity => "Kraftstoffdichte", "Fuel density", "kg/l";
    FuelCO2 => "CO2 je Liter", "CO2 per litre", "kg/l";
}

/// Keys of the car settings when they are shown as values. Far above the
/// keys of packs and imported values, which count up from their base.
pub const CAR_KEY_BASE: i32 = 0x7000_0000;

impl CarSetting {
    /// Whether car{name} names a setting, upper and lower case alike.
    pub fn known(name: &str) -> bool {
        Self::from_name(name).is_some()
    }

    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim();
        Self::ALL
            .iter()
            .copied()
            .find(|s| s.name().eq_ignore_ascii_case(name))
    }

    pub fn from_key(key: i32) -> Option<Self> {
        Self::ALL.iter().copied().find(|s| s.key() == key)
    }

    pub fn key(self) -> i32 {
        CAR_KEY_BASE + self as i32
    }

    pub fn value(self, settings: &CarSettings) -> Option<f64> {
        match self.read(settings) {
            Some(CarValue::Number(v)) => Some(v),
            _ => None,
        }
    }

    /// The value of this setting of the active vehicle.
    pub fn read(self, settings: &CarSettings) -> Option<CarValue> {
        let value = match self {
            CarSetting::TankCapacity => settings.tank_litres.map(CarValue::Number),
            CarSetting::FuelType => settings.engine_fuel.map(CarValue::Number),
            CarSetting::Displacement => settings.displacement_litres.map(CarValue::Number),
            CarSetting::AirFuelRatio => match settings.engine_fuel {
                Some(1.0) => Some(CarValue::Number(14.7)),
                Some(2.0) => Some(CarValue::Number(14.5)),
                _ => None,
            },
            CarSetting::FuelDensity => match settings.engine_fuel {
                Some(1.0) => Some(CarValue::Number(0.745)),
                Some(2.0) => Some(CarValue::Number(0.832)),
                _ => None,
            },
            CarSetting::FuelCO2 => match settings.engine_fuel {
                Some(1.0) => Some(CarValue::Number(2.37)),
                Some(2.0) => Some(CarValue::Number(2.65)),
                _ => None,
            },
            _ => settings.other.get(self.name()).cloned(),
        };
        match value {
            Some(CarValue::Number(v)) if !v.is_finite() => None,
            Some(CarValue::Text(t)) if t.is_empty() => None,
            other => other,
        }
    }
}

#[cfg(test)]
mod math_and_curve_tests {
    use super::*;

    fn eval_num(expr: &str) -> Result<f64, EquationFault> {
        let eq = TorqueEquation::new(expr);
        eq.value(&[], &NoValues, None, 0, 0.0)
            .map(|v| v.number().expect("number"))
    }

    #[test]
    fn exp_ln_sqrt_sin_evaluate_and_check_domains() {
        assert!((eval_num("EXP(0)").unwrap() - 1.0).abs() < 1e-12);
        assert!((eval_num("EXP(1)").unwrap() - std::f64::consts::E).abs() < 1e-12);
        assert!(matches!(
            eval_num("EXP(1000)"),
            Err(EquationFault::Invalid(_))
        ));

        assert!((eval_num("LN(1)").unwrap() - 0.0).abs() < 1e-12);
        assert!((eval_num("LN(EXP(2.5))").unwrap() - 2.5).abs() < 1e-12);
        assert!(matches!(eval_num("LN(0)"), Err(EquationFault::Invalid(_))));
        assert!(matches!(eval_num("LN(-1)"), Err(EquationFault::Invalid(_))));

        assert!((eval_num("SQRT(0)").unwrap() - 0.0).abs() < 1e-12);
        assert!((eval_num("SQRT(9)").unwrap() - 3.0).abs() < 1e-12);
        assert!(matches!(
            eval_num("SQRT(-0.1)"),
            Err(EquationFault::Invalid(_))
        ));

        assert!((eval_num("SIN(0)").unwrap() - 0.0).abs() < 1e-12);
        assert!((eval_num("SIN(1.5707963267948966)").unwrap() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn cos_tanh_acos_clamp_evaluate_and_check_domains() {
        assert!((eval_num("COS(0)").unwrap() - 1.0).abs() < 1e-12);
        assert!((eval_num("COS(3.141592653589793)").unwrap() + 1.0).abs() < 1e-12);

        assert!((eval_num("TANH(0)").unwrap() - 0.0).abs() < 1e-12);
        assert!((eval_num("TANH(1)").unwrap() - 1.0_f64.tanh()).abs() < 1e-12);
        assert!((eval_num("TANH(100)").unwrap() - 1.0).abs() < 1e-12);
        assert!((eval_num("TANH(-100)").unwrap() + 1.0).abs() < 1e-12);

        assert!((eval_num("ACOS(1)").unwrap() - 0.0).abs() < 1e-12);
        assert!((eval_num("ACOS(0)").unwrap() - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        assert!((eval_num("ACOS(-1)").unwrap() - std::f64::consts::PI).abs() < 1e-12);
        assert!(matches!(
            eval_num("ACOS(1.0001)"),
            Err(EquationFault::Invalid(_))
        ));
        assert!(matches!(
            eval_num("ACOS(-1.0001)"),
            Err(EquationFault::Invalid(_))
        ));

        assert!((eval_num("CLAMP(5:0:10)").unwrap() - 5.0).abs() < 1e-12);
        assert!((eval_num("CLAMP(-3:0:10)").unwrap() - 0.0).abs() < 1e-12);
        assert!((eval_num("CLAMP(15:0:10)").unwrap() - 10.0).abs() < 1e-12);
        assert!((eval_num("CLAMP(5:7:7)").unwrap() - 7.0).abs() < 1e-12);
        assert!(matches!(
            eval_num("CLAMP(5:10:0)"),
            Err(EquationFault::Invalid(_))
        ));

        let eq = TorqueEquation::new("CLAMP(val{x}:0:10)");
        assert!(matches!(
            eq.value(&[], &NoValues, None, 0, 0.0),
            Err(EquationFault::Missing(_))
        ));
        let eq_acos = TorqueEquation::new("ACOS(val{x})");
        assert!(matches!(
            eq_acos.value(&[], &NoValues, None, 0, 0.0),
            Err(EquationFault::Missing(_))
        ));

        let sn = TorqueEquation::new_for_pack("SMOOTHNOISE(CLAMP(COS(RANDOM()):0:1):10)");
        assert!(sn.ok(), "{}", sn.error());
    }

    #[test]
    fn label_carries_number_and_text_in_arithmetic_comparisons_num_str_and_lookup() {
        let eq = TorqueEquation::new("LABEL(2:'OK')");
        assert!(eq.ok(), "{}", eq.error());
        let v = eq.value(&[], &NoValues, None, 0, 0.0).unwrap();
        assert_eq!(
            v,
            EquationValue::Text {
                text: "OK".to_string(),
                number: Some(2.0),
                from_label: true,
            }
        );

        // Arithmetic and number comparisons use the carried number.
        assert!((eval_num("LABEL(2:'OK') + 3").unwrap() - 5.0).abs() < 1e-12);
        assert_eq!(eval_num("LABEL(2:'OK') gt 1").unwrap(), 1.0);
        assert_eq!(eval_num("1 lt LABEL(2:'OK')").unwrap(), 1.0);
        assert_eq!(eval_num("LABEL(2:'OK') eq 2").unwrap(), 1.0);
        assert_eq!(eval_num("LABEL(2:'OK') eq 'OK'").unwrap(), 1.0);

        // NUM returns the carried number; STR returns the text.
        assert_eq!(eval_num("NUM(LABEL(2.5:'OK'))").unwrap(), 2.5);
        assert_eq!(eval_num("NUM('42.5')").unwrap(), 42.5);
        let s = TorqueEquation::new("STR(LABEL(2.5:'OK'))")
            .value(&[], &NoValues, None, 0, 0.0)
            .unwrap();
        assert_eq!(s, EquationValue::text("OK".to_string()));

        // Plain text still cannot be compared with a number.
        assert!(matches!(
            eval_num("'OK' gt 1"),
            Err(EquationFault::Invalid(_))
        ));

        // Inside LOOKUP: LABEL sets its own number, while plain text keeps input.
        let lk = TorqueEquation::new("LOOKUP(A:'OTHER':1=LABEL(10:'ONE'):2='TWO')");
        assert!(lk.ok(), "{}", lk.error());
        assert_eq!(
            lk.value(&[1], &NoValues, None, 0, 0.0).unwrap(),
            EquationValue::Text {
                text: "ONE".to_string(),
                number: Some(10.0),
                from_label: true,
            }
        );
        assert_eq!(
            lk.value(&[2], &NoValues, None, 0, 0.0).unwrap(),
            EquationValue::Text {
                text: "TWO".to_string(),
                number: Some(2.0),
                from_label: false,
            }
        );
        assert_eq!(
            lk.value(&[9], &NoValues, None, 0, 0.0).unwrap(),
            EquationValue::Text {
                text: "OTHER".to_string(),
                number: Some(9.0),
                from_label: false,
            }
        );

        // Missing input gives Missing.
        let eq_miss = TorqueEquation::new("LABEL(val{x}:'OK')");
        assert!(matches!(
            eq_miss.value(&[], &NoValues, None, 0, 0.0),
            Err(EquationFault::Missing(_))
        ));
    }

    #[test]
    fn num_of_a_quoted_lookup_reads_the_text_and_num_of_a_label_gives_its_number() {
        let value = |expr: &str, data: &[u8]| {
            let eq = TorqueEquation::new(expr);
            assert!(eq.ok(), "{expr}: {}", eq.error());
            eq.value(data, &NoValues, None, 0, 0.0)
        };
        assert_eq!(
            value("NUM(LOOKUP(A::1='10':2='20'))", &[1]),
            Ok(EquationValue::Number(10.0))
        );
        assert_eq!(
            value("NUM(LOOKUP(A::1='10':2='20'))", &[2]),
            Ok(EquationValue::Number(20.0))
        );
        assert_eq!(
            value("NUM(LOOKUP(A:'30':1='10'))", &[9]),
            Ok(EquationValue::Number(30.0))
        );
        assert!(matches!(
            value("NUM(LOOKUP(A::1='ONE'))", &[1]),
            Err(EquationFault::Invalid(_))
        ));
        assert_eq!(
            value("NUM(LOOKUP(A::1=LABEL(1:'10')))", &[1]),
            Ok(EquationValue::Number(1.0))
        );
        assert_eq!(
            value("NUM(LOOKUP(A:LABEL(3:'30'):1='10'))", &[9]),
            Ok(EquationValue::Number(3.0))
        );
        // A quoted entry carries its own input, also when that input is a LABEL.
        assert_eq!(
            value("NUM(LOOKUP(LABEL(1:'x')::1='10'))", &[]),
            Ok(EquationValue::Number(10.0))
        );
        // Arithmetic still uses the input of a quoted LOOKUP, as Torque does.
        assert_eq!(
            value("LOOKUP(A::1='10':2='20') + 1", &[1]),
            Ok(EquationValue::Number(2.0))
        );
        assert_eq!(
            value("LOOKUP(A::1=LABEL(5:'10')) + 1", &[1]),
            Ok(EquationValue::Number(6.0))
        );
    }

    #[test]
    fn only_a_label_can_be_compared_with_a_number() {
        let value = |expr: &str| {
            let eq = TorqueEquation::new(expr);
            assert!(eq.ok(), "{expr}: {}", eq.error());
            eq.value(&[1], &NoValues, None, 0, 0.0)
        };
        for op in ["eq", "ne", "lt", "le", "gt", "ge"] {
            for side in [
                format!("LOOKUP(A::1='10':2='20') {op} 1"),
                format!("1 {op} LOOKUP(A::1='10':2='20')"),
                format!("LOOKUP(A:'10':2='20') {op} 1"),
            ] {
                match value(&side) {
                    Err(EquationFault::Invalid(why)) => assert!(
                        why.contains("cannot be compared") || why.contains("nicht vergleichen"),
                        "{side}: {why}"
                    ),
                    other => panic!("{side}: {other:?}"),
                }
            }
        }
        assert_eq!(
            value("LOOKUP(A::1='10':2='20') eq '10'"),
            Ok(EquationValue::Number(1.0))
        );
        assert_eq!(
            value("LOOKUP(A::1=LABEL(1:'10')) eq 1"),
            Ok(EquationValue::Number(1.0))
        );
        assert_eq!(
            value("1 eq LOOKUP(A::1=LABEL(1:'10'))"),
            Ok(EquationValue::Number(1.0))
        );
        assert_eq!(value("LABEL(5:'10') gt 1"), Ok(EquationValue::Number(1.0)));
    }

    #[test]
    fn saved_text_keeps_whether_its_number_comes_from_a_label() {
        for (source, expected_num) in [
            ("LOOKUP(A::1='10')", 10.0),
            ("LOOKUP(A::1=LABEL(1:'10'))", 1.0),
        ] {
            let num = TorqueEquation::new(&format!("NUM(HOLD({source}:B))"));
            assert!(num.ok(), "{}", num.error());
            let mut state = EquationState::new();
            assert_eq!(
                num.value(&[1, 0], &NoValues, Some(&mut state), 1, 0.0),
                Ok(EquationValue::Number(expected_num))
            );
            let saved = state.save(1, 0.0).unwrap();
            let mut restored = EquationState::new();
            assert!(restored.restore(1, &saved, 0.0, 0.0), "{saved}");
            assert_eq!(
                num.value(&[2, 1], &NoValues, Some(&mut restored), 1, 0.0),
                Ok(EquationValue::Number(expected_num))
            );
        }

        // Saved text from before LABEL has no marker and is read as before.
        let num = TorqueEquation::new("NUM(HOLD(LOOKUP(A::1='10'):B))");
        let mut state = EquationState::new();
        num.value(&[1, 0], &NoValues, Some(&mut state), 1, 0.0)
            .unwrap();
        let saved = state.save(1, 0.0).unwrap();
        let node = saved.split(' ').next().unwrap();
        let mut legacy = EquationState::new();
        assert!(legacy.restore(1, &format!("{node} L x3130 1"), 0.0, 0.0));
        assert_eq!(
            num.value(&[2, 1], &NoValues, Some(&mut legacy), 1, 0.0),
            Ok(EquationValue::Number(10.0))
        );
    }

    #[test]
    fn ambiguous_power_precedence_warns_without_changing_torque_eval() {
        // Torque precedence is preserved.
        assert!((eval_num("2 * 3^2").unwrap() - 36.0).abs() < 1e-12);
        assert!((eval_num("1 - 3^2").unwrap() - 4.0).abs() < 1e-12);
        assert!((eval_num("-2^2").unwrap() - 4.0).abs() < 1e-12);

        for expr in [
            "1 - A^2",
            "2 * 3^2",
            "A / B^2",
            "A^2 + 1",
            "A^2 - 1",
            "A^2 * 3",
            "A^2 / 2",
            "-A^2",
            "A^-2",
            "(A + B) * C^2",
        ] {
            let eq = TorqueEquation::new(expr);
            assert!(eq.ok(), "{expr}: {}", eq.error());
            assert!(eq.has_ambiguous_power(), "expected warning for {expr}");
        }

        for expr in [
            "A^2",
            "(1 - A)^2",
            "1 - (A^2)",
            "(2 * 3)^2",
            "2 * (3^2)",
            "(-A)^2",
            "A^(-2)",
            "A^(2 + 1)",
            "2^3^2",
            "EXP(A^2)",
        ] {
            let eq = TorqueEquation::new(expr);
            assert!(eq.ok(), "{expr}: {}", eq.error());
            assert!(!eq.has_ambiguous_power(), "unexpected warning for {expr}");
        }
    }

    #[test]
    fn interp_inline_step_and_linear_markers() {
        let step_eq = TorqueEquation::new("INTERP(A:'step':0=10:10=20:20=30)");
        let at = |byte: u8| {
            step_eq
                .value(&[byte], &NoValues, None, 0, 0.0)
                .unwrap()
                .number()
                .unwrap()
        };
        assert_eq!(at(0), 10.0);
        assert_eq!(at(5), 10.0);
        // Interior point returns previous point's y, matching pack curve step semantics.
        assert_eq!(at(10), 10.0);
        assert_eq!(at(11), 20.0);
        assert_eq!(at(20), 30.0);
        assert_eq!(at(30), 30.0);

        let lin_eq = TorqueEquation::new("INTERP(A:'linear':0=10:10=20)");
        assert_eq!(
            lin_eq
                .value(&[5], &NoValues, None, 0, 0.0)
                .unwrap()
                .number(),
            Some(15.0)
        );

        assert!(
            !TorqueEquation::new("INTERP(A:'cubic':0=0:1=1)")
                .error()
                .is_empty()
        );
    }

    #[test]
    fn named_table_can_be_named_step_and_carries_curve_kind() {
        let mut tables = LookupTables::new();
        tables.insert_with_kind(
            "step".to_string(),
            vec![[0.0, 1.0], [10.0, 2.0], [20.0, 3.0]],
            CurveKind::Step,
        );
        let eq = TorqueEquation::new("INTERP(A:'step')");
        assert_eq!(
            eq.value_with_tables(&[5], &NoValues, None, 0, 0.0, &tables)
                .unwrap()
                .number(),
            Some(1.0)
        );
        assert_eq!(
            eq.value_with_tables(&[15], &NoValues, None, 0, 0.0, &tables)
                .unwrap()
                .number(),
            Some(2.0)
        );
        assert_eq!(
            eq.value_with_tables(&[25], &NoValues, None, 0, 0.0, &tables)
                .unwrap()
                .number(),
            Some(3.0)
        );
    }
}

#[cfg(test)]
mod start_value_lint_tests {
    use super::*;

    #[test]
    fn functions_waiting_for_data_do_not_need_a_start_value() {
        for text in [
            "HOLD(val{x}:1)",
            "LATCH(val{x}:0)",
            "STATEPREV(val{x})",
            "RDLY(1:val{x})",
            "TDLY(1:val{x})",
            "if val{x} then HOLD(val{x}:1) else LATCH(val{x}:0)",
        ] {
            let eq = TorqueEquation::new_for_pack(text);
            assert!(eq.ok(), "{text}: {}", eq.error());
            assert!(eq.missing_start_value_functions().is_empty(), "{text}");
        }
    }

    #[test]
    fn functions_that_require_a_start_value_are_reported_without_it() {
        for (text, missing, op, name) in [
            (
                "FEEDBACK(val{x}:0)",
                "FEEDBACK(val{x})",
                Op::Feedback,
                "FEEDBACK",
            ),
            ("STATE(0:val{x}=1)", "STATE()", Op::State, "STATE"),
        ] {
            assert!(!TorqueEquation::new_for_pack(missing).ok(), "{missing}");
            let mut eq = TorqueEquation::new_for_pack(text);
            assert!(eq.ok(), "{text}: {}", eq.error());
            assert!(eq.missing_start_value_functions().is_empty(), "{text}");
            let program = Arc::get_mut(eq.program.as_mut().unwrap()).unwrap();
            let n = program.nodes.iter_mut().find(|n| n.op == op).unwrap();
            match op {
                Op::Feedback => {
                    n.args.pop();
                }
                _ => n.args.clear(),
            }
            assert_eq!(eq.missing_start_value_functions(), vec![name], "{text}");
        }
    }

    #[test]
    fn required_start_is_checked_inside_every_branch() {
        for text in [
            "COALESCE(FEEDBACK(val{x}:0):1)",
            "HAS(FEEDBACK(val{x}:0))",
            "if val{x} then 1 else FEEDBACK(val{x}:0)",
            "KEEP(val{x}:until=FEEDBACK(val{x}:0))",
        ] {
            let mut eq = TorqueEquation::new_for_pack(text);
            assert!(eq.ok(), "{text}: {}", eq.error());
            let program = Arc::get_mut(eq.program.as_mut().unwrap()).unwrap();
            let n = program
                .nodes
                .iter_mut()
                .find(|n| n.op == Op::Feedback)
                .unwrap();
            n.args.pop();
            assert_eq!(
                eq.missing_start_value_functions(),
                vec!["FEEDBACK"],
                "{text}"
            );
        }
    }
}

#[cfg(test)]
mod pack_function_tests {
    use super::*;

    struct MapValues {
        cur: BTreeMap<String, EquationValue>,
        prev: BTreeMap<String, EquationValue>,
    }

    impl EquationValues for MapValues {
        fn baro_psi(&self) -> Option<f64> {
            None
        }
        fn named(&self, name: &str) -> Option<EquationValue> {
            self.cur.get(name).cloned()
        }
        fn previous_named(&self, name: &str) -> Option<EquationValue> {
            self.prev.get(name).cloned()
        }
        fn by_pid(&self, _pid: &str) -> Option<EquationValue> {
            None
        }
        fn knows(&self, name: &str) -> bool {
            self.cur.contains_key(name) || self.prev.contains_key(name)
        }
    }

    #[test]
    fn pack_only_functions_rejected_in_own_value_mode() {
        for expr in [
            "RANDOM()",
            "KEEP(1:5)",
            "SMOOTHNOISE(RANDOM():1)",
            "FEEDBACK(1:0)",
            "STATE(0:1=1)",
            "STATETIME(val{a})",
            "STATEPREV(val{a})",
            "STATEENTERED(val{a})",
            "STATEENTERED(val{a}:1)",
        ] {
            assert!(
                !TorqueEquation::new(expr).ok(),
                "{expr} should fail in own-value mode"
            );
            assert!(
                TorqueEquation::new_for_pack(expr).ok(),
                "{expr} should parse in pack mode: {}",
                TorqueEquation::new_for_pack(expr).error()
            );
        }
    }

    #[test]
    fn random_inline_and_named_curves_and_limits() {
        let mut tables = LookupTables::new();
        tables.insert_with_kind(
            "fault_kind".to_string(),
            vec![[0.0, 1.0], [0.7, 2.0], [0.9, 3.0]],
            CurveKind::Step,
        );
        let eq_named = TorqueEquation::new_for_pack("RANDOM(curve='fault_kind':limits=2~3)");
        assert!(eq_named.ok(), "{}", eq_named.error());
        for c in 0..200 {
            let v = eq_named
                .value_for_pack(
                    &NoValues,
                    None,
                    1,
                    0.0,
                    &tables,
                    PackEvalContext {
                        stream_seed: 42,
                        counter: c,
                    },
                )
                .unwrap()
                .number()
                .unwrap();
            assert!(v == 2.0 || v == 3.0, "unexpected {v}");
        }

        let eq_inline = TorqueEquation::new_for_pack(
            "RANDOM('uniform':curve=('step':0=0:0.7=1:0.9=2):limits=1~2)",
        );
        assert!(eq_inline.ok(), "{}", eq_inline.error());
        let v = eq_inline
            .value_for_pack(
                &NoValues,
                None,
                1,
                0.0,
                &tables,
                PackEvalContext {
                    stream_seed: 42,
                    counter: 7,
                },
            )
            .unwrap()
            .number()
            .unwrap();
        assert!(v == 1.0 || v == 2.0);
    }

    #[test]
    fn constant_bad_limits_and_periods_fail_parse() {
        assert!(!TorqueEquation::new_for_pack("RANDOM(limits=2~1)").ok());
        assert!(!TorqueEquation::new_for_pack("KEEP(RANDOM():0)").ok());
        assert!(!TorqueEquation::new_for_pack("KEEP(RANDOM():-1)").ok());
        assert!(!TorqueEquation::new_for_pack("SMOOTHNOISE(RANDOM():0)").ok());
        let eq = TorqueEquation::new_for_pack("RANDOM(curve='c1') + INTERP(0.5:'c2')");
        assert!(eq.ok(), "{}", eq.error());
        assert_eq!(
            eq.referenced_curves(),
            vec!["c1".to_string(), "c2".to_string()]
        );
    }

    fn eval_pack(
        eq: &TorqueEquation,
        state: &mut EquationState,
        values: &MapValues,
        now: f64,
    ) -> f64 {
        eq.value_for_pack(
            values,
            Some(state),
            7,
            now,
            &LookupTables::new(),
            PackEvalContext {
                stream_seed: 1,
                counter: 0,
            },
        )
        .unwrap()
        .number()
        .unwrap()
    }

    fn vals(pairs: &[(&str, f64)]) -> MapValues {
        MapValues {
            cur: pairs
                .iter()
                .map(|(k, v)| ((*k).to_string(), EquationValue::Number(*v)))
                .collect(),
            prev: BTreeMap::new(),
        }
    }

    #[test]
    fn stateful_functions_do_not_advance_in_untaken_if_branches() {
        // KEEP inside an untaken if branch does not advance. Both sides of and/or still advance.
        for (expr, take_off, take_on) in [
            (
                "if val{take} then KEEP(val{x}:until=val{c}) else 0",
                0.0,
                1.0,
            ),
            ("val{take} and KEEP(val{x}:until=val{c})", 0.0, 1.0),
            ("val{take} or KEEP(val{x}:until=val{c})", 1.0, 0.0),
        ] {
            let eq = TorqueEquation::new_for_pack(expr);
            assert!(eq.ok(), "{expr}: {}", eq.error());
            let mut state = EquationState::new();
            let _ = eval_pack(
                &eq,
                &mut state,
                &vals(&[("take", take_on), ("x", 10.0), ("c", 1.0)]),
                0.0,
            );
            // Untaken branch: c falls to 0, KEEP still advances and sees the fall.
            let _ = eval_pack(
                &eq,
                &mut state,
                &vals(&[("take", take_off), ("x", 20.0), ("c", 0.0)]),
                0.1,
            );
            // Taken branch: c rises to 1, KEEP sees the rising edge and captures 30.
            let got = eval_pack(
                &eq,
                &mut state,
                &vals(&[("take", take_on), ("x", 30.0), ("c", 1.0)]),
                0.2,
            );
            if expr.starts_with("if") {
                assert_eq!(
                    got, 10.0,
                    "{expr} should not advance KEEP while the branch is untaken"
                );
            } else {
                assert_eq!(got, 1.0, "{expr} should evaluate cleanly");
            }
        }

        // TOT inside an untaken if branch does not advance.
        let eq_tot = TorqueEquation::new_for_pack("if val{show} then TOT(0:1) else 0");
        let mut st_tot = EquationState::new();
        assert_eq!(
            eval_pack(&eq_tot, &mut st_tot, &vals(&[("show", 0.0)]), 0.0),
            0.0
        );
        assert_eq!(
            eval_pack(&eq_tot, &mut st_tot, &vals(&[("show", 0.0)]), 1.0),
            0.0
        );
        assert_eq!(
            eval_pack(&eq_tot, &mut st_tot, &vals(&[("show", 1.0)]), 2.0),
            0.0
        );

        // Error in an untaken branch (even inside a stateful node) is ignored.
        let eq_err =
            TorqueEquation::new_for_pack("if val{show} then KEEP(1 / 0:until=val{c}) else 42");
        let mut st_err = EquationState::new();
        assert_eq!(
            eval_pack(
                &eq_err,
                &mut st_err,
                &vals(&[("show", 0.0), ("c", 0.0)]),
                0.0
            ),
            42.0
        );
        assert!(matches!(
            eval_pack_res(
                &eq_err,
                &vals(&[("show", 1.0), ("c", 0.0)]),
                &mut st_err,
                0.1,
                1
            ),
            Err(EquationFault::Invalid(_))
        ));

        // RESET inside an untaken branch does not reset.
        let eq_rst =
            TorqueEquation::new_for_pack("if val{show} then RESET(TOT(0:1):val{rst}) else 0");
        let mut st_rst = EquationState::new();
        assert_eq!(
            eval_pack(
                &eq_rst,
                &mut st_rst,
                &vals(&[("show", 1.0), ("rst", 0.0)]),
                0.0
            ),
            0.0
        );
        assert_eq!(
            eval_pack(
                &eq_rst,
                &mut st_rst,
                &vals(&[("show", 1.0), ("rst", 0.0)]),
                1.0
            ),
            1.0
        );
        assert_eq!(
            eval_pack(
                &eq_rst,
                &mut st_rst,
                &vals(&[("show", 0.0), ("rst", 1.0)]),
                2.0
            ),
            0.0
        );
        assert_eq!(
            eval_pack(
                &eq_rst,
                &mut st_rst,
                &vals(&[("show", 1.0), ("rst", 0.0)]),
                3.0
            ),
            3.0
        );
    }

    #[test]
    fn untaken_branches_do_not_collect_and_conditions_evaluate_both_sides() {
        let eq = TorqueEquation::new("if val{drive} then RAVG(val{rate}) else 0");
        assert!(eq.ok(), "{}", eq.error());
        let mut state = EquationState::new();
        for _ in 0..60 {
            let _ = eq.value(
                &[],
                &vals(&[("drive", 0.0), ("rate", 0.8)]),
                Some(&mut state),
                1,
                0.0,
            );
        }
        let mut got = 0.0;
        for _ in 0..60 {
            got = eq
                .value(
                    &[],
                    &vals(&[("drive", 1.0), ("rate", 5.0)]),
                    Some(&mut state),
                    1,
                    0.0,
                )
                .unwrap()
                .number()
                .unwrap();
        }
        assert!((got - 5.0).abs() < 1e-9, "RAVG {got}");

        let left = TorqueEquation::new_for_pack("val{y} and RAVG(val{x})");
        let right = TorqueEquation::new_for_pack("RAVG(val{x}) and val{y}");
        let mut a = EquationState::new();
        let mut b = EquationState::new();
        for (y, x) in [(0.0, 1.0), (0.0, 3.0), (1.0, 5.0)] {
            let va = eval_pack(&left, &mut a, &vals(&[("y", y), ("x", x)]), 0.0);
            let vb = eval_pack(&right, &mut b, &vals(&[("y", y), ("x", x)]), 0.0);
            assert_eq!(va, vb, "and order changed the result");
        }
        let mut restored = a.clone();
        let va = eval_pack(&left, &mut a, &vals(&[("y", 1.0), ("x", 7.0)]), 0.1);
        let vb = eval_pack(&left, &mut restored, &vals(&[("y", 1.0), ("x", 7.0)]), 0.1);
        assert_eq!(va, vb);
    }

    #[test]
    fn keep_interval_run_and_until_modes() {
        let tables = LookupTables::new();
        let mut state = EquationState::new();
        let eq_int = TorqueEquation::new_for_pack("KEEP(RANDOM():2)");
        let v0 = eq_int
            .value_for_pack(
                &NoValues,
                Some(&mut state),
                1,
                0.0,
                &tables,
                PackEvalContext {
                    stream_seed: 9,
                    counter: 0,
                },
            )
            .unwrap()
            .number()
            .unwrap();
        let v1 = eq_int
            .value_for_pack(
                &NoValues,
                Some(&mut state),
                1,
                1.5,
                &tables,
                PackEvalContext {
                    stream_seed: 9,
                    counter: 15,
                },
            )
            .unwrap()
            .number()
            .unwrap();
        let v2 = eq_int
            .value_for_pack(
                &NoValues,
                Some(&mut state),
                1,
                2.1,
                &tables,
                PackEvalContext {
                    stream_seed: 9,
                    counter: 21,
                },
            )
            .unwrap()
            .number()
            .unwrap();
        assert_eq!(v0, v1);
        assert_ne!(v0, v2);

        let eq_run = TorqueEquation::new_for_pack("KEEP(RANDOM():'run')");
        let r0 = eq_run
            .value_for_pack(
                &NoValues,
                Some(&mut state),
                2,
                0.0,
                &tables,
                PackEvalContext {
                    stream_seed: 9,
                    counter: 0,
                },
            )
            .unwrap()
            .number()
            .unwrap();
        let r1 = eq_run
            .value_for_pack(
                &NoValues,
                Some(&mut state),
                2,
                100.0,
                &tables,
                PackEvalContext {
                    stream_seed: 9,
                    counter: 999,
                },
            )
            .unwrap()
            .number()
            .unwrap();
        assert_eq!(r0, r1);
    }

    #[test]
    fn smoothnoise_interpolates_and_rejects_signal_refs() {
        assert!(!TorqueEquation::new_for_pack("SMOOTHNOISE(val{rpm}:2)").ok());
        let eq = TorqueEquation::new_for_pack("SMOOTHNOISE(RANDOM():2)");
        assert!(eq.ok(), "{}", eq.error());
        let tables = LookupTables::new();
        let ctx = PackEvalContext {
            stream_seed: 11,
            counter: 999, // ignored by SMOOTHNOISE
        };
        let v0 = eq
            .value_for_pack(&NoValues, None, 1, 0.0, &tables, ctx)
            .unwrap()
            .number()
            .unwrap();
        let v_mid = eq
            .value_for_pack(&NoValues, None, 1, 1.0, &tables, ctx)
            .unwrap()
            .number()
            .unwrap();
        let v1 = eq
            .value_for_pack(&NoValues, None, 1, 2.0, &tables, ctx)
            .unwrap()
            .number()
            .unwrap();
        assert!((v_mid - 0.5 * (v0 + v1)).abs() < 1e-12);
    }

    #[test]
    fn feedback_starts_at_start_keeps_across_gap_and_resets() {
        let eq = TorqueEquation::new_for_pack("RESET(FEEDBACK(val{s}:10):val{rst})");
        assert!(eq.ok(), "{}", eq.error());
        let (cur_refs, fb_refs) = eq.pack_signal_refs();
        assert_eq!(cur_refs, vec!["rst".to_string()]);
        assert_eq!(fb_refs, vec!["s".to_string()]);

        let tables = LookupTables::new();
        let mut state = EquationState::new();
        let ctx = PackEvalContext::default();

        // Step 0: returns start (10)
        let mut mv = MapValues {
            cur: BTreeMap::from([("rst".to_string(), EquationValue::Number(0.0))]),
            prev: BTreeMap::new(),
        };
        let v0 = eq
            .value_for_pack(&mv, Some(&mut state), 1, 0.0, &tables, ctx)
            .unwrap()
            .number()
            .unwrap();
        assert_eq!(v0, 10.0);

        // Step 1: prev s = 15 -> returns 15
        mv.prev.insert("s".to_string(), EquationValue::Number(15.0));
        let v1 = eq
            .value_for_pack(&mv, Some(&mut state), 1, 0.1, &tables, ctx)
            .unwrap()
            .number()
            .unwrap();
        assert_eq!(v1, 15.0);

        // Step 2: gap (prev s missing) -> keeps last valid (15)
        mv.prev.remove("s");
        let v2 = eq
            .value_for_pack(&mv, Some(&mut state), 1, 0.2, &tables, ctx)
            .unwrap()
            .number()
            .unwrap();
        assert_eq!(v2, 15.0);

        // Step 3: RESET triggered -> back to start (10)
        mv.cur.insert("rst".to_string(), EquationValue::Number(1.0));
        let v3 = eq
            .value_for_pack(&mv, Some(&mut state), 1, 0.3, &tables, ctx)
            .unwrap()
            .number()
            .unwrap();
        assert_eq!(v3, 10.0);
    }

    #[test]
    fn poisson_binomial_gamma_pack_only_and_evaluate() {
        for expr in ["POISSON(2)", "BINOMIAL(5:0.5)", "GAMMA(2:1)"] {
            assert!(!TorqueEquation::new(expr).ok());
            assert!(TorqueEquation::new_for_pack(expr).ok());
        }
        assert!(!TorqueEquation::new_for_pack("POISSON(-1)").ok());
        assert!(!TorqueEquation::new_for_pack("BINOMIAL(2.5:0.5)").ok());
        assert!(!TorqueEquation::new_for_pack("GAMMA(0:1)").ok());

        let tables = LookupTables::new();
        let ctx = PackEvalContext {
            stream_seed: 100,
            counter: 5,
        };
        let pv = TorqueEquation::new_for_pack("POISSON(3:limits=1~5)")
            .value_for_pack(&NoValues, None, 1, 0.0, &tables, ctx)
            .unwrap()
            .number()
            .unwrap();
        assert!((1.0..=5.0).contains(&pv) && pv.fract() == 0.0);

        let bv = TorqueEquation::new_for_pack("BINOMIAL(10:0.4:limits=2~6)")
            .value_for_pack(&NoValues, None, 1, 0.0, &tables, ctx)
            .unwrap()
            .number()
            .unwrap();
        assert!((2.0..=6.0).contains(&bv) && bv.fract() == 0.0);

        let gv = TorqueEquation::new_for_pack("GAMMA(2:1.5:limits=1~4)")
            .value_for_pack(&NoValues, None, 1, 0.0, &tables, ctx)
            .unwrap()
            .number()
            .unwrap();
        assert!((1.0..=4.0).contains(&gv));
    }

    fn eval_pack_res(
        eq: &TorqueEquation,
        values: &MapValues,
        state: &mut EquationState,
        now: f64,
        counter: u64,
    ) -> Result<f64, EquationFault> {
        eq.value_for_pack(
            values,
            Some(state),
            7,
            now,
            &LookupTables::new(),
            PackEvalContext {
                stream_seed: 1,
                counter,
            },
        )
        .map(|v| v.number().expect("number"))
    }

    #[test]
    fn state_transitions_priority_reset_and_missing_inputs() {
        let eq = TorqueEquation::new_for_pack("STATE(0:val{a} gt 0=1:val{b} gt 0=2:val{c} gt 0=0)");
        assert!(eq.ok(), "{}", eq.error());
        assert!(!eq.is_foldable_candidate());
        let mut st = EquationState::new();

        // At t=0, start is returned even if conditions are already true.
        assert_eq!(
            eval_pack_res(
                &eq,
                &vals(&[("a", 1.0), ("b", 1.0), ("c", 0.0)]),
                &mut st,
                0.0,
                0
            )
            .unwrap(),
            0.0
        );
        // First true condition wins (a=1 and b=1 -> state 1, not 2).
        assert_eq!(
            eval_pack_res(
                &eq,
                &vals(&[("a", 1.0), ("b", 1.0), ("c", 0.0)]),
                &mut st,
                0.1,
                1
            )
            .unwrap(),
            1.0
        );
        // No condition true -> state stays 1.
        assert_eq!(
            eval_pack_res(
                &eq,
                &vals(&[("a", 0.0), ("b", 0.0), ("c", 0.0)]),
                &mut st,
                0.2,
                2
            )
            .unwrap(),
            1.0
        );
        // Missing condition gives Missing and keeps stored state unchanged.
        assert!(matches!(
            eval_pack_res(&eq, &vals(&[("b", 1.0), ("c", 0.0)]), &mut st, 0.3, 3),
            Err(EquationFault::Missing(_))
        ));
        assert_eq!(
            eval_pack_res(
                &eq,
                &vals(&[("a", 0.0), ("b", 0.0), ("c", 0.0)]),
                &mut st,
                0.4,
                4
            )
            .unwrap(),
            1.0
        );
        // Second condition true -> transitions to 2.
        assert_eq!(
            eval_pack_res(
                &eq,
                &vals(&[("a", 0.0), ("b", 1.0), ("c", 0.0)]),
                &mut st,
                0.5,
                5
            )
            .unwrap(),
            2.0
        );
        // Third condition true -> transitions back to 0.
        assert_eq!(
            eval_pack_res(
                &eq,
                &vals(&[("a", 0.0), ("b", 0.0), ("c", 1.0)]),
                &mut st,
                0.6,
                6
            )
            .unwrap(),
            0.0
        );

        // Missing next value leaves current state intact.
        let eq_next = TorqueEquation::new_for_pack("STATE(5:val{go} gt 0=val{next})");
        let mut st2 = EquationState::new();
        assert_eq!(
            eval_pack_res(&eq_next, &vals(&[("go", 0.0)]), &mut st2, 0.0, 0).unwrap(),
            5.0
        );
        assert!(matches!(
            eval_pack_res(&eq_next, &vals(&[("go", 1.0)]), &mut st2, 0.1, 1),
            Err(EquationFault::Missing(_))
        ));
        assert_eq!(
            eval_pack_res(&eq_next, &vals(&[("go", 0.0)]), &mut st2, 0.2, 2).unwrap(),
            5.0
        );

        // RESET returns STATE to start on the reset step.
        let eq_rst = TorqueEquation::new_for_pack("RESET(STATE(10:val{go} gt 0=20):val{rst} gt 0)");
        let mut st3 = EquationState::new();
        assert_eq!(
            eval_pack_res(
                &eq_rst,
                &vals(&[("go", 0.0), ("rst", 0.0)]),
                &mut st3,
                0.0,
                0
            )
            .unwrap(),
            10.0
        );
        assert_eq!(
            eval_pack_res(
                &eq_rst,
                &vals(&[("go", 1.0), ("rst", 0.0)]),
                &mut st3,
                0.1,
                1
            )
            .unwrap(),
            20.0
        );
        assert_eq!(
            eval_pack_res(
                &eq_rst,
                &vals(&[("go", 1.0), ("rst", 1.0)]),
                &mut st3,
                0.2,
                2
            )
            .unwrap(),
            10.0
        );
    }

    #[test]
    fn state_time_prev_and_entered_track_edges_reset_and_missing() {
        let eq_time = TorqueEquation::new_for_pack("STATETIME(val{s})");
        let eq_prev = TorqueEquation::new_for_pack("STATEPREV(val{s})");
        let eq_ent = TorqueEquation::new_for_pack("STATEENTERED(val{s})");
        let eq_ent2 = TorqueEquation::new_for_pack("STATEENTERED(val{s}:2)");
        for eq in [&eq_time, &eq_prev, &eq_ent, &eq_ent2] {
            assert!(eq.ok(), "{}", eq.error());
            assert!(!eq.is_foldable_candidate());
        }
        let mut st_t = EquationState::new();
        let mut st_p = EquationState::new();
        let mut st_e = EquationState::new();
        let mut st_e2 = EquationState::new();

        // t=0.0, state 1: time=0, prev=Invalid (no previous state), entered=0.
        assert_eq!(
            eval_pack_res(&eq_time, &vals(&[("s", 1.0)]), &mut st_t, 0.0, 0).unwrap(),
            0.0
        );
        assert!(matches!(
            eval_pack_res(&eq_prev, &vals(&[("s", 1.0)]), &mut st_p, 0.0, 0),
            Err(EquationFault::Invalid(_))
        ));
        assert_eq!(
            eval_pack_res(&eq_ent, &vals(&[("s", 1.0)]), &mut st_e, 0.0, 0).unwrap(),
            0.0
        );
        assert_eq!(
            eval_pack_res(&eq_ent2, &vals(&[("s", 1.0)]), &mut st_e2, 0.0, 0).unwrap(),
            0.0
        );

        // t=0.5, stay in state 1: time=0.5, prev still Invalid, entered=0.
        assert!(
            (eval_pack_res(&eq_time, &vals(&[("s", 1.0)]), &mut st_t, 0.5, 5).unwrap() - 0.5).abs()
                < 1e-12
        );
        assert!(matches!(
            eval_pack_res(&eq_prev, &vals(&[("s", 1.0)]), &mut st_p, 0.5, 5),
            Err(EquationFault::Invalid(_))
        ));
        assert_eq!(
            eval_pack_res(&eq_ent, &vals(&[("s", 1.0)]), &mut st_e, 0.5, 5).unwrap(),
            0.0
        );
        assert_eq!(
            eval_pack_res(&eq_ent2, &vals(&[("s", 1.0)]), &mut st_e2, 0.5, 5).unwrap(),
            0.0
        );

        // t=1.0, transition 1 -> 2: entry step time=0, prev=1, entered=1, entered(2)=1.
        assert_eq!(
            eval_pack_res(&eq_time, &vals(&[("s", 2.0)]), &mut st_t, 1.0, 10).unwrap(),
            0.0
        );
        assert_eq!(
            eval_pack_res(&eq_prev, &vals(&[("s", 2.0)]), &mut st_p, 1.0, 10).unwrap(),
            1.0
        );
        assert_eq!(
            eval_pack_res(&eq_ent, &vals(&[("s", 2.0)]), &mut st_e, 1.0, 10).unwrap(),
            1.0
        );
        assert_eq!(
            eval_pack_res(&eq_ent2, &vals(&[("s", 2.0)]), &mut st_e2, 1.0, 10).unwrap(),
            1.0
        );

        // t=1.4, stay in state 2: time=0.4, prev=1, entered=0.
        assert!(
            (eval_pack_res(&eq_time, &vals(&[("s", 2.0)]), &mut st_t, 1.4, 14).unwrap() - 0.4)
                .abs()
                < 1e-12
        );
        assert_eq!(
            eval_pack_res(&eq_prev, &vals(&[("s", 2.0)]), &mut st_p, 1.4, 14).unwrap(),
            1.0
        );
        assert_eq!(
            eval_pack_res(&eq_ent, &vals(&[("s", 2.0)]), &mut st_e, 1.4, 14).unwrap(),
            0.0
        );
        assert_eq!(
            eval_pack_res(&eq_ent2, &vals(&[("s", 2.0)]), &mut st_e2, 1.4, 14).unwrap(),
            0.0
        );

        // t=1.6, missing input gives Missing and preserves state.
        assert!(matches!(
            eval_pack_res(&eq_time, &vals(&[]), &mut st_t, 1.6, 16),
            Err(EquationFault::Missing(_))
        ));
        assert!(matches!(
            eval_pack_res(&eq_prev, &vals(&[]), &mut st_p, 1.6, 16),
            Err(EquationFault::Missing(_))
        ));
        assert!(matches!(
            eval_pack_res(&eq_ent, &vals(&[]), &mut st_e, 1.6, 16),
            Err(EquationFault::Missing(_))
        ));
        assert!(matches!(
            eval_pack_res(&eq_ent2, &vals(&[]), &mut st_e2, 1.6, 16),
            Err(EquationFault::Missing(_))
        ));

        // t=2.0, transition 2 -> 3: time=0, prev=2, entered=1, entered(2)=0.
        assert_eq!(
            eval_pack_res(&eq_time, &vals(&[("s", 3.0)]), &mut st_t, 2.0, 20).unwrap(),
            0.0
        );
        assert_eq!(
            eval_pack_res(&eq_prev, &vals(&[("s", 3.0)]), &mut st_p, 2.0, 20).unwrap(),
            2.0
        );
        assert_eq!(
            eval_pack_res(&eq_ent, &vals(&[("s", 3.0)]), &mut st_e, 2.0, 20).unwrap(),
            1.0
        );
        assert_eq!(
            eval_pack_res(&eq_ent2, &vals(&[("s", 3.0)]), &mut st_e2, 2.0, 20).unwrap(),
            0.0
        );

        // RESET clears STATETIME, STATEPREV, STATEENTERED back to initial behavior.
        let eq_rst_t = TorqueEquation::new_for_pack("RESET(STATETIME(val{s}):val{r} gt 0)");
        let eq_rst_p = TorqueEquation::new_for_pack("RESET(STATEPREV(val{s}):val{r} gt 0)");
        let eq_rst_e = TorqueEquation::new_for_pack("RESET(STATEENTERED(val{s}):val{r} gt 0)");
        let mut rt = EquationState::new();
        let mut rp = EquationState::new();
        let mut re = EquationState::new();
        assert_eq!(
            eval_pack_res(&eq_rst_t, &vals(&[("s", 1.0), ("r", 0.0)]), &mut rt, 0.0, 0).unwrap(),
            0.0
        );
        assert!(
            (eval_pack_res(
                &eq_rst_t,
                &vals(&[("s", 1.0), ("r", 0.0)]),
                &mut rt,
                3.0,
                30
            )
            .unwrap()
                - 3.0)
                .abs()
                < 1e-12
        );
        assert_eq!(
            eval_pack_res(
                &eq_rst_t,
                &vals(&[("s", 1.0), ("r", 1.0)]),
                &mut rt,
                4.0,
                40
            )
            .unwrap(),
            0.0
        );

        let _ = eval_pack_res(&eq_rst_p, &vals(&[("s", 1.0), ("r", 0.0)]), &mut rp, 0.0, 0);
        assert_eq!(
            eval_pack_res(
                &eq_rst_p,
                &vals(&[("s", 2.0), ("r", 0.0)]),
                &mut rp,
                1.0,
                10
            )
            .unwrap(),
            1.0
        );
        assert!(matches!(
            eval_pack_res(
                &eq_rst_p,
                &vals(&[("s", 2.0), ("r", 1.0)]),
                &mut rp,
                2.0,
                20
            ),
            Err(EquationFault::Invalid(_))
        ));

        assert_eq!(
            eval_pack_res(&eq_rst_e, &vals(&[("s", 1.0), ("r", 0.0)]), &mut re, 0.0, 0).unwrap(),
            0.0
        );
        assert_eq!(
            eval_pack_res(
                &eq_rst_e,
                &vals(&[("s", 2.0), ("r", 1.0)]),
                &mut re,
                1.0,
                10
            )
            .unwrap(),
            0.0
        );
    }
}

#[cfg(test)]
mod general_math_and_time_tests {
    use super::*;

    #[test]
    fn round_rounds_to_nearest_integer_half_away_from_zero() {
        let eq = TorqueEquation::new("ROUND(A / 2)");
        assert!(eq.error().is_empty(), "{:?}", eq.error());
        assert_eq!(
            eq.value(&[5], &NoValues, None, 0, 0.0).unwrap().number(),
            Some(3.0)
        );
        assert_eq!(
            eq.value(&[4], &NoValues, None, 0, 0.0).unwrap().number(),
            Some(2.0)
        );
        let neg = TorqueEquation::new("ROUND(-2.5)");
        assert_eq!(
            neg.value(&[], &NoValues, None, 0, 0.0).unwrap().number(),
            Some(-3.0)
        );
    }

    #[test]
    fn mod_computes_euclidean_remainder_and_rejects_non_positive_modulus() {
        let eq = TorqueEquation::new("MOD(A:10)");
        assert!(eq.error().is_empty(), "{:?}", eq.error());
        assert_eq!(
            eq.value(&[23], &NoValues, None, 0, 0.0).unwrap().number(),
            Some(3.0)
        );
        let neg = TorqueEquation::new("MOD(-3:10)");
        assert_eq!(
            neg.value(&[], &NoValues, None, 0, 0.0).unwrap().number(),
            Some(7.0)
        );
        let zero = TorqueEquation::new("MOD(5:0)");
        assert!(zero.value(&[], &NoValues, None, 0, 0.0).is_err());
        let neg_m = TorqueEquation::new("MOD(5:-2)");
        assert!(neg_m.value(&[], &NoValues, None, 0, 0.0).is_err());
    }

    #[test]
    fn time_returns_app_time_or_pack_simulation_time() {
        let eq = TorqueEquation::new("TIME() * 2");
        assert!(eq.error().is_empty(), "{:?}", eq.error());
        assert!(eq.uses_time());
        let before = app_seconds();
        let actual = eq
            .value(&[], &NoValues, None, 0, 12.5)
            .unwrap()
            .number()
            .unwrap();
        let after = app_seconds();
        assert!(actual >= before * 2.0 && actual <= after * 2.0);
        let pack_eq = TorqueEquation::new_for_pack("TIME() + 1");
        assert!(pack_eq.error().is_empty(), "{:?}", pack_eq.error());
        assert!(pack_eq.uses_time());
        let tables = LookupTables::default();
        assert_eq!(
            pack_eq
                .value_for_pack(
                    &NoValues,
                    None,
                    0,
                    7.25,
                    &tables,
                    PackEvalContext::default()
                )
                .unwrap()
                .number(),
            Some(8.25)
        );
    }
}

//! Torque equations: the parser into a small tree and its evaluation on the
//! bytes of an answer.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Arc;
use std::time::Instant;

use caruspex_i18n::l;

use super::{is_space, parse_number, trim};

mod kept;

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
    Abs,
    Int,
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
}

/// What an equation gives: a number or a text.
#[derive(Clone, Debug, PartialEq)]
pub enum EquationValue {
    Number(f64),
    /// `number` is the input of a LOOKUP whose result is a quoted text. Torque
    /// shows the text and goes on calculating with the input, and so does
    /// every equation here that needs a number.
    Text {
        text: String,
        number: Option<f64>,
    },
}

impl EquationValue {
    fn text(text: String) -> Self {
        Self::Text { text, number: None }
    }

    /// The number to calculate with, if there is one.
    pub fn number(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            Self::Text { number, .. } => *number,
        }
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
    pub(super) fn is_missing(&self) -> bool {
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
pub(super) struct NoValues;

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
    FunctionSpec::fixed("ABS", Op::Abs, 1),
    FunctionSpec::fixed("INT", Op::Int, 1),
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
}

/// Cross-round state for stateful equation functions (`AVG`, `RAVG`, `TAVG`,
/// `EWMAF`, `RDLY`, `TDLY`, `TOT`, `INTEGRAL`, `RATE`, `RMIN`, `RMAX`,
/// `SLEW`, `TMED`, `HOLD`, `LATCH`), keyed by `(pid_key, node_index)`.
#[derive(Debug)]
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
    /// Named, PidRef: the name or the ModeAndPID, as written. Text: the text.
    text: String,
}

impl Node {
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
            text: String::new(),
        }
    }
}

/// The parsed form of an equation.
#[derive(Debug)]
struct Program {
    nodes: Vec<Node>,
    root: usize,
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
}

type Parsed = Option<usize>;

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            s: text.as_bytes(),
            nodes: Vec::new(),
            pos: 0,
            bytes_needed: 0,
            open_ifs: 0,
            error: String::new(),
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
                    nodes: self.nodes,
                    root,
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
        if self.peek() == b'\'' {
            // A table stored for the car, by its name.
            let quoted = self.quoted()?;
            call.text = self.nodes[quoted].text.trim().to_string();
            if call.text.is_empty() {
                self.pos = start;
                return self.fail(l("Unbekannter Name", "Unknown name"));
            }
        } else {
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
            if name == "BARO" || name == "INPUT" {
                self.pos += 1; // '('
                if self.peek() != b')' {
                    self.pos = start;
                    return self.fail(l(
                        "Falsche Anzahl von Argumenten",
                        "Wrong number of arguments",
                    ));
                }
                self.pos += 1;
                return self.add(Node::new(if name == "BARO" { Op::Baro } else { Op::Input }));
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

/// One evaluation of a named curve `INTERP(expr:'name')`: the curve name,
/// the input x of the call, the output y of the call, and the key of the
/// value or stage formula that holds the call.
#[derive(Clone, Debug, PartialEq)]
pub struct CurveSample {
    /// The table name of a named curve; empty for an inline curve.
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub pid_key: i32,
    /// The standard PID whose chain stage holds the call (for example 0x2F
    /// for [012F]), else `pid_key`.
    pub owner: i32,
}

thread_local! {
    static CURVE_SAMPLES: RefCell<Option<Vec<CurveSample>>> = const { RefCell::new(None) };
    static CURVE_OWNER: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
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

/// The named curves noted since noting started, without stopping it.
pub fn peek_curve_samples() -> Vec<CurveSample> {
    CURVE_SAMPLES.with(|s| s.borrow().clone().unwrap_or_default())
}

/// Starts noting the named curves this thread evaluates. Samples noted
/// before and not taken are dropped.
pub fn start_curve_samples() {
    CURVE_SAMPLES.with(|s| *s.borrow_mut() = Some(Vec::new()));
}

/// Stops noting and gives the samples since [`start_curve_samples`].
pub fn take_curve_samples() -> Vec<CurveSample> {
    CURVE_SAMPLES
        .with(|s| s.borrow_mut().take())
        .unwrap_or_default()
}

/// Notes nothing until the returned guard is dropped: for evaluations that
/// are not new readings, such as the pass-through re-evaluation.
pub(super) fn pause_curve_samples() -> CurveSamplePause {
    let was = CURVE_SAMPLES.with(|s| s.borrow_mut().take());
    CurveSamplePause { was }
}

pub(super) struct CurveSamplePause {
    was: Option<Vec<CurveSample>>,
}

impl Drop for CurveSamplePause {
    fn drop(&mut self) {
        let was = self.was.take();
        CURVE_SAMPLES.with(|s| {
            let mut slot = s.borrow_mut();
            if let (Some(before), Some(during)) = (was.as_ref(), slot.as_ref()) {
                let _ = during;
                let _ = before;
            }
            *slot = was;
        });
    }
}

fn note_curve_sample(name: &str, x: f64, y: f64, pid_key: i32) {
    CURVE_SAMPLES.with(|s| {
        if let Some(list) = s.borrow_mut().as_mut() {
            let owner = CURVE_OWNER.with(|o| o.get()).unwrap_or(pid_key);
            list.push(CurveSample {
                name: name.to_string(),
                x,
                y,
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
    /// The named tables of the car, for `INTERP(expr:'name')`.
    tables: &'a BTreeMap<String, PreparedTable>,
    /// When set, every INTERP call gives this number instead of its table
    /// value, without working out its input.
    interp_constant: Option<f64>,
}

/// A named table checked and sorted once when stored.
#[derive(Clone, Debug, PartialEq)]
enum PreparedTable {
    Sorted(Vec<[f64; 2]>),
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
        Arc::make_mut(&mut self.tables).insert(name, prepare_table(points));
    }

    pub fn is_empty(&self) -> bool {
        self.tables.is_empty()
    }

    /// Returns a copy with every known table name mapped to an empty
    /// pass-through table, so `INTERP(expr:'name')` yields the pre-calibration
    /// reading `expr`.
    pub fn passthrough(&self) -> Self {
        let tables = self
            .tables
            .keys()
            .map(|name| (name.clone(), PreparedTable::Sorted(Vec::new())))
            .collect();
        Self {
            tables: Arc::new(tables),
        }
    }

    /// The validated, x-sorted points of a named table, or `None` when
    /// absent or invalid.
    pub fn points(&self, name: &str) -> Option<&[[f64; 2]]> {
        match self.tables.get(name) {
            Some(PreparedTable::Sorted(points)) => Some(points),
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

    fn eval(&mut self, index: usize) -> Evaluated {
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
                    self.values.named(&node.text)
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
            Op::Or => truth(self.is_true(node.args[0])? || self.is_true(node.args[1])?),
            Op::And => truth(self.is_true(node.args[0])? && self.is_true(node.args[1])?),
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
    fn interp(&mut self, node: &Node) -> Evaluated {
        if let Some(constant) = self.interp_constant {
            return Ok(EquationValue::Number(constant));
        }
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
                Some(PreparedTable::Sorted(points)) => {
                    Ok(EquationValue::Number(interpolate_sorted(x, points)))
                }
            };
            if let Ok(EquationValue::Number(y)) = &out {
                note_curve_sample(&node.text, x, *y, self.pid_key);
            }
            return out;
        }
        // An inline curve notes its input and output under an empty name.
        let out = if let Some(points) = &node.interp_const {
            Ok(EquationValue::Number(interpolate_sorted(x, points)))
        } else {
            let mut points = Vec::with_capacity(node.interp.len());
            for &(px, py) in &node.interp {
                points.push([self.number(px)?, self.number(py)?]);
            }
            match prepare_points(points) {
                Ok(sorted) => Ok(EquationValue::Number(interpolate_sorted(x, &sorted))),
                Err((de, en)) => Err(EquationFault::Invalid(l(de, en).to_string())),
            }
        };
        if let Ok(EquationValue::Number(y)) = &out {
            note_curve_sample("", x, *y, self.pid_key);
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
    match prepare_points(points) {
        Ok(sorted) => PreparedTable::Sorted(sorted),
        Err((de, en)) => PreparedTable::Invalid(de, en),
    }
}

/// The value of a pre-validated, x-sorted table at `x`: linear between the
/// two points around `x`, the `y` of the nearest end outside them. No points
/// pass `x` through.
fn interpolate_sorted(x: f64, sorted: &[[f64; 2]]) -> f64 {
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
    let upper = sorted.partition_point(|p| p[0] < x);
    let [x0, y0] = sorted[upper - 1];
    let [x1, y1] = sorted[upper];
    if x == x0 {
        return y0;
    }
    y0 + (x - x0) * (y1 - y0) / (x1 - x0)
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
        let mut eq = Self {
            text: text.to_string(),
            ..Self::default()
        };
        let trimmed = trim(text);
        if trimmed.is_empty() {
            eq.error = l("Leere Gleichung", "Empty equation").to_string();
            return eq;
        }
        match Parser::new(trimmed).parse() {
            Ok((program, bytes_needed)) => {
                eq.program = Some(Arc::new(program));
                eq.bytes_needed = bytes_needed;
            }
            Err(error) => eq.error = error,
        }
        eq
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

    fn evaluate_with_tables(
        &self,
        data: &[u8],
        values: &dyn EquationValues,
        state: Option<&mut EquationState>,
        pid_key: i32,
        now_secs: f64,
        tables: &BTreeMap<String, PreparedTable>,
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
            tables,
            interp_constant: None,
        };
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

    /// How many INTERP calls the equation has.
    pub fn interp_count(&self) -> usize {
        self.program
            .as_ref()
            .map_or(0, |p| p.nodes.iter().filter(|n| n.op == Op::Interp).count())
    }

    /// The equation worked out with its single INTERP call giving
    /// `constant`. The input of that call is not worked out. None when it
    /// has no single INTERP call, uses a function over time, reads a data
    /// byte outside that input, or gives no number.
    pub fn value_with_interp_constant(
        &self,
        constant: f64,
        values: &dyn EquationValues,
        tables: &LookupTables,
    ) -> Option<f64> {
        if self.interp_count() != 1 || self.uses_state() {
            return None;
        }
        let program = self.program.as_ref()?;
        let mut ev = Evaluator {
            program,
            data: &[],
            values,
            state: None,
            pid_key: 0,
            now_secs: 0.0,
            tables: &tables.tables,
            interp_constant: Some(constant),
        };
        let result = ev.eval(program.root).ok()?;
        result.number().filter(|v| v.is_finite())
    }

    /// The value of the table of the single INTERP call at `x`, as that call
    /// works it out. None when there is no single INTERP call, the table is
    /// unknown or invalid, or its inline points are not constant.
    pub fn interp_table_at(&self, x: f64, tables: &LookupTables) -> Option<f64> {
        let program = self.program.as_ref()?;
        let mut interps = program.nodes.iter().filter(|n| n.op == Op::Interp);
        let node = interps.next()?;
        if interps.next().is_some() || !x.is_finite() {
            return None;
        }
        let y = if !node.text.is_empty() {
            match tables.tables.get(&node.text) {
                Some(PreparedTable::Sorted(points)) => interpolate_sorted(x, points),
                _ => return None,
            }
        } else {
            interpolate_sorted(x, node.interp_const.as_ref()?)
        };
        y.is_finite().then_some(y)
    }

    /// Whether anything outside the input of the single INTERP call reads a
    /// live value: a data byte, INPUT(), another PID or value, or a car
    /// value. Then the result depends on more than the INTERP input.
    /// None when there is no single INTERP call.
    pub fn reads_live_outside_interp_input(&self) -> Option<bool> {
        let program = self.program.as_ref()?;
        let mut interps = program
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.op == Op::Interp);
        let (interp, node) = interps.next()?;
        if interps.next().is_some() {
            return None;
        }
        let mut inside = vec![false; program.nodes.len()];
        let mut stack: Vec<usize> = node.args.first().copied().into_iter().collect();
        while let Some(i) = stack.pop() {
            if inside[i] {
                continue;
            }
            inside[i] = true;
            stack.extend(program.nodes[i].args.iter().copied());
        }
        let _ = interp;
        Some(program.nodes.iter().enumerate().any(|(i, n)| {
            !inside[i]
                && matches!(
                    n.op,
                    Op::Byte
                        | Op::Input
                        | Op::Named
                        | Op::PidRef
                        | Op::RawPid
                        | Op::RawNamed
                        | Op::Car
                        | Op::Spn
                        | Op::RawSpn
                )
        }))
    }

    /// Whether the equation reads a live value besides INPUT(): a data
    /// byte, another PID or value, or a car value.
    pub fn reads_other_live(&self) -> bool {
        self.uses(|op| {
            matches!(
                op,
                Op::Byte
                    | Op::Named
                    | Op::PidRef
                    | Op::RawPid
                    | Op::RawNamed
                    | Op::Car
                    | Op::Spn
                    | Op::RawSpn
            )
        })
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

            fn label(self) -> (String, &'static str) {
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

    /// The value as a derived value without a request, for the lists and
    /// boards that show live values.
    pub fn pid(self) -> crate::custom_pids::CustomPid {
        let (name, unit) = self.label();
        crate::custom_pids::CustomPid {
            name,
            short_name: format!("car{{{}}}", self.name()),
            equation: format!("car{{{}}}", self.name()),
            unit: unit.to_string(),
            key: self.key(),
            ..crate::custom_pids::CustomPid::default()
        }
    }
}

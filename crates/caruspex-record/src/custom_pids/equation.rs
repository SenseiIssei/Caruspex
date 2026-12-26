//! Torque equations: the parser into a small tree and its evaluation on the
//! bytes of an answer.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Instant;

use caruspex_i18n::l;

use super::{is_space, parse_number, trim};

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
    Baro,
    /// val{Name}
    Named,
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
        )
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
    fn named(&self, name: &str) -> Option<f64>;
    fn by_pid(&self, pid: &str) -> Option<f64>;
}

/// No other values: `BARO()`, `val{...}` and `[...]` cannot be evaluated.
struct NoValues;

impl EquationValues for NoValues {
    fn baro_psi(&self) -> Option<f64> {
        None
    }
    fn named(&self, _name: &str) -> Option<f64> {
        None
    }
    fn by_pid(&self, _pid: &str) -> Option<f64> {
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
];

/// Upper bound on sample-count ring buffers (`AVG`, `RDLY`) so a bad CSV
/// cannot allocate unbounded memory.
const MAX_WINDOW_SAMPLES: usize = 1024;
/// Upper bound on the stored on-intervals of a windowed `TOT`. Intervals that
/// touch are joined, so the bound is only reached when the value switches
/// between zero and non-zero more often than this inside the window; then the
/// oldest intervals are joined into coarser ones (see `TotSegment`).
const MAX_TIME_QUEUE: usize = 1024;
/// Upper bound on the timed samples of `TDLY`, `RMIN` and `RMAX`. At ten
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
}

/// Cross-round state for stateful equation functions (`AVG`, `RAVG`, `TAVG`,
/// `EWMAF`, `RDLY`, `TDLY`, `TOT`, `INTEGRAL`, `RATE`, `RMIN`, `RMAX`,
/// `SLEW`), keyed by `(pid_key, node_index)`.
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

/// What a LOOKUP entry or its default gives back.
#[derive(Clone, Copy, Debug)]
enum LookupValue {
    /// A number, as the node at this index.
    Number(usize),
    /// A text in single quotes ('ON'). Torque shows the text and keeps the
    /// looked-up input as the number, so the number is the input.
    Label,
}

/// One `key=value` or `low~high=value` entry of LOOKUP.
#[derive(Clone, Copy, Debug)]
struct LookupEntry {
    low: usize,
    /// `Some(node)` for a `low~high` range, `None` for an exact `key` match.
    high: Option<usize>,
    value: LookupValue,
}

/// The table of a LOOKUP call.
#[derive(Debug)]
struct LookupTable {
    /// The default after the first colon; `None` when it is empty, and then
    /// the input itself is the default, as in Torque.
    default: Option<LookupValue>,
    entries: Vec<LookupEntry>,
}

#[derive(Debug)]
struct Node {
    op: Op,
    /// Number
    number: f64,
    /// Byte
    index: usize,
    /// Children, by position in the node list.
    args: Vec<usize>,
    /// Levels of the tree below and including this node.
    height: usize,
    /// Lookup
    lookup: Option<Box<LookupTable>>,
    /// Named, PidRef: the name or the ModeAndPID, as written.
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
/// ```text
///   expr    := power
///   power   := bitwise ('^' power)?
///   bitwise := shift (('&' | '|') shift)*
///   shift   := sum (('<' | '>') sum)*
///   sum     := product (('+' | '-') product)*
///   product := unary (('*' | '/') unary)*
///   unary   := ('-' | '+') unary | primary
///   primary := number | byte | '(' expr ')' | '{' expr ':' expr '}'
///            | function '(' expr (':' expr)* ')' | lookup
///   lookup  := 'LOOKUP' '(' expr ':' default (':' entry)* ')'
///   default := empty | expr | quoted
///   entry   := expr '=' value | expr '~' expr '=' value
///   value   := expr | quoted
///   quoted  := "'" text "'"
/// ```
struct Parser<'a> {
    s: &'a [u8],
    nodes: Vec<Node>,
    pos: usize,
    bytes_needed: usize,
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

    fn expression(&mut self, depth: i32) -> Parsed {
        self.power(depth)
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

    /// The text of a quoted LOOKUP result, without the quotes.
    fn quoted(&mut self) -> Option<String> {
        self.pos += 1; // opening quote
        let start = self.pos;
        while self.pos < self.s.len() && self.s[self.pos] != b'\'' {
            self.pos += 1;
        }
        if self.pos >= self.s.len() {
            self.fail(l(
                "Schließende Klammer fehlt",
                "Missing closing parenthesis",
            ));
            return None;
        }
        let text = String::from_utf8_lossy(&self.s[start..self.pos]).into_owned();
        self.pos += 1;
        Some(text)
    }

    /// A LOOKUP result: a quoted text or an expression.
    fn lookup_value(&mut self, depth: i32) -> Option<LookupValue> {
        if self.peek() == b'\'' {
            self.quoted()?;
            return Some(LookupValue::Label);
        }
        let node = self.expression(depth + 1)?;
        Some(LookupValue::Number(node))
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
            table.default = Some(self.lookup_value(depth)?);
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
            let value = self.lookup_value(depth)?;
            table.entries.push(LookupEntry { low, high, value });
        }
        let mut call = Node::new(Op::Lookup);
        call.args = vec![input];
        if let Some(LookupValue::Number(node)) = table.default {
            call.args.push(node);
        }
        for entry in &table.entries {
            call.args.push(entry.low);
            if let Some(high) = entry.high {
                call.args.push(high);
            }
            if let LookupValue::Number(node) = entry.value {
                call.args.push(node);
            }
        }
        call.lookup = Some(Box::new(table));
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
            let next = self.peek();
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
            if name == "BARO" {
                self.pos += 1; // '('
                if self.peek() != b')' {
                    self.pos = start;
                    return self.fail(l(
                        "Falsche Anzahl von Argumenten",
                        "Wrong number of arguments",
                    ));
                }
                self.pos += 1;
                return self.add(Node::new(Op::Baro));
            }
            let Some(spec) = FUNCTIONS.iter().rev().find(|f| f.name == name) else {
                self.pos = start;
                return self.fail(l("Unbekannte Funktion", "Unknown function"));
            };
            self.pos += 1; // '('
            let mut call = Node::new(spec.op);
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

struct Evaluator<'a> {
    program: &'a Program,
    data: &'a [u8],
    values: &'a dyn EquationValues,
    state: Option<&'a mut EquationState>,
    pid_key: i32,
    now_secs: f64,
}

type Evaluated = Result<f64, String>;

fn fail(de: &'static str, en: &'static str) -> String {
    l(de, en).to_string()
}

fn integer(v: f64) -> Result<i64, String> {
    to_integer(v).ok_or_else(|| {
        fail(
            "Zahl zu groß für eine Bitoperation.",
            "Number too large for a bit operation.",
        )
    })
}

fn signed_bits(v: f64, bits: u32) -> Evaluated {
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

fn shift_count(v: f64) -> Result<i32, String> {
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
    fn join_bytes(&mut self, node: &Node) -> Evaluated {
        let mut total = 0.0;
        for &arg in &node.args {
            let b = self.eval(arg)?;
            let n = integer(b)?;
            total = total * 256.0 + ((n as u64) & 0xFF) as f64;
        }
        Ok(total)
    }

    fn eval(&mut self, index: usize) -> Evaluated {
        let node = &self.program.nodes[index];
        match node.op {
            Op::Number => return Ok(node.number),
            Op::Baro => {
                return self.values.baro_psi().ok_or_else(|| {
                    fail(
                        "Ergebnis ist keine endliche Zahl.",
                        "Result is not a finite number.",
                    )
                });
            }
            Op::Named | Op::PidRef => {
                let found = if node.op == Op::Named {
                    self.values.named(&node.text)
                } else {
                    self.values.by_pid(&node.text)
                };
                return found.ok_or_else(|| {
                    format!("{}{}", l("Unbekannter Name", "Unknown name"), {
                        let mut t = String::from(": ");
                        t.push_str(&node.text);
                        t
                    })
                });
            }
            Op::Byte => {
                return match self.data.get(node.index) {
                    Some(&b) => Ok(f64::from(b)),
                    None => Err(format!(
                        "{}{}{}{}{}",
                        l("Antwort zu kurz: Byte ", "Answer too short: byte "),
                        byte_name(node.index),
                        l(" fehlt (", " is missing ("),
                        self.data.len(),
                        l(" Datenbytes erhalten).", " data bytes received).")
                    )),
                };
            }
            Op::Negate => return Ok(-self.eval(node.args[0])?),
            Op::Signed8 | Op::Signed16 | Op::Signed24 | Op::Signed32 => {
                let a = self.eval(node.args[0])?;
                let bits = match node.op {
                    Op::Signed8 => 8,
                    Op::Signed16 => 16,
                    Op::Signed24 => 24,
                    _ => 32,
                };
                return signed_bits(a, bits);
            }
            Op::Int16 | Op::Int24 | Op::Int32 => return self.join_bytes(node),
            Op::Abs => return Ok(self.eval(node.args[0])?.abs()),
            Op::Int => return Ok(self.eval(node.args[0])?.trunc()),
            Op::Lookup => return self.lookup(node),
            op if op.is_stateful() => return self.eval_stateful(index, node),
            _ => {}
        }
        // Everything else takes two arguments.
        let a = self.eval(node.args[0])?;
        let b = self.eval(node.args[1])?;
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

    fn eval_stateful(&mut self, index: usize, node: &Node) -> Evaluated {
        let non_finite = || {
            fail(
                "Ergebnis ist keine endliche Zahl.",
                "Result is not a finite number.",
            )
        };
        let (param, val) = if node.args.len() == 1 {
            let v = self.eval(node.args[0])?;
            if !v.is_finite() {
                return Err(non_finite());
            }
            (0.0, v)
        } else {
            let p = self.eval(node.args[0])?;
            let v = self.eval(node.args[1])?;
            if !p.is_finite() || !v.is_finite() {
                return Err(non_finite());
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
                }) => {
                    let dt = (now - *last_time).max(0.0);
                    if dt > 0.0 {
                        *acc += 0.5 * (*prev + val) * dt;
                    }
                    *prev = val;
                    *last_time = now;
                    Ok(*acc)
                }
                _ => {
                    state.slots.insert(
                        key,
                        SlotState::Integral {
                            acc: 0.0,
                            prev: val,
                            last_time: now,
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

    fn lookup_result(&mut self, value: LookupValue, input: f64) -> Evaluated {
        match value {
            LookupValue::Number(node) => self.eval(node),
            LookupValue::Label => Ok(input),
        }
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
                let key = self.eval(entry.low)?;
                if key == input {
                    return self.lookup_result(entry.value, input);
                }
            }
        }
        for entry in &table.entries {
            if let Some(high_node) = entry.high {
                let a = self.eval(entry.low)?;
                let b = self.eval(high_node)?;
                let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                if input >= lo && input <= hi {
                    return self.lookup_result(entry.value, input);
                }
            }
        }
        match table.default {
            Some(default) => self.lookup_result(default, input),
            None => Ok(input),
        }
    }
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
    /// finite number.
    pub fn evaluate(&self, data: &[u8]) -> Result<f64, String> {
        self.evaluate_with(data, &NoValues)
    }

    /// [`Self::evaluate`], with the other values that `BARO()`, `val{Name}`
    /// and `[pid]` refer to.
    pub fn evaluate_with(&self, data: &[u8], values: &dyn EquationValues) -> Result<f64, String> {
        self.run(data, values, None, 0, 0.0)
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
        self.run(data, &NoValues, Some(state), pid_key, now_secs)
    }

    /// [`Self::evaluate_with`], with persistent cross-round state and a
    /// timestamp in seconds.
    pub fn evaluate_with_state(
        &self,
        data: &[u8],
        values: &dyn EquationValues,
        state: &mut EquationState,
        pid_key: i32,
        now_secs: f64,
    ) -> Result<f64, String> {
        self.run(data, values, Some(state), pid_key, now_secs)
    }

    fn run(
        &self,
        data: &[u8],
        values: &dyn EquationValues,
        state: Option<&mut EquationState>,
        pid_key: i32,
        now_secs: f64,
    ) -> Result<f64, String> {
        let Some(program) = &self.program else {
            return Err(self.error.clone());
        };
        let mut ev = Evaluator {
            program,
            data,
            values,
            state,
            pid_key,
            now_secs,
        };
        let result = ev.eval(program.root)?;
        if !result.is_finite() {
            return Err(fail(
                "Ergebnis ist keine endliche Zahl.",
                "Result is not a finite number.",
            ));
        }
        Ok(result)
    }

    /// Whether the equation uses any stateful over-time function.
    pub fn uses_state(&self) -> bool {
        self.program
            .as_ref()
            .is_some_and(|p| p.nodes.iter().any(|n| n.op.is_stateful()))
    }

    /// Whether the equation uses `BARO()`.
    pub fn uses_baro(&self) -> bool {
        self.program
            .as_ref()
            .is_some_and(|p| p.nodes.iter().any(|n| n.op == Op::Baro))
    }

    /// Whether the equation refers to other PIDs with `val{...}` or `[pid]`.
    pub fn uses_references(&self) -> bool {
        self.program.as_ref().is_some_and(|p| {
            p.nodes
                .iter()
                .any(|n| matches!(n.op, Op::Named | Op::PidRef))
        })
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

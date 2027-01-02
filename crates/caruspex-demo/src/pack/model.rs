//! The data of a vehicle pack, after loading and validation.

use std::collections::BTreeMap;

use crate::sim::Condition;

/// ELM327 protocol numbers a pack can speak.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
    J1850Pwm = 1,
    J1850Vpw = 2,
    Iso9141 = 3,
    Kwp5Baud = 4,
    KwpFast = 5,
    Can11_500 = 6,
    Can29_500 = 7,
    Can11_250 = 8,
    Can29_250 = 9,
    J1939 = 10,
}

impl Protocol {
    pub fn from_number(n: i32) -> Option<Protocol> {
        Some(match n {
            1 => Protocol::J1850Pwm,
            2 => Protocol::J1850Vpw,
            3 => Protocol::Iso9141,
            4 => Protocol::Kwp5Baud,
            5 => Protocol::KwpFast,
            6 => Protocol::Can11_500,
            7 => Protocol::Can29_500,
            8 => Protocol::Can11_250,
            9 => Protocol::Can29_250,
            10 => Protocol::J1939,
            _ => return None,
        })
    }

    pub fn number(self) -> i32 {
        self as i32
    }

    pub fn is_legacy(self) -> bool {
        matches!(
            self,
            Protocol::J1850Pwm
                | Protocol::J1850Vpw
                | Protocol::Iso9141
                | Protocol::Kwp5Baud
                | Protocol::KwpFast
        )
    }

    pub fn is_j1850(self) -> bool {
        matches!(self, Protocol::J1850Pwm | Protocol::J1850Vpw)
    }

    pub fn is_kline(self) -> bool {
        matches!(
            self,
            Protocol::Iso9141 | Protocol::Kwp5Baud | Protocol::KwpFast
        )
    }

    pub fn is_can29(self) -> bool {
        matches!(self, Protocol::Can29_500 | Protocol::Can29_250)
    }

    pub fn is_can11(self) -> bool {
        matches!(self, Protocol::Can11_500 | Protocol::Can11_250)
    }

    pub fn is_j1939(self) -> bool {
        matches!(self, Protocol::J1939)
    }

    /// The functional (broadcast) request header of this protocol.
    pub fn functional_header(self) -> Vec<u8> {
        match self {
            Protocol::Can11_500 | Protocol::Can11_250 => vec![0x07, 0xDF],
            Protocol::Can29_500 | Protocol::Can29_250 => vec![0x18, 0xDB, 0x33, 0xF1],
            Protocol::J1939 => vec![0x18, 0xEA, 0xFF, 0xF9],
            Protocol::J1850Pwm => vec![0x61, 0x6A, 0xF1],
            Protocol::J1850Vpw | Protocol::Iso9141 => vec![0x68, 0x6A, 0xF1],
            Protocol::Kwp5Baud | Protocol::KwpFast => vec![0xC1, 0x33, 0xF1],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedChoice {
    Fixed(u64),
    Random,
}

/// How a runtime seed is chosen from outside the pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DemoSeed {
    Fixed(u64),
    Random,
}

impl DemoSeed {
    /// Parses a seed written as a decimal number or "random".
    pub fn parse(text: &str) -> Result<DemoSeed, String> {
        let text = text.trim();
        if text.eq_ignore_ascii_case("random") {
            return Ok(DemoSeed::Random);
        }
        match text.parse::<u64>() {
            Ok(n) => Ok(DemoSeed::Fixed(n)),
            Err(_) => Err(format!(
                "invalid seed {text:?}: expected a decimal number from 0 to 18446744073709551615 or \"random\""
            )),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encode {
    U8,
    U16,
    U16Times4,
    Percent,
    I16,
    U32,
    Ascii,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Endian {
    #[default]
    Big,
    Little,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Round {
    #[default]
    Nearest,
    Floor,
    Ceil,
    Trunc,
}

#[derive(Clone, Debug)]
pub enum FieldSource {
    Signal(String),
    Const(f64),
    Bytes(Vec<u8>),
    Text { text: String, pad: u8 },
}

#[derive(Clone, Debug)]
pub struct Field {
    pub source: FieldSource,
    /// Width in bits. For `Bytes` or unpadded `Text`, 0 means natural byte length.
    pub bits: u16,
    /// Physical = raw * scale + offset, so raw = (value - offset) / scale.
    pub scale: f64,
    pub offset: f64,
    pub signed: bool,
    pub endian: Endian,
    pub round: Round,
}

impl Field {
    pub fn bit_len(&self) -> usize {
        if self.bits > 0 {
            usize::from(self.bits)
        } else {
            match &self.source {
                FieldSource::Bytes(b) => b.len() * 8,
                FieldSource::Text { text, .. } => text.len() * 8,
                FieldSource::Signal(_) | FieldSource::Const(_) => 0,
            }
        }
    }
}

#[derive(Clone, Debug)]
pub enum Reply {
    Bytes(Vec<u8>),
    Signal {
        prefix: Vec<u8>,
        signal: String,
        encode: Encode,
    },
    Fields {
        prefix: Vec<u8>,
        fields: Vec<Field>,
    },
    Negative(Vec<u8>),
    NoData,
    None,
    Lines(Vec<String>),
    Sequence {
        replies: Vec<Reply>,
        repeat: bool,
    },
}

#[derive(Clone, Debug)]
pub struct RequestRule {
    pub request: Vec<u8>,
    pub header: Option<Vec<u8>>,
    pub reply: Reply,
    pub collision: Option<Collision>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collision {
    DataError,
    Garbled,
    Duplicate,
}

#[derive(Clone, Debug, Default)]
pub struct Mode01 {
    pub supported: Vec<u8>,
    pub no_data: Vec<u8>,
    pub values: BTreeMap<u8, Reply>,
}

#[derive(Clone, Debug, Default)]
pub struct Dtcs {
    pub stored: Vec<String>,
    pub pending: Vec<String>,
    pub permanent: Vec<String>,
}

/// One Mode 09 info-type entry on a unit.
#[derive(Clone, Debug)]
pub struct Mode09Item {
    /// Optional message/item count byte emitted right after `49 <id>`.
    pub count: Option<u8>,
    /// Payload rendered after the optional count byte.
    pub reply: Reply,
}

/// Fault state before the first diagnostic clear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FaultBeforeClear {
    #[default]
    None,
    Pending,
    Stored,
}

/// One fault in a unit's diagnostic lifecycle.
#[derive(Clone, Debug)]
pub struct DiagFault {
    pub code: String,
    pub before_clear: FaultBeforeClear,
    pub pending_after_s: Option<f64>,
    pub stored_after_s: Option<f64>,
    pub permanent: bool,
}

/// Readiness monitor completion rules for Mode 01 PIDs `01` and `41`.
#[derive(Clone, Debug)]
pub struct DiagReadiness {
    pub byte_b: u8,
    pub supported: u8,
    pub incomplete_before_clear: u8,
    /// (bit mask, seconds of diagnostic clock since clear to complete).
    pub complete_after_s: Vec<(u8, f64)>,
    pub never_complete_mask: u8,
    pub drive_cycle_supported: u8,
    pub drive_cycle_incomplete_before_clear: u8,
}

/// Frozen snapshot taken at a fixed clock offset before the first clear.
#[derive(Clone, Debug)]
pub struct FreezeSnapshot {
    pub at_run_s: f64,
    pub code: String,
    pub set: BTreeMap<String, f64>,
}

/// Frozen snapshot triggered by a returning fault after a clear.
#[derive(Clone, Debug)]
pub struct FreezeAfterClear {
    pub when_fault: String,
    pub after_s: Option<f64>,
    pub code: String,
    pub set: BTreeMap<String, f64>,
}

#[derive(Clone, Debug)]
pub struct FreezeFrameSpec {
    pub frame: u8,
    pub before_clear: Option<FreezeSnapshot>,
    pub after_clear: Option<FreezeAfterClear>,
}

#[derive(Clone, Debug)]
pub struct FreezeFrames {
    pub pids: Vec<u8>,
    pub frames: Vec<FreezeFrameSpec>,
}

#[derive(Clone, Debug)]
pub enum Mode06Value {
    Const(u16),
    Signal(String),
    Sum(Vec<String>),
}

#[derive(Clone, Debug)]
pub struct Mode06Record {
    pub tid: u8,
    pub uas: u8,
    pub value: Mode06Value,
    pub min: u16,
    pub max: u16,
}

#[derive(Clone, Debug)]
pub struct Mode06Mid {
    pub mid: u8,
    /// Readiness monitor bit mask that must be complete; `None` is always complete.
    pub monitor_bit: Option<u8>,
    pub records: Vec<Mode06Record>,
}

/// Per-unit diagnostic lifecycle (faults, readiness, freeze frames, Mode 06).
#[derive(Clone, Debug)]
pub struct UnitDiagnostics {
    pub clock: Option<String>,
    pub distance_signal: Option<String>,
    pub fuel_signal: Option<String>,
    pub phase_signal: Option<String>,
    pub faults: Vec<DiagFault>,
    pub readiness: Option<DiagReadiness>,
    pub freeze_frames: Option<FreezeFrames>,
    pub mode06: Vec<Mode06Mid>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagMetric {
    TimeSinceClear,
    TimeMilOn,
    DistanceSinceClear,
    DistanceMilOn,
    FuelSinceClear,
    WarmupsSinceClear,
    CycleRun,
    MisfireCurrent,
    MisfireAverage,
}

/// A named vehicle bus with protocol identity, STP selection, and timing.
#[derive(Clone, Debug)]
pub struct BusDef {
    pub protocol: Protocol,
    /// STN `STP` preset numbers that select this bus.
    pub stp: Vec<i32>,
    /// Base response time in milliseconds.
    pub response_ms: f64,
    /// Additional time per CAN frame in milliseconds.
    pub frame_ms: f64,
}

/// ISO-TP extended addressing (leading address byte on every raw CAN frame).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtendedAddress {
    pub target: u8,
    pub tester: u8,
    pub pad: u8,
}

/// One UDS DID entry (`22 <hi> <lo>`), optionally gated on a session.
#[derive(Clone, Debug)]
pub struct UdsDid {
    pub session: Option<u8>,
    pub reply: Reply,
}

/// One writable UDS DID (`22` read, `2E` write).
#[derive(Clone, Debug)]
pub struct WritableDid {
    pub bytes: usize,
    pub initial: Vec<u8>,
}

/// One UDS fault entry (`19 02 <mask>`).
#[derive(Clone, Debug)]
pub struct UdsFaultDef {
    pub code: String,
    pub failure_type: u8,
    pub status: u8,
}

/// Per-unit UDS (ISO 14229) configuration.
#[derive(Clone, Debug)]
pub struct UnitUds {
    /// Supported diagnostic session sub-functions (e.g. `[0x01, 0x03]`).
    pub sessions: Vec<u8>,
    /// Sessions refused with NRC `22` (conditionsNotCorrect).
    pub refuse_sessions: Vec<u8>,
    /// S3 server timeout in seconds before returning to default session `0x01`.
    pub s3_seconds: f64,
    /// P2 timing in milliseconds (reported in `50 <subfn> <p2> <p2*>`).
    pub p2_ms: u16,
    /// P2* timing in 10 ms units.
    pub p2_star_10ms: u16,
    /// Service 22 DID table.
    pub dids: BTreeMap<u16, UdsDid>,
    /// Writable DIDs supporting service 22 (read) and service 2E (write).
    pub writes: BTreeMap<u16, WritableDid>,
    /// Static UDS faults (cleared by `14 FF FF FF`).
    pub faults: Vec<UdsFaultDef>,
    /// When true, `19 02` derives faults from `Unit::diagnostics` and `14 FF FF FF` clears it.
    pub faults_from_diagnostics: bool,
    /// Services that emit `7F <sid> 78` (responsePending) first, with delay in ms.
    pub pending_first: BTreeMap<u8, f64>,
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub name: String,
    /// Optional bus name from `VehiclePack::buses`. `None` means the default/high bus.
    pub bus: Option<String>,
    pub request_header: Vec<u8>,
    pub response_header: Vec<u8>,
    pub functional: bool,
    /// When set, this unit answers raw `ATCAF0` frames with extended addressing.
    pub extended_address: Option<ExtendedAddress>,
    pub mode01: Mode01,
    /// Per-unit Mode 09 table. `None` keeps the pack-level `vin` fallback.
    pub mode09: Option<BTreeMap<u8, Mode09Item>>,
    /// Per-unit diagnostic lifecycle state machine.
    pub diagnostics: Option<UnitDiagnostics>,
    /// Per-unit UDS (ISO 14229) handler.
    pub uds: Option<UnitUds>,
    /// When true, physical requests to this unit delegate to DemoOptions::service.
    pub service_hook: bool,
    pub requests: Vec<RequestRule>,
    pub dtcs: Dtcs,
    pub collision: Option<Collision>,
}

#[derive(Clone, Debug)]
pub enum Signal {
    Const(f64),
    Builtin(String),
    Ramp {
        from: f64,
        to: f64,
        seconds: f64,
        repeat: bool,
    },
    Curve {
        input: String,
        points: Vec<(f64, f64)>,
        step: bool,
    },
    Noise {
        input: Option<String>,
        amplitude: f64,
        seed: Option<u64>,
    },
    Slosh {
        input: Option<String>,
        amplitude: f64,
        period_s: f64,
        seed: Option<u64>,
        damping: f64,
    },
    Steps {
        base: Option<Box<SignalOrName>>,
        steps: Vec<(f64, f64)>,
    },
    Sequence {
        values: Vec<f64>,
        repeat: bool,
    },
    Hold {
        signal: String,
        seconds: f64,
    },
    Diag {
        unit: String,
        metric: DiagMetric,
        before_clear_offset: f64,
        warmup_s: Option<f64>,
        rate: f64,
        divisor: f64,
        max: Option<f64>,
    },
    /// Conditional branch: if signal <op> value then `then` else `otherwise`.
    If {
        signal: String,
        op: CmpOp,
        value: f64,
        then: Box<SignalOrName>,
        otherwise: Box<SignalOrName>,
    },
    /// Arithmetic / min / max over signal or constant operands.
    Math {
        op: MathOp,
        args: Vec<SignalOrName>,
    },
    /// SAE J1939 node DM fault state flag (1.0 when true, 0.0 when false).
    J1939Dm {
        node: String,
        metric: J1939DmMetric,
    },
    /// A pack formula evaluated once per simulation step.
    Formula(caruspex_equation::TorqueEquation),
    /// A base signal followed by unified `ChainStage` formula stages.
    Chain {
        base: Box<Signal>,
        stages: Vec<PackChainStage>,
        /// Sorted step timestamps from legacy `steps` modifiers, kept so
        /// `next_event_time_after` wakes up at every step boundary.
        step_times: Vec<f64>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Lte,
    Gt,
    Gte,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathOp {
    Add,
    Sub,
    Mul,
    Div,
    Min,
    Max,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum J1939DmMetric {
    Active,
    Cleared,
}

#[derive(Clone, Debug)]
pub struct J1939Fault {
    pub spn: u32,
    pub fmi: u8,
    pub count: u8,
}

#[derive(Clone, Debug)]
pub struct J1939DmConfig {
    pub active_lamps: [u8; 2],
    pub inactive_lamps: [u8; 2],
    pub active: Vec<J1939Fault>,
    pub previous: Vec<J1939Fault>,
}

#[derive(Clone, Debug)]
pub struct J1939Node {
    pub name: String,
    pub address: u8,
    pub identity: u64,
    pub claim_at_ms: Option<u64>,
    pub pgns: BTreeMap<u32, Reply>,
    pub dm: Option<J1939DmConfig>,
}

#[derive(Clone, Debug)]
pub struct J1939Broadcast {
    pub node: String,
    pub pgn: u32,
    pub period_ms: u64,
    pub priority: u8,
    pub phase_ms: Option<u64>,
    pub reply: Option<Reply>,
}

#[derive(Clone, Debug)]
pub struct J1939Tool {
    pub address: u8,
    pub identity: u64,
    pub claim_at_ms: u64,
}

#[derive(Clone, Debug)]
pub struct J1939Config {
    pub bitrate_kbit: u32,
    pub nodes: Vec<J1939Node>,
    pub broadcasts: Vec<J1939Broadcast>,
    pub tools: Vec<J1939Tool>,
}

#[derive(Clone, Debug)]
pub enum SignalOrName {
    Name(String),
    Signal(Signal),
}

/// One compiled chain stage on a demo pack signal, backed by the shared
/// `caruspex_equation::ChainStage` type used by Garage override chains.
#[derive(Clone, Debug)]
pub struct PackChainStage {
    pub spec: caruspex_equation::ChainStage,
    pub equation: caruspex_equation::TorqueEquation,
    pub helpers: Vec<(String, caruspex_equation::TorqueEquation)>,
    /// Optional explicit seed overriding the derived stage stream seed.
    pub seed: Option<u64>,
}

impl PackChainStage {
    /// Build a compiled pack chain stage from a formula string.
    pub fn from_formula(id: impl Into<String>, formula: String, seed: Option<u64>) -> Self {
        let equation = caruspex_equation::TorqueEquation::new_for_pack(&formula);
        let spec = caruspex_equation::ChainStage {
            id: id.into(),
            owner: "pack".to_string(),
            formula,
            ..caruspex_equation::ChainStage::default()
        };
        Self {
            spec,
            equation,
            helpers: Vec::new(),
            seed,
        }
    }

    /// Visit the stage formula and every local helper formula.
    pub fn visit_equations(&self, f: &mut impl FnMut(&caruspex_equation::TorqueEquation)) {
        for (_, helper_eq) in &self.helpers {
            f(helper_eq);
        }
        f(&self.equation);
    }

    /// True when this enabled stage uses over-time state or random draws and
    /// therefore must be evaluated once per simulation step.
    pub fn uses_state_or_random(&self) -> bool {
        if !self.spec.enabled {
            return false;
        }
        let mut stateful = false;
        self.visit_equations(&mut |eq| {
            if eq.uses_chain_state() || eq.uses_random() {
                stateful = true;
            }
        });
        stateful
    }

    /// External signal names referenced by this stage (excluding stage-local helpers).
    pub fn external_signal_refs(&self) -> Vec<String> {
        let local_names: std::collections::BTreeSet<&str> =
            self.helpers.iter().map(|(n, _)| n.as_str()).collect();
        let mut out = Vec::new();
        self.visit_equations(&mut |eq| {
            let (cur, fb) = eq.pack_signal_refs();
            for r in cur.into_iter().chain(fb) {
                if !local_names.contains(r.as_str()) {
                    out.push(r);
                }
            }
        });
        out
    }
}

/// An event field that is either a fixed number or a pack formula string.
#[derive(Clone, Debug)]
pub enum ValueOrFormula {
    Fixed(f64),
    Formula(caruspex_equation::TorqueEquation),
}

#[derive(Clone, Debug)]
pub enum Trigger {
    AtS(ValueOrFormula),
    AtRequest(u64),
    ChancePerRequest(f64),
    RatePerMinute(f64),
}

#[derive(Clone, Debug)]
pub enum Action {
    Disconnect {
        seconds: ValueOrFormula,
    },
    CableOff,
    Dtc {
        unit: String,
        add_stored: Option<String>,
        add_pending: Option<String>,
        remove: Option<String>,
    },
    Silence {
        unit: String,
        seconds: ValueOrFormula,
    },
    Delay {
        unit: String,
        ms: ValueOrFormula,
    },
    SetSignal {
        signal: String,
        value: ValueOrFormula,
    },
    RawLine(String),
}

#[derive(Clone, Debug)]
pub struct Event {
    pub trigger: Trigger,
    pub when: Option<caruspex_equation::TorqueEquation>,
    pub action: Action,
    pub cooldown_s: f64,
    pub max_times: Option<u32>,
    pub after_s: f64,
    pub before_s: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BatteryVolts {
    Fixed(f64),
    Signal { signal: String, offset: f64 },
}

/// A named pack variant that modifies units, sessions, signals, or J1939 tools.
#[derive(Clone, Debug, Default)]
pub struct PackVariant {
    /// Replaces the name of the pack.
    pub name: BTreeMap<String, String>,
    /// Replaces what is wrong with the car.
    pub(crate) condition: Option<Condition>,
    /// Units whose diagnostics are replaced.
    pub diagnostics: BTreeMap<String, UnitDiagnostics>,
    /// Units that start without fault codes.
    pub clear_faults: Vec<String>,
    pub remove_units: Vec<String>,
    pub refuse_sessions: BTreeMap<String, Vec<u8>>,
    pub signals: BTreeMap<String, Signal>,
    pub j1939_tools: Vec<J1939Tool>,
}

#[derive(Clone, Debug)]
pub struct VehiclePack {
    pub id: String,
    pub name: BTreeMap<String, String>,
    pub seed: Option<SeedChoice>,
    pub protocols: Vec<Protocol>,
    pub buses: BTreeMap<String, BusDef>,
    pub battery_volts: BatteryVolts,
    pub vin: Option<String>,
    pub bus_init: bool,
    pub units: Vec<Unit>,
    pub j1939: Option<J1939Config>,
    pub step_s: f64,
    pub curves: caruspex_equation::LookupTables,
    pub signals: BTreeMap<String, Signal>,
    pub allow_unknown_signals: bool,
    pub events: Vec<Event>,
    pub fuel_schedule: Option<super::schedule::FuelScheduleConfig>,
    pub variants: BTreeMap<String, PackVariant>,
    /// What is wrong with the simulated car behind the built-in signals.
    pub(crate) condition: Condition,
}

impl VehiclePack {
    /// Checks that every signal name an outside caller plans to read exists in
    /// the pack, unless the pack sets allow_unknown_signals.
    pub fn check_signals<'a>(&self, names: &[&'a str]) -> Result<(), Vec<&'a str>> {
        if self.allow_unknown_signals {
            return Ok(());
        }
        let missing: Vec<&'a str> = names
            .iter()
            .copied()
            .filter(|n| !self.signals.contains_key(*n))
            .collect();
        if missing.is_empty() {
            Ok(())
        } else {
            Err(missing)
        }
    }

    pub fn protocol(&self) -> Protocol {
        self.protocols[0]
    }

    pub fn display_name(&self, lang: &str) -> String {
        self.name
            .get(lang)
            .or_else(|| self.name.get("en"))
            .cloned()
            .unwrap_or_else(|| self.id.clone())
    }

    /// The seed a run uses when nothing outside overrides it.
    pub fn default_seed(&self) -> SeedChoice {
        self.seed
            .unwrap_or(SeedChoice::Fixed(super::random::fnv1a64(&self.id)))
    }

    /// Returns a copy of this pack with one named variant applied.
    pub fn with_variant(&self, name: &str) -> Result<VehiclePack, String> {
        self.with_variants(&[name])
    }

    /// Returns a copy of this pack with the named variants applied in order.
    pub fn with_variants(&self, names: &[&str]) -> Result<VehiclePack, String> {
        let mut out = self.clone();
        for &name in names {
            let Some(v) = self.variants.get(name) else {
                return Err(format!(
                    "unknown variant \"{name}\" in pack \"{}\"",
                    self.id
                ));
            };
            if !v.remove_units.is_empty() {
                out.units
                    .retain(|u| !v.remove_units.iter().any(|r| r == &u.name));
            }
            if !v.name.is_empty() {
                out.name = v.name.clone();
            }
            if let Some(condition) = v.condition {
                out.condition = condition;
            }
            for unit in &mut out.units {
                if let Some(diag) = v.diagnostics.get(&unit.name) {
                    unit.diagnostics = Some(diag.clone());
                }
                if v.clear_faults.contains(&unit.name) {
                    unit.dtcs = Dtcs::default();
                    if let Some(uds) = &mut unit.uds {
                        uds.faults.clear();
                    }
                }
            }
            for (unit_name, sessions) in &v.refuse_sessions {
                if let Some(unit) = out.units.iter_mut().find(|u| &u.name == unit_name)
                    && let Some(uds) = &mut unit.uds
                {
                    for &s in sessions {
                        if !uds.refuse_sessions.contains(&s) {
                            uds.refuse_sessions.push(s);
                        }
                    }
                }
            }
            for (sig_name, sig) in &v.signals {
                out.signals.insert(sig_name.clone(), sig.clone());
            }
            if !v.j1939_tools.is_empty()
                && let Some(j) = &mut out.j1939
            {
                j.tools.extend(v.j1939_tools.iter().cloned());
            }
        }
        // The loader has checked every variant alone, not their combination.
        if names.len() > 1
            && let Some(problem) =
                super::load::signal_graph_problem(&out.signals, &out.units, &out.events)
        {
            return Err(problem);
        }
        Ok(out)
    }
}

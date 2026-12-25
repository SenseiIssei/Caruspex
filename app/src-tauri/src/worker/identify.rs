//! Connect-time vehicle identification decision flow.
//!
//! `FLOW` is the single source of truth: `run_identification_flow()` walks
//! `FLOW` at runtime, and `render_dot(&FLOW)` serialises the exact same table
//! into `docs/vehicle-identification-flow.dot`. A unit test asserts that
//! `render_dot(&FLOW)` matches the checked-in `.dot` file byte for byte.
#![allow(dead_code)]

use std::fmt::Write as _;

/// Every step in the connect-time identification flow.
/// Semantic names with no step numbers so reordering steps never leaves stale
/// numbers behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdStep {
    Start,
    CheckDedicatedAdapter,
    CheckDedicatedAgreement,
    SelectDedicated,
    FlagAdapterMismatch,
    ProbeObdVin,
    CheckObdVin,
    SelectObdVin,
    CheckUdsBus,
    ProbeUdsVin,
    CheckUdsVin,
    SelectUdsVin,
    ProbeEcuSerial,
    CheckEcuSerial,
    SelectEcuSerial,
    ProbeMode09Support,
    ProbeCalidCvn,
    CheckCalidCvn,
    CheckOemEcuIdSource,
    ProbeOemEcuIds,
    CheckOemEcuIds,
    ProbeCompositeFingerprint,
    MatchGarage,
    PromptNewOrLink,
    CheckSingleMatchAdapter,
    SelectMatch,
    ConfirmAdapterMoved,
    CheckTieAdapter,
    SelectTieDedicated,
    PromptPick,
}

impl IdStep {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "Start",
            Self::CheckDedicatedAdapter => "CheckDedicatedAdapter",
            Self::CheckDedicatedAgreement => "CheckDedicatedAgreement",
            Self::SelectDedicated => "SelectDedicated",
            Self::FlagAdapterMismatch => "FlagAdapterMismatch",
            Self::ProbeObdVin => "ProbeObdVin",
            Self::CheckObdVin => "CheckObdVin",
            Self::SelectObdVin => "SelectObdVin",
            Self::CheckUdsBus => "CheckUdsBus",
            Self::ProbeUdsVin => "ProbeUdsVin",
            Self::CheckUdsVin => "CheckUdsVin",
            Self::SelectUdsVin => "SelectUdsVin",
            Self::ProbeEcuSerial => "ProbeEcuSerial",
            Self::CheckEcuSerial => "CheckEcuSerial",
            Self::SelectEcuSerial => "SelectEcuSerial",
            Self::ProbeMode09Support => "ProbeMode09Support",
            Self::ProbeCalidCvn => "ProbeCalidCvn",
            Self::CheckCalidCvn => "CheckCalidCvn",
            Self::CheckOemEcuIdSource => "CheckOemEcuIdSource",
            Self::ProbeOemEcuIds => "ProbeOemEcuIds",
            Self::CheckOemEcuIds => "CheckOemEcuIds",
            Self::ProbeCompositeFingerprint => "ProbeCompositeFingerprint",
            Self::MatchGarage => "MatchGarage",
            Self::PromptNewOrLink => "PromptNewOrLink",
            Self::CheckSingleMatchAdapter => "CheckSingleMatchAdapter",
            Self::SelectMatch => "SelectMatch",
            Self::ConfirmAdapterMoved => "ConfirmAdapterMoved",
            Self::CheckTieAdapter => "CheckTieAdapter",
            Self::SelectTieDedicated => "SelectTieDedicated",
            Self::PromptPick => "PromptPick",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepCategory {
    Start,
    Gate,
    Concrete,
    SkipIfHit,
    Narrow,
    Prompt,
}

impl StepCategory {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Gate => "gate",
            Self::Concrete => "concrete",
            Self::SkipIfHit => "skip_if_hit",
            Self::Narrow => "narrow",
            Self::Prompt => "prompt",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdOutcome {
    Next,
    Yes,
    No,
    Agrees,
    Contradicts,
    Answered,
    Empty,
    NoMatch,
    OneMatch,
    Tie,
}

impl IdOutcome {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Next => "Next",
            Self::Yes => "Yes",
            Self::No => "No",
            Self::Agrees => "Agrees",
            Self::Contradicts => "Contradicts",
            Self::Answered => "Answered",
            Self::Empty => "Empty",
            Self::NoMatch => "NoMatch",
            Self::OneMatch => "OneMatch",
            Self::Tie => "Tie",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeStyle {
    Oval,
    Diamond,
    Box,
    BoxGreen,
    BoxOrange,
    BoxYellow,
    BoxBlue,
}

impl NodeStyle {
    const fn dot_attrs(self) -> &'static str {
        match self {
            Self::Oval => ", shape=oval",
            Self::Diamond => ", shape=diamond",
            Self::Box => "",
            Self::BoxGreen => ", style=filled, fillcolor=\"#c8e6c9\"",
            Self::BoxOrange => ", style=filled, fillcolor=\"#ffe0b2\"",
            Self::BoxYellow => ", style=filled, fillcolor=\"#fff9c4\"",
            Self::BoxBlue => ", style=filled, fillcolor=\"#bbdefb\"",
        }
    }
}

pub struct FlowNode {
    pub step: IdStep,
    pub node: &'static str,
    pub category: StepCategory,
    pub style: NodeStyle,
    pub label: &'static str,
    pub section: &'static str,
    pub terminal: bool,
}

pub struct Transition {
    pub from: IdStep,
    pub outcome: IdOutcome,
    pub to: IdStep,
    pub label: &'static str,
    pub skips: &'static [IdStep],
}

pub struct Flow {
    pub nodes: &'static [FlowNode],
    pub edges: &'static [Transition],
}

impl Flow {
    pub fn node(&self, step: IdStep) -> Option<&FlowNode> {
        self.nodes.iter().find(|n| n.step == step)
    }

    pub fn next(&self, from: IdStep, outcome: IdOutcome) -> Option<&Transition> {
        self.edges
            .iter()
            .find(|e| e.from == from && e.outcome == outcome)
    }
}

const SKIP_AFTER_DEDICATED_OR_OBD_VIN: &[IdStep] = &[
    IdStep::ProbeUdsVin,
    IdStep::ProbeEcuSerial,
    IdStep::ProbeMode09Support,
    IdStep::ProbeCalidCvn,
    IdStep::ProbeOemEcuIds,
    IdStep::ProbeCompositeFingerprint,
];

const SKIP_NON_CAN_UDS: &[IdStep] = &[IdStep::ProbeUdsVin, IdStep::ProbeEcuSerial];

const SKIP_AFTER_UDS_VIN: &[IdStep] = &[
    IdStep::ProbeEcuSerial,
    IdStep::ProbeMode09Support,
    IdStep::ProbeCalidCvn,
    IdStep::ProbeOemEcuIds,
    IdStep::ProbeCompositeFingerprint,
];

const SKIP_AFTER_ECU_SERIAL: &[IdStep] = &[
    IdStep::ProbeMode09Support,
    IdStep::ProbeCalidCvn,
    IdStep::ProbeOemEcuIds,
    IdStep::ProbeCompositeFingerprint,
];

const SKIP_NO_MODE09: &[IdStep] = &[IdStep::ProbeCalidCvn];
const SKIP_AFTER_CALID_CVN: &[IdStep] =
    &[IdStep::ProbeOemEcuIds, IdStep::ProbeCompositeFingerprint];
const SKIP_NO_OEM_SOURCE: &[IdStep] = &[IdStep::ProbeOemEcuIds];
const SKIP_AFTER_OEM_IDS: &[IdStep] = &[IdStep::ProbeCompositeFingerprint];

const NODES: &[FlowNode] = &[
    FlowNode {
        step: IdStep::Start,
        node: "start_connected",
        category: StepCategory::Start,
        style: NodeStyle::Oval,
        label: "Connected\\nadapter key (route.kind + route.device),\\nprotocol (ATDPN, route.protocol),\\nsupported PIDs 0100..01C0 (queried once at Start)",
        section: "Start: what every connect already knows",
        terminal: false,
    },
    FlowNode {
        step: IdStep::CheckDedicatedAdapter,
        node: "check_dedicated_adapter",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "Adapter bound as\\nDedicated to car X?",
        section: "Dedicated adapter: strong signal, never overrides the car",
        terminal: false,
    },
    FlowNode {
        step: IdStep::CheckDedicatedAgreement,
        node: "check_dedicated_agreement",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "Cheap checks agree with X?\\n0902 VIN (or CAN 22 F190 if 0902 empty),\\nprotocol, supported-PID bitmaps\\n(only fields stored for X are compared)",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::SelectDedicated,
        node: "select_dedicated",
        category: StepCategory::Concrete,
        style: NodeStyle::BoxGreen,
        label: "CONCRETE: select car X\\nskip remaining ID probes",
        section: "",
        terminal: true,
    },
    FlowNode {
        step: IdStep::FlagAdapterMismatch,
        node: "flag_adapter_mismatch",
        category: StepCategory::Prompt,
        style: NodeStyle::BoxOrange,
        label: "Flag: dedicated adapter looks moved\\nvehicle checks win, adapter does not override\\ncontinue normal identification",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::ProbeObdVin,
        node: "probe_obd_vin",
        category: StepCategory::Concrete,
        style: NodeStyle::Box,
        label: "Standard VIN\\n0902; ENET/DoIP network VIN; Tesla 0x405;\\nJ1939 0xFEEC (truck path)",
        section: "Concrete: one physical vehicle",
        terminal: false,
    },
    FlowNode {
        step: IdStep::CheckObdVin,
        node: "check_obd_vin",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "VIN?",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::SelectObdVin,
        node: "select_obd_vin",
        category: StepCategory::Concrete,
        style: NodeStyle::BoxGreen,
        label: "CONCRETE: match Garage by detected VIN\\nor create car with a new id",
        section: "",
        terminal: true,
    },
    FlowNode {
        step: IdStep::CheckUdsBus,
        node: "check_uds_bus",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "CAN bus (UDS possible)?",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::ProbeUdsVin,
        node: "probe_uds_vin",
        category: StepCategory::SkipIfHit,
        style: NodeStyle::Box,
        label: "SKIP-IF-HIT: UDS VIN 22 F190\\n(engine 7E0 first)",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::CheckUdsVin,
        node: "check_uds_vin",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "UDS VIN?",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::SelectUdsVin,
        node: "select_uds_vin",
        category: StepCategory::Concrete,
        style: NodeStyle::BoxGreen,
        label: "CONCRETE: match Garage by detected VIN\\nor create car with a new id",
        section: "",
        terminal: true,
    },
    FlowNode {
        step: IdStep::ProbeEcuSerial,
        node: "probe_ecu_serial",
        category: StepCategory::SkipIfHit,
        style: NodeStyle::Box,
        label: "SKIP-IF-HIT: ECU serial 22 F18C\\n(CAN/UDS only)",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::CheckEcuSerial,
        node: "check_ecu_serial",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "Serial?",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::SelectEcuSerial,
        node: "select_ecu_serial",
        category: StepCategory::Concrete,
        style: NodeStyle::BoxGreen,
        label: "CONCRETE: match Garage by saved serial\\nor prompt Create / Link",
        section: "",
        terminal: true,
    },
    FlowNode {
        step: IdStep::ProbeMode09Support,
        node: "probe_mode09_support",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "Mode 09 supported?\\nask 0900 once;\\nno answer = not supported",
        section: "Model-build fingerprint",
        terminal: false,
    },
    FlowNode {
        step: IdStep::ProbeCalidCvn,
        node: "probe_calid_cvn",
        category: StepCategory::SkipIfHit,
        style: NodeStyle::Box,
        label: "SKIP-IF-HIT: 0904 CALID + 0906 CVN\\n(each only if 0900 lists it)",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::CheckCalidCvn,
        node: "check_calid_cvn",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "CALID/CVN answered?",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::CheckOemEcuIdSource,
        node: "check_oem_ecu_id_source",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "Build-ID source for this bus?\\nCAN/UDS: 22 F187/F189/F191\\nKWP2000 K-line: 1A\\nknown read-only OEM Mode 22 ID\\nnone: skip",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::ProbeOemEcuIds,
        node: "probe_oem_ecu_ids",
        category: StepCategory::SkipIfHit,
        style: NodeStyle::Box,
        label: "SKIP-IF-HIT: UDS/KWP/OEM build ID\\n(only if CALID/CVN was empty)",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::CheckOemEcuIds,
        node: "check_oem_ecu_ids",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "Build ID answered?",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::ProbeCompositeFingerprint,
        node: "probe_composite_fingerprint",
        category: StepCategory::Narrow,
        style: NodeStyle::BoxYellow,
        label: "NARROW: composite fingerprint\\nsupported-PID bitmaps 0100..01C0 (queried at Start)\\nresponding ECU addresses (from replies already seen)\\n0101 static supported-monitor bits + 0113/011D O2 layout\\nprotocol ATDPN (already fetched)\\n011C OBD standard + 0151 fuel type\\n090A ECU name only if 0900 lists it\\nEach 01xx read only if its bit is set in 0100..01C0",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::MatchGarage,
        node: "match_garage",
        category: StepCategory::Narrow,
        style: NodeStyle::Diamond,
        label: "NARROW: compare fingerprint\\nwith saved Garage cars\\n(only fields both sides have; any differing field = no match;\\nweak-only matches require confirmation)",
        section: "Garage matching",
        terminal: false,
    },
    FlowNode {
        step: IdStep::PromptNewOrLink,
        node: "prompt_new_or_link",
        category: StepCategory::Prompt,
        style: NodeStyle::BoxBlue,
        label: "0 matches: prompt\\nCreate new car (no VIN needed) /\\nLink to existing car / Not now\\n+ Dedicated adapter toggle",
        section: "",
        terminal: true,
    },
    FlowNode {
        step: IdStep::CheckSingleMatchAdapter,
        node: "check_single_match_adapter",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "1 match:\\nadapter Dedicated to a\\nDIFFERENT car?",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::SelectMatch,
        node: "select_match",
        category: StepCategory::Narrow,
        style: NodeStyle::BoxGreen,
        label: "Select matched Garage car\\nsave newly learned ID fields",
        section: "",
        terminal: true,
    },
    FlowNode {
        step: IdStep::ConfirmAdapterMoved,
        node: "confirm_adapter_moved",
        category: StepCategory::Prompt,
        style: NodeStyle::BoxOrange,
        label: "Prompt: confirm matched car\\nor update the adapter binding",
        section: "",
        terminal: true,
    },
    FlowNode {
        step: IdStep::CheckTieAdapter,
        node: "check_tie_adapter",
        category: StepCategory::Gate,
        style: NodeStyle::Diamond,
        label: "2+ matches:\\nadapter Dedicated to\\none of them?",
        section: "",
        terminal: false,
    },
    FlowNode {
        step: IdStep::SelectTieDedicated,
        node: "select_tie_dedicated",
        category: StepCategory::Concrete,
        style: NodeStyle::BoxGreen,
        label: "CONCRETE tie-break:\\nselect that Garage car",
        section: "",
        terminal: true,
    },
    FlowNode {
        step: IdStep::PromptPick,
        node: "prompt_pick",
        category: StepCategory::Prompt,
        style: NodeStyle::BoxBlue,
        label: "Roaming adapter: prompt\\npick among matching cars / Add new car",
        section: "",
        terminal: true,
    },
];

const EDGES: &[Transition] = &[
    Transition {
        from: IdStep::Start,
        outcome: IdOutcome::Next,
        to: IdStep::CheckDedicatedAdapter,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckDedicatedAdapter,
        outcome: IdOutcome::Yes,
        to: IdStep::CheckDedicatedAgreement,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckDedicatedAdapter,
        outcome: IdOutcome::No,
        to: IdStep::ProbeObdVin,
        label: "no / roaming",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckDedicatedAgreement,
        outcome: IdOutcome::Agrees,
        to: IdStep::SelectDedicated,
        label: "",
        skips: SKIP_AFTER_UDS_VIN,
    },
    Transition {
        from: IdStep::CheckDedicatedAgreement,
        outcome: IdOutcome::Contradicts,
        to: IdStep::FlagAdapterMismatch,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::FlagAdapterMismatch,
        outcome: IdOutcome::Next,
        to: IdStep::ProbeObdVin,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::ProbeObdVin,
        outcome: IdOutcome::Next,
        to: IdStep::CheckObdVin,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckObdVin,
        outcome: IdOutcome::Answered,
        to: IdStep::SelectObdVin,
        label: "",
        skips: SKIP_AFTER_DEDICATED_OR_OBD_VIN,
    },
    Transition {
        from: IdStep::CheckObdVin,
        outcome: IdOutcome::Empty,
        to: IdStep::CheckUdsBus,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckUdsBus,
        outcome: IdOutcome::Yes,
        to: IdStep::ProbeUdsVin,
        label: "CAN",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckUdsBus,
        outcome: IdOutcome::No,
        to: IdStep::ProbeMode09Support,
        label: "J1850 / K-line:\\nskip 22 F190, 22 F18C",
        skips: SKIP_NON_CAN_UDS,
    },
    Transition {
        from: IdStep::ProbeUdsVin,
        outcome: IdOutcome::Next,
        to: IdStep::CheckUdsVin,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckUdsVin,
        outcome: IdOutcome::Answered,
        to: IdStep::SelectUdsVin,
        label: "",
        skips: SKIP_AFTER_UDS_VIN,
    },
    Transition {
        from: IdStep::CheckUdsVin,
        outcome: IdOutcome::Empty,
        to: IdStep::ProbeEcuSerial,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::ProbeEcuSerial,
        outcome: IdOutcome::Next,
        to: IdStep::CheckEcuSerial,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckEcuSerial,
        outcome: IdOutcome::Answered,
        to: IdStep::SelectEcuSerial,
        label: "",
        skips: SKIP_AFTER_ECU_SERIAL,
    },
    Transition {
        from: IdStep::CheckEcuSerial,
        outcome: IdOutcome::Empty,
        to: IdStep::ProbeMode09Support,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::ProbeMode09Support,
        outcome: IdOutcome::Yes,
        to: IdStep::ProbeCalidCvn,
        label: "0900 lists 04/06",
        skips: &[],
    },
    Transition {
        from: IdStep::ProbeMode09Support,
        outcome: IdOutcome::No,
        to: IdStep::CheckOemEcuIdSource,
        label: "skip 0904, 0906, 090A",
        skips: SKIP_NO_MODE09,
    },
    Transition {
        from: IdStep::ProbeCalidCvn,
        outcome: IdOutcome::Next,
        to: IdStep::CheckCalidCvn,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckCalidCvn,
        outcome: IdOutcome::Answered,
        to: IdStep::MatchGarage,
        label: "CALID/CVN: skip build ID and extra reads",
        skips: SKIP_AFTER_CALID_CVN,
    },
    Transition {
        from: IdStep::CheckCalidCvn,
        outcome: IdOutcome::Empty,
        to: IdStep::CheckOemEcuIdSource,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckOemEcuIdSource,
        outcome: IdOutcome::Yes,
        to: IdStep::ProbeOemEcuIds,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckOemEcuIdSource,
        outcome: IdOutcome::No,
        to: IdStep::ProbeCompositeFingerprint,
        label: "",
        skips: SKIP_NO_OEM_SOURCE,
    },
    Transition {
        from: IdStep::ProbeOemEcuIds,
        outcome: IdOutcome::Next,
        to: IdStep::CheckOemEcuIds,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckOemEcuIds,
        outcome: IdOutcome::Answered,
        to: IdStep::MatchGarage,
        label: "build ID: skip extra reads",
        skips: SKIP_AFTER_OEM_IDS,
    },
    Transition {
        from: IdStep::CheckOemEcuIds,
        outcome: IdOutcome::Empty,
        to: IdStep::ProbeCompositeFingerprint,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::ProbeCompositeFingerprint,
        outcome: IdOutcome::Next,
        to: IdStep::MatchGarage,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::MatchGarage,
        outcome: IdOutcome::NoMatch,
        to: IdStep::PromptNewOrLink,
        label: "0 matches",
        skips: &[],
    },
    Transition {
        from: IdStep::MatchGarage,
        outcome: IdOutcome::OneMatch,
        to: IdStep::CheckSingleMatchAdapter,
        label: "1 match",
        skips: &[],
    },
    Transition {
        from: IdStep::MatchGarage,
        outcome: IdOutcome::Tie,
        to: IdStep::CheckTieAdapter,
        label: "2+ matches",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckSingleMatchAdapter,
        outcome: IdOutcome::No,
        to: IdStep::SelectMatch,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckSingleMatchAdapter,
        outcome: IdOutcome::Yes,
        to: IdStep::ConfirmAdapterMoved,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckTieAdapter,
        outcome: IdOutcome::Yes,
        to: IdStep::SelectTieDedicated,
        label: "",
        skips: &[],
    },
    Transition {
        from: IdStep::CheckTieAdapter,
        outcome: IdOutcome::No,
        to: IdStep::PromptPick,
        label: "roaming / unbound",
        skips: &[],
    },
];

/// Single source of truth for connect-time vehicle identification.
pub static FLOW: Flow = Flow {
    nodes: NODES,
    edges: EDGES,
};

/// Executes individual steps of a `Flow`. The ordering and branching live
/// strictly in `Flow.edges`, not in the handler.
pub trait FlowHandler {
    fn run_step(&mut self, step: IdStep) -> IdOutcome;
    fn finish(&mut self, _terminal: IdStep) {}
}

/// Walks `flow` from `IdStep::Start` until a terminal step is reached.
pub fn run_identification_flow<H: FlowHandler>(flow: &Flow, handler: &mut H) -> IdStep {
    let mut current = IdStep::Start;
    // Guard against misconfigured flows with missing nodes, missing edges, or cycles.
    for _ in 0..=flow.nodes.len() {
        let Some(node) = flow.node(current) else {
            eprintln!("identify: FLOW missing node {:?}", current);
            handler.finish(IdStep::PromptNewOrLink);
            return IdStep::PromptNewOrLink;
        };
        if node.terminal {
            handler.finish(current);
            return current;
        }
        let outcome = handler.run_step(current);
        let Some(edge) = flow.next(current, outcome) else {
            eprintln!(
                "identify: FLOW missing transition for ({:?}, {:?})",
                current, outcome
            );
            handler.finish(IdStep::PromptNewOrLink);
            return IdStep::PromptNewOrLink;
        };
        current = edge.to;
    }
    eprintln!("identify: FLOW exceeded node count without reaching a terminal step");
    handler.finish(IdStep::PromptNewOrLink);
    IdStep::PromptNewOrLink
}

/// Serialises `flow` into Graphviz DOT format.
pub fn render_dot(flow: &Flow) -> String {
    let mut out = String::new();
    out.push_str("// garage-manual-car-id: connect-time vehicle identification decision flow.\n");
    out.push_str("//\n");
    out.push_str("// Generated from FLOW in app/src-tauri/src/worker/identify.rs.\n");
    out.push_str("// Do not edit by hand: FLOW drives both run_identification_flow() and\n");
    out.push_str("// render_dot(&FLOW), and a unit test verifies byte-for-byte equality.\n");
    out.push_str("// Render: dot -Tsvg docs/vehicle-identification-flow.dot -o flow.svg\n\n");
    out.push_str("digraph vehicle_identification_flow {\n");
    out.push_str("  rankdir=TB;\n");
    out.push_str("  node [shape=box, fontname=\"sans-serif\", fontsize=10];\n");
    out.push_str("  edge [fontname=\"sans-serif\", fontsize=9];\n");

    for node in flow.nodes {
        if !node.section.is_empty() {
            let _ = writeln!(out, "\n  // ---- {} ----", node.section);
        }
        let _ = writeln!(
            out,
            "  {} [step_id=\"{}\", category=\"{}\"{}, label=\"{}\"];",
            node.node,
            node.step.as_str(),
            node.category.as_str(),
            node.style.dot_attrs(),
            node.label,
        );
    }

    out.push_str("\n  // ---- Transitions ----\n");
    for edge in flow.edges {
        let from_node = flow.node(edge.from).expect("from node").node;
        let to_node = flow.node(edge.to).expect("to node").node;
        let _ = write!(
            out,
            "  {} -> {} [outcome=\"{}\"",
            from_node,
            to_node,
            edge.outcome.as_str()
        );
        if !edge.label.is_empty() {
            let _ = write!(out, ", label=\"{}\"", edge.label);
        }
        if !edge.skips.is_empty() {
            let skips: Vec<&str> = edge.skips.iter().map(|s| s.as_str()).collect();
            let _ = write!(out, ", skips=\"{}\"", skips.join(","));
        }
        out.push_str("];\n");
    }

    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet, VecDeque};

    const CHECKED_IN_DOT: &str = include_str!("../../../../docs/vehicle-identification-flow.dot");

    #[test]
    fn rendered_dot_matches_checked_in_file_byte_for_byte() {
        let rendered = render_dot(&FLOW);
        if std::env::var_os("UPDATE_VEHICLE_ID_DOT").is_some() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../docs/vehicle-identification-flow.dot");
            std::fs::write(&path, &rendered).expect("write dot file");
            return;
        }
        assert_eq!(
            rendered, CHECKED_IN_DOT,
            "docs/vehicle-identification-flow.dot is out of sync with FLOW; run UPDATE_VEHICLE_ID_DOT=1 cargo test -p caruspex-app rendered_dot_matches"
        );
    }

    #[test]
    fn flow_is_complete_reachable_and_acyclic() {
        let mut node_steps = HashSet::new();
        let mut node_names = HashSet::new();
        for n in FLOW.nodes {
            assert!(node_steps.insert(n.step), "duplicate step {:?}", n.step);
            assert!(node_names.insert(n.node), "duplicate node name {}", n.node);
        }
        assert!(node_steps.contains(&IdStep::Start));

        let mut seen_edges = HashSet::new();
        let mut outgoing: HashMap<IdStep, Vec<IdStep>> = HashMap::new();
        for e in FLOW.edges {
            assert!(node_steps.contains(&e.from), "unknown from {:?}", e.from);
            assert!(node_steps.contains(&e.to), "unknown to {:?}", e.to);
            assert!(
                seen_edges.insert((e.from, e.outcome)),
                "duplicate edge ({:?}, {:?})",
                e.from,
                e.outcome
            );
            for s in e.skips {
                assert!(node_steps.contains(s), "unknown skip step {:?}", s);
            }
            outgoing.entry(e.from).or_default().push(e.to);
        }

        for n in FLOW.nodes {
            let outs = outgoing.get(&n.step).map_or(0, Vec::len);
            if n.terminal {
                assert_eq!(
                    outs, 0,
                    "terminal step {:?} must have no outgoing edges",
                    n.step
                );
            } else {
                assert!(
                    outs > 0,
                    "non-terminal step {:?} must have outgoing edges",
                    n.step
                );
            }
        }

        let mut reachable = HashSet::new();
        let mut q = VecDeque::new();
        reachable.insert(IdStep::Start);
        q.push_back(IdStep::Start);
        while let Some(step) = q.pop_front() {
            if let Some(nexts) = outgoing.get(&step) {
                for &nxt in nexts {
                    if reachable.insert(nxt) {
                        q.push_back(nxt);
                    }
                }
            }
        }
        assert_eq!(
            reachable.len(),
            FLOW.nodes.len(),
            "unreachable steps: {:?}",
            node_steps.difference(&reachable).collect::<Vec<_>>()
        );

        fn dfs(
            u: IdStep,
            outgoing: &HashMap<IdStep, Vec<IdStep>>,
            color: &mut HashMap<IdStep, u8>,
        ) {
            color.insert(u, 1);
            if let Some(nexts) = outgoing.get(&u) {
                for &v in nexts {
                    match color.get(&v).copied().unwrap_or(0) {
                        1 => panic!("cycle detected involving {:?} -> {:?}", u, v),
                        0 => dfs(v, outgoing, color),
                        _ => {}
                    }
                }
            }
            color.insert(u, 2);
        }
        let mut color = HashMap::new();
        dfs(IdStep::Start, &outgoing, &mut color);
    }

    struct Scripted {
        outcomes: HashMap<IdStep, IdOutcome>,
        visited: Vec<IdStep>,
    }

    impl FlowHandler for Scripted {
        fn run_step(&mut self, step: IdStep) -> IdOutcome {
            self.visited.push(step);
            *self
                .outcomes
                .get(&step)
                .unwrap_or_else(|| panic!("no scripted outcome for {:?}", step))
        }
        fn finish(&mut self, terminal: IdStep) {
            self.visited.push(terminal);
        }
    }

    #[test]
    fn runner_follows_flow_and_reordering_changes_both_execution_and_dot() {
        let mut h = Scripted {
            outcomes: HashMap::from([
                (IdStep::Start, IdOutcome::Next),
                (IdStep::CheckDedicatedAdapter, IdOutcome::No),
                (IdStep::ProbeObdVin, IdOutcome::Next),
                (IdStep::CheckObdVin, IdOutcome::Empty),
                (IdStep::CheckUdsBus, IdOutcome::No),
                (IdStep::ProbeMode09Support, IdOutcome::No),
                (IdStep::CheckOemEcuIdSource, IdOutcome::No),
                (IdStep::ProbeCompositeFingerprint, IdOutcome::Next),
                (IdStep::MatchGarage, IdOutcome::NoMatch),
            ]),
            visited: Vec::new(),
        };
        let end = run_identification_flow(&FLOW, &mut h);
        assert_eq!(end, IdStep::PromptNewOrLink);
        assert_eq!(
            h.visited,
            vec![
                IdStep::Start,
                IdStep::CheckDedicatedAdapter,
                IdStep::ProbeObdVin,
                IdStep::CheckObdVin,
                IdStep::CheckUdsBus,
                IdStep::ProbeMode09Support,
                IdStep::CheckOemEcuIdSource,
                IdStep::ProbeCompositeFingerprint,
                IdStep::MatchGarage,
                IdStep::PromptNewOrLink,
            ]
        );

        const ALT_NODES: &[FlowNode] = &[
            FlowNode {
                step: IdStep::Start,
                node: "start",
                category: StepCategory::Start,
                style: NodeStyle::Oval,
                label: "Start",
                section: "",
                terminal: false,
            },
            FlowNode {
                step: IdStep::ProbeEcuSerial,
                node: "probe_ecu_serial",
                category: StepCategory::SkipIfHit,
                style: NodeStyle::Box,
                label: "Serial first",
                section: "",
                terminal: false,
            },
            FlowNode {
                step: IdStep::ProbeObdVin,
                node: "probe_obd_vin",
                category: StepCategory::Concrete,
                style: NodeStyle::Box,
                label: "VIN second",
                section: "",
                terminal: false,
            },
            FlowNode {
                step: IdStep::SelectObdVin,
                node: "select_obd_vin",
                category: StepCategory::Concrete,
                style: NodeStyle::BoxGreen,
                label: "Done",
                section: "",
                terminal: true,
            },
        ];
        const ALT_EDGES: &[Transition] = &[
            Transition {
                from: IdStep::Start,
                outcome: IdOutcome::Next,
                to: IdStep::ProbeEcuSerial,
                label: "",
                skips: &[],
            },
            Transition {
                from: IdStep::ProbeEcuSerial,
                outcome: IdOutcome::Next,
                to: IdStep::ProbeObdVin,
                label: "",
                skips: &[],
            },
            Transition {
                from: IdStep::ProbeObdVin,
                outcome: IdOutcome::Next,
                to: IdStep::SelectObdVin,
                label: "",
                skips: &[],
            },
        ];
        let alt = Flow {
            nodes: ALT_NODES,
            edges: ALT_EDGES,
        };
        let mut h2 = Scripted {
            outcomes: HashMap::from([
                (IdStep::Start, IdOutcome::Next),
                (IdStep::ProbeEcuSerial, IdOutcome::Next),
                (IdStep::ProbeObdVin, IdOutcome::Next),
            ]),
            visited: Vec::new(),
        };
        assert_eq!(run_identification_flow(&alt, &mut h2), IdStep::SelectObdVin);
        assert_eq!(
            h2.visited,
            vec![
                IdStep::Start,
                IdStep::ProbeEcuSerial,
                IdStep::ProbeObdVin,
                IdStep::SelectObdVin,
            ]
        );
        let alt_dot = render_dot(&alt);
        assert!(alt_dot.contains("start -> probe_ecu_serial"));
        assert!(alt_dot.contains("probe_ecu_serial -> probe_obd_vin"));
    }
}

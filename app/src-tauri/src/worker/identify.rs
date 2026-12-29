//! Connect-time vehicle identification decision flow.
//!
//! `FLOW` is the single source of truth: `run_identification_flow()` walks
//! `FLOW` at runtime, and `render_dot(&FLOW)` serialises the exact same table
//! into `docs/vehicle-identification-flow.dot`. A unit test asserts that
//! `render_dot(&FLOW)` matches the checked-in `.dot` file byte for byte.
use std::fmt::Write as _;

/// Every step in the connect-time identification flow.
/// Semantic names with no step numbers so reordering steps never leaves stale
/// numbers behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum IdStep {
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

#[cfg_attr(not(test), allow(dead_code))]
impl IdStep {
    pub(crate) const fn as_str(self) -> &'static str {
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
pub(crate) enum StepCategory {
    Start,
    Gate,
    Concrete,
    SkipIfHit,
    Narrow,
    Prompt,
}

#[cfg_attr(not(test), allow(dead_code))]
impl StepCategory {
    pub(crate) const fn as_str(self) -> &'static str {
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
pub(crate) enum IdOutcome {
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

#[cfg_attr(not(test), allow(dead_code))]
impl IdOutcome {
    pub(crate) const fn as_str(self) -> &'static str {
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
pub(crate) enum NodeStyle {
    Oval,
    Diamond,
    Box,
    BoxGreen,
    BoxOrange,
    BoxYellow,
    BoxBlue,
}

#[cfg_attr(not(test), allow(dead_code))]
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

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct FlowNode {
    pub step: IdStep,
    pub node: &'static str,
    pub category: StepCategory,
    pub style: NodeStyle,
    pub label: &'static str,
    pub section: &'static str,
    pub terminal: bool,
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct Transition {
    pub from: IdStep,
    pub outcome: IdOutcome,
    pub to: IdStep,
    pub label: &'static str,
    pub skips: &'static [IdStep],
}

pub(crate) struct Flow {
    pub nodes: &'static [FlowNode],
    pub edges: &'static [Transition],
}

impl Flow {
    pub(crate) fn node(&self, step: IdStep) -> Option<&FlowNode> {
        self.nodes.iter().find(|n| n.step == step)
    }

    pub(crate) fn next(&self, from: IdStep, outcome: IdOutcome) -> Option<&Transition> {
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
pub(crate) static FLOW: Flow = Flow {
    nodes: NODES,
    edges: EDGES,
};

/// Executes individual steps of a `Flow`. The ordering and branching live
/// strictly in `Flow.edges`, not in the handler.
pub(crate) trait FlowHandler {
    fn run_step(&mut self, step: IdStep) -> IdOutcome;
    fn finish(&mut self, _terminal: IdStep) {}
}

/// Walks `flow` from `IdStep::Start` until a terminal step is reached.
pub(crate) fn run_identification_flow<H: FlowHandler>(flow: &Flow, handler: &mut H) -> IdStep {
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
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn render_dot(flow: &Flow) -> String {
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

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::garage::{AdapterKey, CarFingerprint};

/// Minimal snapshot of a saved Garage car passed from the UI to the backend
/// so `run_identification_flow()` can walk the entire `FLOW` end-to-end.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GarageSnapshotCar {
    pub id: String,
    pub vin: String,
    /// "manual" when the owner typed the VIN. Such a VIN is not a match key.
    pub vin_source: String,
    pub name: String,
    pub fingerprint: Option<CarFingerprint>,
    pub dedicated_adapters: Vec<AdapterKey>,
}

/// Result of running `FLOW` end-to-end.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct IdentificationResult {
    /// "selected" | "chooseNewOrLink" | "chooseAmong" | "confirmMovedAdapter"
    pub outcome: String,
    /// Selected car id (when outcome == "selected"), or matched car id for confirmMovedAdapter.
    pub car_id: String,
    pub vin: String,
    pub fingerprint: CarFingerprint,
    pub candidates: Vec<String>,
    pub adapter_mismatch: bool,
    pub adapter: Option<AdapterKey>,
    #[serde(skip)]
    pub terminal: Option<IdStep>,
}

/// Hardware / protocol probe interface used by `IdentifyRunner`.
/// Implemented for live `Obd2`/`Elm327` connections and for scripted unit tests.
pub(crate) trait IdProbe {
    fn is_can(&self) -> bool;
    fn protocol_id(&self) -> String;
    fn supported_pids(&mut self) -> BTreeSet<i32>;
    fn pid_bitmaps(&mut self) -> Vec<String>;
    fn ecu_addresses(&self) -> Vec<String>;
    /// Returns `(vin, vin_source)`. Empty vin means not answered.
    fn read_standard_vin(&mut self) -> (String, String);
    fn read_uds_vin(&mut self) -> String;
    fn read_ecu_serial(&mut self) -> String;
    /// Queries 0900 once and returns the supported Mode 09 InfoType ids.
    fn read_mode09_supported(&mut self) -> BTreeSet<u8>;
    fn read_calid(&mut self) -> String;
    fn read_cvn(&mut self) -> String;
    fn read_ecu_name(&mut self) -> String;
    fn has_oem_build_id_source(&self) -> bool;
    /// Returns `(part_number, software_version, hardware_version)`.
    fn read_oem_build_ids(&mut self) -> (String, String, String);
    /// Mode 01 PID 01 static supported-monitor names (sorted) + compression_ignition flag.
    /// Live readiness completion bits are intentionally excluded.
    fn read_status_static(&mut self) -> Option<(Vec<String>, bool)>;
    /// Reads a single raw byte from a Mode 01 PID (0x13, 0x1D, 0x1C, 0x51).
    fn read_raw_pid_byte(&mut self, pid: u8) -> Option<u8>;
}

/// Compares two fingerprints using only fields both sides have.
/// Strength of a fingerprint comparison between a saved car and the current read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FingerprintMatch {
    /// At least one shared field differed, or zero fields were shared.
    NoMatch,
    /// Shared fields agree, but only on weak fields while at least one side has
    /// stronger tier fields (serial, CALID/CVN, build ID, or extended composite)
    /// that were not shared. Must prompt for confirmation instead of auto-selecting.
    WeakCandidate,
    /// Shared fields agree at the strongest tier available.
    Strong,
}

/// The same control units in any order: the Garage joins those of several
/// visits in the order they were seen.
fn same_units(a: &[String], b: &[String]) -> bool {
    a.iter().all(|unit| b.contains(unit)) && b.iter().all(|unit| a.contains(unit))
}

fn has_strong_fields(fp: &CarFingerprint) -> bool {
    !fp.ecu_serial.is_empty()
        || !fp.calid.is_empty()
        || !fp.cvn.is_empty()
        || !fp.part_number.is_empty()
        || !fp.software_version.is_empty()
        || !fp.hardware_version.is_empty()
}

fn has_extended_composite(fp: &CarFingerprint) -> bool {
    !fp.supported_monitors.is_empty()
        || fp.compression_ignition.is_some()
        || !fp.o2_layout.is_empty()
        || fp.obd_standard.is_some()
        || fp.fuel_type.is_some()
        || !fp.ecu_name.is_empty()
}

/// Compares two fingerprints, distinguishing strong matches from weak-only candidates.
pub(crate) fn fingerprint_match(saved: &CarFingerprint, seen: &CarFingerprint) -> FingerprintMatch {
    let mut compared = 0usize;
    let mut strong_compared = 0usize;
    let mut extended_compared = 0usize;

    macro_rules! cmp_str {
        ($field:ident, $tier:expr) => {
            if !saved.$field.is_empty() && !seen.$field.is_empty() {
                compared += 1;
                if saved.$field != seen.$field {
                    return FingerprintMatch::NoMatch;
                }
                if $tier == 2 {
                    strong_compared += 1;
                } else if $tier == 1 {
                    extended_compared += 1;
                }
            }
        };
    }
    macro_rules! cmp_vec {
        ($field:ident, $tier:expr) => {
            if !saved.$field.is_empty() && !seen.$field.is_empty() {
                compared += 1;
                if saved.$field != seen.$field {
                    return FingerprintMatch::NoMatch;
                }
                if $tier == 1 {
                    extended_compared += 1;
                }
            }
        };
    }
    macro_rules! cmp_opt {
        ($field:ident, $tier:expr) => {
            if let (Some(a), Some(b)) = (saved.$field, seen.$field) {
                compared += 1;
                if a != b {
                    return FingerprintMatch::NoMatch;
                }
                if $tier == 1 {
                    extended_compared += 1;
                }
            }
        };
    }

    cmp_str!(ecu_serial, 2);
    cmp_str!(calid, 2);
    cmp_str!(cvn, 2);
    cmp_str!(part_number, 2);
    cmp_str!(software_version, 2);
    cmp_str!(hardware_version, 2);
    cmp_vec!(pid_bitmaps, 0);
    if !saved.ecu_addresses.is_empty() && !seen.ecu_addresses.is_empty() {
        compared += 1;
        if !same_units(&saved.ecu_addresses, &seen.ecu_addresses) {
            return FingerprintMatch::NoMatch;
        }
    }
    cmp_vec!(supported_monitors, 1);
    cmp_opt!(compression_ignition, 1);
    cmp_str!(o2_layout, 1);
    cmp_str!(protocol, 0);
    cmp_opt!(obd_standard, 1);
    cmp_opt!(fuel_type, 1);
    cmp_str!(ecu_name, 1);

    if compared == 0 {
        return FingerprintMatch::NoMatch;
    }
    // Half of all cars speak the same protocol. When nothing else could be
    // compared (the link broke off), that names no car.
    let same_protocol = !saved.protocol.is_empty() && !seen.protocol.is_empty();
    if compared == usize::from(same_protocol) {
        return FingerprintMatch::WeakCandidate;
    }
    if has_strong_fields(saved) || has_strong_fields(seen) {
        return if strong_compared > 0 {
            FingerprintMatch::Strong
        } else {
            FingerprintMatch::WeakCandidate
        };
    }
    if (has_extended_composite(saved) || has_extended_composite(seen)) && extended_compared == 0 {
        return FingerprintMatch::WeakCandidate;
    }
    FingerprintMatch::Strong
}

/// Returns true only for a strong fingerprint match eligible for automatic selection.
#[cfg(test)]
pub(crate) fn fingerprint_matches(saved: &CarFingerprint, seen: &CarFingerprint) -> bool {
    fingerprint_match(saved, seen) == FingerprintMatch::Strong
}

/// Cheap sanity check for a Dedicated adapter: only fields stored for the
/// pinned car are compared, and any contradiction rejects the dedicated match
/// so the adapter never overrides the vehicle's own signals.
pub(crate) fn cheap_checks_agree(
    pinned: &GarageSnapshotCar,
    vin_if_any: &str,
    protocol: &str,
    pid_bitmaps: &[String],
) -> bool {
    if !vin_if_any.is_empty() {
        // A car that reports a VIN disagrees with a VIN-less pinned car or a different VIN.
        // A VIN the owner typed is compared like any stored VIN: it is not a match key,
        // but a different reported VIN still shows that the adapter moved to another car.
        if pinned.vin.is_empty() || !pinned.vin.eq_ignore_ascii_case(vin_if_any) {
            return false;
        }
    }
    if let Some(fp) = &pinned.fingerprint {
        if !fp.protocol.is_empty() && !protocol.is_empty() && fp.protocol != protocol {
            return false;
        }
        // Compare every bitmap slot both sides answered; an empty slot is not an answer.
        if fp
            .pid_bitmaps
            .iter()
            .zip(pid_bitmaps)
            .any(|(saved, seen)| !saved.is_empty() && !seen.is_empty() && saved != seen)
        {
            return false;
        }
    }
    true
}

/// Walks `FLOW` using an `IdProbe` and the saved Garage snapshot.
pub(crate) struct IdentifyRunner<'a, P: IdProbe> {
    probe: &'a mut P,
    garage: &'a [GarageSnapshotCar],
    adapter: Option<AdapterKey>,
    dedicated_car_id: Option<String>,
    adapter_mismatch: bool,
    standard_vin_read: bool,
    uds_vin_read: bool,
    vin: String,
    fingerprint: CarFingerprint,
    mode09_types: BTreeSet<u8>,
    candidates: Vec<String>,
    result: IdentificationResult,
}

impl<'a, P: IdProbe> IdentifyRunner<'a, P> {
    pub(crate) fn new(
        probe: &'a mut P,
        garage: &'a [GarageSnapshotCar],
        adapter: Option<AdapterKey>,
    ) -> Self {
        Self {
            probe,
            garage,
            adapter,
            dedicated_car_id: None,
            adapter_mismatch: false,
            standard_vin_read: false,
            uds_vin_read: false,
            vin: String::new(),
            fingerprint: CarFingerprint::default(),
            mode09_types: BTreeSet::new(),
            candidates: Vec::new(),
            result: IdentificationResult::default(),
        }
    }

    pub(crate) fn run(mut self) -> IdentificationResult {
        run_identification_flow(&FLOW, &mut self);
        self.result
    }

    fn ensure_standard_vin(&mut self) {
        if !self.standard_vin_read {
            self.standard_vin_read = true;
            let (vin, source) = self.probe.read_standard_vin();
            let clean = vin.trim().to_ascii_uppercase();
            if !clean.is_empty() {
                self.vin = clean;
                self.fingerprint.vin_source = source;
            }
        }
    }

    fn ensure_uds_vin(&mut self) {
        if !self.uds_vin_read {
            self.uds_vin_read = true;
            let vin = self.probe.read_uds_vin().trim().to_ascii_uppercase();
            if !vin.is_empty() {
                self.vin = vin;
                self.fingerprint.vin_source = "22F190".into();
            }
        }
    }

    fn find_car(&self, id: &str) -> Option<&GarageSnapshotCar> {
        self.garage
            .iter()
            .find(|c| c.id == id || (!c.vin.is_empty() && c.vin_source != "manual" && c.vin == id))
    }

    fn find_by_vin(&self, vin: &str) -> Option<&GarageSnapshotCar> {
        self.garage.iter().find(|c| {
            !c.vin.is_empty() && c.vin_source != "manual" && c.vin.eq_ignore_ascii_case(vin)
        })
    }
}

impl<P: IdProbe> FlowHandler for IdentifyRunner<'_, P> {
    fn run_step(&mut self, step: IdStep) -> IdOutcome {
        match step {
            IdStep::Start => {
                self.fingerprint.protocol = self.probe.protocol_id();
                self.fingerprint.pid_bitmaps = self.probe.pid_bitmaps();
                self.fingerprint.ecu_addresses = self.probe.ecu_addresses();
                IdOutcome::Next
            }
            IdStep::CheckDedicatedAdapter => {
                if let Some(ref key) = self.adapter
                    && key.is_valid()
                    && let Some(car) = self
                        .garage
                        .iter()
                        .find(|c| c.dedicated_adapters.iter().any(|a| a == key))
                {
                    let id = if car.id.is_empty() {
                        car.vin.clone()
                    } else {
                        car.id.clone()
                    };
                    self.dedicated_car_id = Some(id);
                    return IdOutcome::Yes;
                }
                IdOutcome::No
            }
            IdStep::CheckDedicatedAgreement => {
                self.ensure_standard_vin();
                if self.vin.is_empty() && self.probe.is_can() {
                    self.ensure_uds_vin();
                }
                let pinned = self
                    .dedicated_car_id
                    .as_deref()
                    .and_then(|id| self.find_car(id));
                match pinned {
                    Some(car)
                        if cheap_checks_agree(
                            car,
                            &self.vin,
                            &self.fingerprint.protocol,
                            &self.fingerprint.pid_bitmaps,
                        ) =>
                    {
                        IdOutcome::Agrees
                    }
                    _ => IdOutcome::Contradicts,
                }
            }
            IdStep::FlagAdapterMismatch => {
                self.adapter_mismatch = true;
                IdOutcome::Next
            }
            IdStep::ProbeObdVin => {
                self.ensure_standard_vin();
                IdOutcome::Next
            }
            IdStep::CheckObdVin => {
                if self.vin.is_empty() {
                    IdOutcome::Empty
                } else {
                    IdOutcome::Answered
                }
            }
            IdStep::CheckUdsBus => {
                if self.probe.is_can() {
                    IdOutcome::Yes
                } else {
                    IdOutcome::No
                }
            }
            IdStep::ProbeUdsVin => {
                self.ensure_uds_vin();
                IdOutcome::Next
            }
            IdStep::CheckUdsVin => {
                if self.vin.is_empty() {
                    IdOutcome::Empty
                } else {
                    IdOutcome::Answered
                }
            }
            IdStep::ProbeEcuSerial => {
                let serial = self.probe.read_ecu_serial().trim().to_string();
                if !serial.is_empty() {
                    self.fingerprint.ecu_serial = serial;
                }
                IdOutcome::Next
            }
            IdStep::CheckEcuSerial => {
                if self.fingerprint.ecu_serial.is_empty() {
                    IdOutcome::Empty
                } else {
                    IdOutcome::Answered
                }
            }
            IdStep::ProbeMode09Support => {
                self.mode09_types = self.probe.read_mode09_supported();
                if self.mode09_types.contains(&0x04) || self.mode09_types.contains(&0x06) {
                    IdOutcome::Yes
                } else {
                    IdOutcome::No
                }
            }
            IdStep::ProbeCalidCvn => {
                if self.mode09_types.contains(&0x04) {
                    self.fingerprint.calid = self.probe.read_calid().trim().to_string();
                }
                if self.mode09_types.contains(&0x06) {
                    self.fingerprint.cvn = self.probe.read_cvn().trim().to_string();
                }
                IdOutcome::Next
            }
            IdStep::CheckCalidCvn => {
                if self.fingerprint.calid.is_empty() && self.fingerprint.cvn.is_empty() {
                    IdOutcome::Empty
                } else {
                    IdOutcome::Answered
                }
            }
            IdStep::CheckOemEcuIdSource => {
                if self.probe.has_oem_build_id_source() {
                    IdOutcome::Yes
                } else {
                    IdOutcome::No
                }
            }
            IdStep::ProbeOemEcuIds => {
                let (part, sw, hw) = self.probe.read_oem_build_ids();
                self.fingerprint.part_number = part.trim().to_string();
                self.fingerprint.software_version = sw.trim().to_string();
                self.fingerprint.hardware_version = hw.trim().to_string();
                IdOutcome::Next
            }
            IdStep::CheckOemEcuIds => {
                if self.fingerprint.part_number.is_empty()
                    && self.fingerprint.software_version.is_empty()
                    && self.fingerprint.hardware_version.is_empty()
                {
                    IdOutcome::Empty
                } else {
                    IdOutcome::Answered
                }
            }
            IdStep::ProbeCompositeFingerprint => {
                let pids = self.probe.supported_pids();
                if pids.contains(&0x01)
                    && let Some((monitors, ci)) = self.probe.read_status_static()
                {
                    self.fingerprint.supported_monitors =
                        crate::garage::sorted_monitor_keys(&monitors);
                    self.fingerprint.compression_ignition = Some(ci);
                }
                if pids.contains(&0x13) {
                    if let Some(byte) = self.probe.read_raw_pid_byte(0x13) {
                        self.fingerprint.o2_layout = format!("13:{byte:02X}");
                    }
                } else if pids.contains(&0x1D)
                    && let Some(byte) = self.probe.read_raw_pid_byte(0x1D)
                {
                    self.fingerprint.o2_layout = format!("1D:{byte:02X}");
                }
                if pids.contains(&0x1C) {
                    self.fingerprint.obd_standard = self.probe.read_raw_pid_byte(0x1C);
                }
                if pids.contains(&0x51) {
                    self.fingerprint.fuel_type = self.probe.read_raw_pid_byte(0x51);
                }
                if self.mode09_types.contains(&0x0A) {
                    self.fingerprint.ecu_name = self.probe.read_ecu_name().trim().to_string();
                }
                IdOutcome::Next
            }
            IdStep::MatchGarage => {
                let mut strong = Vec::new();
                let mut weak = Vec::new();
                for c in self.garage {
                    let Some(fp) = c.fingerprint.as_ref() else {
                        continue;
                    };
                    let id = if c.id.is_empty() {
                        c.vin.clone()
                    } else {
                        c.id.clone()
                    };
                    match fingerprint_match(fp, &self.fingerprint) {
                        FingerprintMatch::Strong => strong.push(id),
                        FingerprintMatch::WeakCandidate => weak.push(id),
                        FingerprintMatch::NoMatch => {}
                    }
                }
                if !strong.is_empty() {
                    self.candidates = strong;
                    if self.candidates.len() == 1 {
                        IdOutcome::OneMatch
                    } else {
                        IdOutcome::Tie
                    }
                } else if !weak.is_empty() {
                    // Weak-only matches require confirmation rather than automatic selection.
                    self.candidates = weak;
                    IdOutcome::Tie
                } else {
                    self.candidates.clear();
                    IdOutcome::NoMatch
                }
            }
            IdStep::CheckSingleMatchAdapter => {
                let matched = self.candidates.first().map(String::as_str).unwrap_or("");
                if let Some(ref pinned) = self.dedicated_car_id
                    && pinned != matched
                {
                    IdOutcome::Yes
                } else {
                    IdOutcome::No
                }
            }
            IdStep::CheckTieAdapter => {
                if !self.adapter_mismatch
                    && let Some(ref pinned) = self.dedicated_car_id
                    && self.candidates.iter().any(|c| c == pinned)
                {
                    IdOutcome::Yes
                } else {
                    IdOutcome::No
                }
            }
            terminal => {
                eprintln!("identify: run_step called on terminal step {:?}", terminal);
                IdOutcome::Next
            }
        }
    }

    fn finish(&mut self, terminal: IdStep) {
        let (mut outcome, mut car_id) = match terminal {
            IdStep::SelectDedicated => (
                "selected".to_string(),
                self.dedicated_car_id.clone().unwrap_or_default(),
            ),
            IdStep::SelectObdVin | IdStep::SelectUdsVin => {
                let id = self
                    .find_by_vin(&self.vin)
                    .map(|c| {
                        if c.id.is_empty() {
                            c.vin.clone()
                        } else {
                            c.id.clone()
                        }
                    })
                    .unwrap_or_else(|| self.vin.clone());
                ("selected".to_string(), id)
            }
            IdStep::SelectEcuSerial => {
                let matched = self.garage.iter().find(|c| {
                    c.fingerprint.as_ref().is_some_and(|fp| {
                        !fp.ecu_serial.is_empty() && fp.ecu_serial == self.fingerprint.ecu_serial
                    })
                });
                match matched {
                    Some(car) => {
                        let id = if car.id.is_empty() {
                            car.vin.clone()
                        } else {
                            car.id.clone()
                        };
                        ("selected".to_string(), id)
                    }
                    None => ("chooseNewOrLink".to_string(), String::new()),
                }
            }
            IdStep::SelectMatch => (
                "selected".to_string(),
                self.candidates.first().cloned().unwrap_or_default(),
            ),
            IdStep::SelectTieDedicated => (
                "selected".to_string(),
                self.dedicated_car_id.clone().unwrap_or_default(),
            ),
            IdStep::ConfirmAdapterMoved => (
                "confirmMovedAdapter".to_string(),
                self.candidates.first().cloned().unwrap_or_default(),
            ),
            IdStep::PromptNewOrLink => ("chooseNewOrLink".to_string(), String::new()),
            IdStep::PromptPick => ("chooseAmong".to_string(), String::new()),
            other => {
                eprintln!("identify: finish called on non-terminal step {:?}", other);
                ("chooseNewOrLink".to_string(), String::new())
            }
        };
        // Common case: one saved car and one adapter. When identification
        // cannot name the car (no match, or only a weak match) and the one
        // saved car does not contradict what the connected car reports, and
        // the adapter is not a dedicated adapter that looked moved, select
        // that car instead of asking. With several saved cars the prompt stays.
        if (outcome == "chooseNewOrLink" || outcome == "chooseAmong")
            && !self.adapter_mismatch
            && self.garage.len() == 1
        {
            let only = &self.garage[0];
            if !saved_car_contradicts(only, &self.vin, &self.fingerprint) {
                let id = if only.id.is_empty() {
                    only.vin.clone()
                } else {
                    only.id.clone()
                };
                if !id.is_empty() {
                    outcome = "selected".to_string();
                    car_id = id;
                }
            }
        }
        self.result = IdentificationResult {
            outcome,
            car_id,
            vin: self.vin.clone(),
            fingerprint: self.fingerprint.clone(),
            candidates: self.candidates.clone(),
            adapter_mismatch: self.adapter_mismatch,
            adapter: self.adapter.clone(),
            terminal: Some(terminal),
        };
    }
}

/// True when a saved car disagrees with the connected car on a field both
/// have: a detected VIN, or any fingerprint field. A field missing on either
/// side is not a disagreement. A VIN the owner typed is compared like any
/// stored VIN. A car that has told its VIN before and has no fingerprint
/// disagrees with a car that tells none: nothing else could tell them apart.
fn saved_car_contradicts(saved: &GarageSnapshotCar, vin: &str, seen: &CarFingerprint) -> bool {
    if !vin.is_empty() && !saved.vin.is_empty() && !saved.vin.eq_ignore_ascii_case(vin) {
        return true;
    }
    let Some(fp) = saved.fingerprint.as_ref() else {
        return vin.is_empty() && !saved.vin.is_empty() && saved.vin_source != "manual";
    };
    let strs = [
        (&fp.ecu_serial, &seen.ecu_serial),
        (&fp.calid, &seen.calid),
        (&fp.cvn, &seen.cvn),
        (&fp.part_number, &seen.part_number),
        (&fp.software_version, &seen.software_version),
        (&fp.hardware_version, &seen.hardware_version),
        (&fp.o2_layout, &seen.o2_layout),
        (&fp.protocol, &seen.protocol),
        (&fp.ecu_name, &seen.ecu_name),
    ];
    if strs
        .iter()
        .any(|(a, b)| !a.is_empty() && !b.is_empty() && a != b)
    {
        return true;
    }
    // Bitmap slots are positional (0100, 0120, ...): compare slot by slot.
    if fp
        .pid_bitmaps
        .iter()
        .zip(&seen.pid_bitmaps)
        .any(|(a, b)| !a.is_empty() && !b.is_empty() && a != b)
    {
        return true;
    }
    let other_units = !fp.ecu_addresses.is_empty()
        && !seen.ecu_addresses.is_empty()
        && !same_units(&fp.ecu_addresses, &seen.ecu_addresses);
    let other_monitors = !fp.supported_monitors.is_empty()
        && !seen.supported_monitors.is_empty()
        && fp.supported_monitors != seen.supported_monitors;
    if other_units || other_monitors {
        return true;
    }
    if fp.compression_ignition.is_some()
        && seen.compression_ignition.is_some()
        && fp.compression_ignition != seen.compression_ignition
    {
        return true;
    }
    if fp.obd_standard.is_some()
        && seen.obd_standard.is_some()
        && fp.obd_standard != seen.obd_standard
    {
        return true;
    }
    if fp.fuel_type.is_some() && seen.fuel_type.is_some() && fp.fuel_type != seen.fuel_type {
        return true;
    }
    false
}

/// Parses a Mode 09 0900 response into the set of supported InfoType ids.
pub(crate) fn parse_mode09_bitmap(result: &caruspex_link::ElmResult) -> BTreeSet<u8> {
    let mut types = BTreeSet::new();
    if !result.ok() {
        return types;
    }
    for msg in &result.messages {
        // Mode 09 0900 reply: [0x00, count?, b0, b1, b2, b3] or [0x00, b0, b1, b2, b3]
        let bytes = if msg.first() == Some(&0x00) {
            &msg[1..]
        } else {
            &msg[..]
        };
        let mask_bytes = if bytes.len() >= 5 && bytes[0] == 0x01 {
            &bytes[1..5]
        } else if bytes.len() >= 4 {
            &bytes[..4]
        } else {
            continue;
        };
        let mask = u32::from_be_bytes([mask_bytes[0], mask_bytes[1], mask_bytes[2], mask_bytes[3]]);
        for t in 1..=32u8 {
            if mask & (1u32 << (32 - u32::from(t))) != 0 {
                types.insert(t);
            }
        }
    }
    types
}

/// Live `IdProbe` backed by a connected `Elm327`.
pub(crate) struct LiveProbe<'a> {
    elm: &'a mut caruspex_link::Elm327,
    network_vin: &'a str,
    bitmaps_loaded: bool,
    supported_pids: BTreeSet<i32>,
    pid_bitmaps: Vec<String>,
    ecu_addresses: Vec<String>,
    mode09_cache: Option<BTreeSet<u8>>,
    identity_cache: Option<caruspex_protocols::obd2::VehicleIdentity>,
}

impl<'a> LiveProbe<'a> {
    pub(crate) fn new(elm: &'a mut caruspex_link::Elm327, network_vin: &'a str) -> Self {
        Self {
            elm,
            network_vin,
            bitmaps_loaded: false,
            supported_pids: BTreeSet::new(),
            pid_bitmaps: Vec::new(),
            ecu_addresses: Vec::new(),
            mode09_cache: None,
            identity_cache: None,
        }
    }

    pub(crate) fn into_supported_pids(self) -> BTreeSet<i32> {
        self.supported_pids
    }

    fn ensure_identity(&mut self) -> &caruspex_protocols::obd2::VehicleIdentity {
        self.identity_cache
            .get_or_insert_with(|| caruspex_protocols::Obd2::new(self.elm).read_identity())
    }

    fn ensure_bitmaps(&mut self) {
        if self.bitmaps_loaded {
            return;
        }
        self.bitmaps_loaded = true;
        if self.elm.without_obd() || self.elm.listen_only() {
            return;
        }
        let mut addrs = BTreeSet::new();
        for base in (0x00..=0xC0).step_by(0x20) {
            let result = self.elm.request(&format!("01{base:02X}"), 0x01, 5000);
            if !result.ok() || result.messages.is_empty() {
                break;
            }
            for src in &result.sources {
                if !src.is_empty() {
                    addrs.insert(src.clone());
                }
            }
            let mut merged = 0u32;
            let mut any = false;
            for message in &result.messages {
                let data = if message.first().map(|&b| i32::from(b)) == Some(base) {
                    &message[1..]
                } else {
                    &message[..]
                };
                if data.len() < 4 {
                    continue;
                }
                let mask = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
                merged |= mask;
                any = true;
                for i in 0..32 {
                    if mask & (1u32 << (31 - i)) != 0 {
                        self.supported_pids.insert(base + i + 1);
                    }
                }
            }
            if any {
                self.pid_bitmaps.push(format!("{merged:08X}"));
            }
            if merged & 1 == 0 {
                break;
            }
        }
        for marker in (0x20..=0xE0).step_by(0x20) {
            self.supported_pids.remove(&marker);
        }
        self.ecu_addresses = addrs.into_iter().collect();
    }

    fn engine_ecu(&self) -> caruspex_data::ecu_addresses::EcuDefinition {
        if self.elm.can_29bit() {
            caruspex_data::ecu_addresses::EcuDefinition {
                request: 0x18DA_10F1,
                response: 0x18DA_F110,
                extended29: true,
                extended_address: -1,
                ..Default::default()
            }
        } else {
            caruspex_data::ecu_addresses::EcuDefinition {
                request: 0x7E0,
                response: 0x7E8,
                extended29: false,
                extended_address: -1,
                ..Default::default()
            }
        }
    }

    fn read_uds_did(&mut self, did: u16) -> String {
        if !self.elm.is_can() || self.elm.without_obd() || self.elm.listen_only() {
            return String::new();
        }
        let ecu = self.engine_ecu();
        let mut uds = caruspex_protocols::uds::Uds::new(self.elm);
        if uds.select(&ecu).is_err() {
            return String::new();
        }
        let hi = (did >> 8) as u8;
        let lo = (did & 0xFF) as u8;
        let Ok(resp) = uds.request(&[0x22, hi, lo], 2000) else {
            return String::new();
        };
        if resp.len() < 2 || resp[0] != hi || resp[1] != lo {
            return String::new();
        }
        resp[2..]
            .iter()
            .filter(|&&b| (0x20..0x7F).contains(&b))
            .map(|&b| b as char)
            .collect::<String>()
            .trim()
            .to_string()
    }
}

impl IdProbe for LiveProbe<'_> {
    fn is_can(&self) -> bool {
        self.elm.is_can()
    }

    fn protocol_id(&self) -> String {
        let p = self.elm.protocol_id();
        if p == '0' {
            String::new()
        } else {
            p.to_string()
        }
    }

    fn supported_pids(&mut self) -> BTreeSet<i32> {
        self.ensure_bitmaps();
        self.supported_pids.clone()
    }

    fn pid_bitmaps(&mut self) -> Vec<String> {
        self.ensure_bitmaps();
        self.pid_bitmaps.clone()
    }

    fn ecu_addresses(&self) -> Vec<String> {
        self.ecu_addresses.clone()
    }

    fn read_standard_vin(&mut self) -> (String, String) {
        if self.elm.without_obd() {
            return (self.network_vin.to_string(), "enet".into());
        }
        let source = if self.elm.listen_only() {
            "tesla"
        } else {
            "0902"
        };
        let vin = caruspex_protocols::Obd2::new(self.elm).read_vin();
        if !vin.trim().is_empty() {
            return (vin, source.into());
        }
        if !self.network_vin.trim().is_empty() {
            return (self.network_vin.to_string(), "enet".into());
        }
        (String::new(), String::new())
    }

    fn read_uds_vin(&mut self) -> String {
        self.read_uds_did(0xF190)
    }

    fn read_ecu_serial(&mut self) -> String {
        self.read_uds_did(0xF18C)
    }

    fn read_mode09_supported(&mut self) -> BTreeSet<u8> {
        if let Some(ref cached) = self.mode09_cache {
            return cached.clone();
        }
        if self.elm.without_obd() || self.elm.listen_only() {
            return BTreeSet::new();
        }
        let res = self.elm.request("0900", 0x09, 6000);
        let types = parse_mode09_bitmap(&res);
        self.mode09_cache = Some(types.clone());
        types
    }

    fn read_calid(&mut self) -> String {
        self.ensure_identity().calibration_id.clone()
    }

    fn read_cvn(&mut self) -> String {
        self.ensure_identity().calibration_verification.clone()
    }

    fn read_ecu_name(&mut self) -> String {
        self.ensure_identity().ecu_name.clone()
    }

    fn has_oem_build_id_source(&self) -> bool {
        self.elm.is_can() && !self.elm.without_obd() && !self.elm.listen_only()
    }

    fn read_oem_build_ids(&mut self) -> (String, String, String) {
        if !self.has_oem_build_id_source() {
            return (String::new(), String::new(), String::new());
        }
        let ecu = self.engine_ecu();
        let mut uds = caruspex_protocols::uds::Uds::new(self.elm);
        if uds.select(&ecu).is_err() {
            return (String::new(), String::new(), String::new());
        }
        let info = uds.read_info();
        (
            info.part_number,
            info.software_version,
            info.hardware_version,
        )
    }

    fn read_status_static(&mut self) -> Option<(Vec<String>, bool)> {
        if self.elm.without_obd() || self.elm.listen_only() {
            return None;
        }
        let st = caruspex_protocols::Obd2::new(self.elm).read_status();
        if !st.valid {
            return None;
        }
        let mut names: Vec<String> = st.readiness.into_iter().map(|r| r.name).collect();
        names.sort();
        names.dedup();
        Some((names, st.compression_ignition))
    }

    fn read_raw_pid_byte(&mut self, pid: u8) -> Option<u8> {
        if self.elm.without_obd() || self.elm.listen_only() {
            return None;
        }
        let res = self.elm.request(&format!("01{pid:02X}"), 0x01, 4000);
        if !res.ok() {
            return None;
        }
        let msg = res.messages.first()?;
        let data = if msg.first() == Some(&pid) {
            &msg[1..]
        } else {
            &msg[..]
        };
        data.first().copied()
    }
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

    #[derive(Default)]
    struct MockProbe {
        can: bool,
        protocol: String,
        pids: BTreeSet<i32>,
        bitmaps: Vec<String>,
        addrs: Vec<String>,
        std_vin: (String, String),
        uds_vin: String,
        ecu_serial: String,
        mode09: BTreeSet<u8>,
        calid: String,
        cvn: String,
        ecu_name: String,
        oem_source: bool,
        oem_ids: (String, String, String),
        status_static: Option<(Vec<String>, bool)>,
        raw_pids: HashMap<u8, u8>,
        log: Vec<String>,
    }

    impl IdProbe for MockProbe {
        fn is_can(&self) -> bool {
            self.can
        }
        fn protocol_id(&self) -> String {
            self.protocol.clone()
        }
        fn supported_pids(&mut self) -> BTreeSet<i32> {
            self.pids.clone()
        }
        fn pid_bitmaps(&mut self) -> Vec<String> {
            self.bitmaps.clone()
        }
        fn ecu_addresses(&self) -> Vec<String> {
            self.addrs.clone()
        }
        fn read_standard_vin(&mut self) -> (String, String) {
            self.log.push("0902".into());
            self.std_vin.clone()
        }
        fn read_uds_vin(&mut self) -> String {
            self.log.push("22F190".into());
            self.uds_vin.clone()
        }
        fn read_ecu_serial(&mut self) -> String {
            self.log.push("22F18C".into());
            self.ecu_serial.clone()
        }
        fn read_mode09_supported(&mut self) -> BTreeSet<u8> {
            self.log.push("0900".into());
            self.mode09.clone()
        }
        fn read_calid(&mut self) -> String {
            self.log.push("0904".into());
            self.calid.clone()
        }
        fn read_cvn(&mut self) -> String {
            self.log.push("0906".into());
            self.cvn.clone()
        }
        fn read_ecu_name(&mut self) -> String {
            self.log.push("090A".into());
            self.ecu_name.clone()
        }
        fn has_oem_build_id_source(&self) -> bool {
            self.oem_source
        }
        fn read_oem_build_ids(&mut self) -> (String, String, String) {
            self.log.push("OEM_BUILD_ID".into());
            self.oem_ids.clone()
        }
        fn read_status_static(&mut self) -> Option<(Vec<String>, bool)> {
            self.log.push("0101".into());
            self.status_static.clone()
        }
        fn read_raw_pid_byte(&mut self, pid: u8) -> Option<u8> {
            self.log.push(format!("01{pid:02X}"));
            self.raw_pids.get(&pid).copied()
        }
    }

    fn e350_probe() -> MockProbe {
        // 1999 Ford E-350 V10 (SAE J1850 PWM): 0100 = BF9FB910
        // Supported PIDs: 01, 03..09, 0C..11, 13..15, 18, 1C (no 0120+, no 011D, no 0151)
        let pids = [
            0x01, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x11,
            0x13, 0x14, 0x15, 0x18, 0x1C,
        ]
        .into_iter()
        .collect();
        MockProbe {
            can: false,
            protocol: "1".into(),
            pids,
            bitmaps: vec!["BF9FB910".into()],
            addrs: vec![],
            status_static: Some((vec!["Misfire".into(), "Fuel System".into()], false)),
            raw_pids: HashMap::from([(0x13, 0x33), (0x1C, 0x01)]),
            ..Default::default()
        }
    }

    #[test]
    fn sparse_j1850_e350_sends_only_gated_queries_and_matches_on_reconnect() {
        // First connect (empty garage, roaming):
        let mut probe = e350_probe();
        let res = IdentifyRunner::new(&mut probe, &[], None).run();
        assert_eq!(res.terminal, Some(IdStep::PromptNewOrLink));
        assert_eq!(res.outcome, "chooseNewOrLink");
        // Exact wire log: zero UDS 22F1xx, zero 0904/0906/090A, zero 011D, zero 0151.
        assert_eq!(probe.log, vec!["0902", "0900", "0101", "0113", "011C"]);
        assert_eq!(res.fingerprint.protocol, "1");
        assert_eq!(res.fingerprint.pid_bitmaps, vec!["BF9FB910"]);
        assert_eq!(res.fingerprint.o2_layout, "13:33");
        assert_eq!(res.fingerprint.obd_standard, Some(1));
        assert_eq!(res.fingerprint.fuel_type, None);

        // Save the car, reconnect with Roaming adapter -> exact 1 match:
        let saved = GarageSnapshotCar {
            id: "e350-uuid".into(),
            vin_source: String::new(),
            vin: String::new(),
            name: "1999 E-350".into(),
            fingerprint: Some(res.fingerprint.clone()),
            dedicated_adapters: vec![],
        };
        let mut probe2 = e350_probe();
        let res2 = IdentifyRunner::new(&mut probe2, &[saved], None).run();
        assert_eq!(res2.terminal, Some(IdStep::SelectMatch));
        assert_eq!(res2.outcome, "selected");
        assert_eq!(res2.car_id, "e350-uuid");
    }

    #[test]
    fn vin_car_stops_immediately_with_zero_extra_probes() {
        let mut probe = MockProbe {
            can: true,
            protocol: "6".into(),
            std_vin: ("WVWZZZ1JZ3W000001".into(), "0902".into()),
            ..Default::default()
        };
        let res = IdentifyRunner::new(&mut probe, &[], None).run();
        assert_eq!(res.terminal, Some(IdStep::SelectObdVin));
        assert_eq!(res.car_id, "WVWZZZ1JZ3W000001");
        assert_eq!(probe.log, vec!["0902"]);
    }

    #[test]
    fn can_uds_vin_skips_serial_mode09_and_composite() {
        let mut probe = MockProbe {
            can: true,
            protocol: "6".into(),
            uds_vin: "1FDXE40S0XHB12345".into(),
            ..Default::default()
        };
        let res = IdentifyRunner::new(&mut probe, &[], None).run();
        assert_eq!(res.terminal, Some(IdStep::SelectUdsVin));
        assert_eq!(res.vin, "1FDXE40S0XHB12345");
        assert_eq!(probe.log, vec!["0902", "22F190"]);
    }

    #[test]
    fn can_ecu_serial_matches_saved_car_and_skips_mode09() {
        let saved = GarageSnapshotCar {
            id: "car-ser".into(),
            vin_source: String::new(),
            vin: String::new(),
            name: "Track Car".into(),
            fingerprint: Some(CarFingerprint {
                ecu_serial: "SN-998877".into(),
                ..Default::default()
            }),
            dedicated_adapters: vec![],
        };
        let mut probe = MockProbe {
            can: true,
            protocol: "6".into(),
            ecu_serial: "SN-998877".into(),
            ..Default::default()
        };
        let res = IdentifyRunner::new(&mut probe, &[saved], None).run();
        assert_eq!(res.terminal, Some(IdStep::SelectEcuSerial));
        assert_eq!(res.outcome, "selected");
        assert_eq!(res.car_id, "car-ser");
        assert_eq!(probe.log, vec!["0902", "22F190", "22F18C"]);
    }

    #[test]
    fn mode09_calid_only_skips_cvn_oem_and_composite() {
        let mut probe = MockProbe {
            can: false,
            protocol: "3".into(),
            mode09: [0x04].into_iter().collect(),
            calid: "CAL12345".into(),
            oem_source: true,
            ..Default::default()
        };
        let res = IdentifyRunner::new(&mut probe, &[], None).run();
        assert_eq!(res.terminal, Some(IdStep::PromptNewOrLink));
        assert_eq!(probe.log, vec!["0902", "0900", "0904"]);
        assert_eq!(res.fingerprint.calid, "CAL12345");
    }

    #[test]
    fn dedicated_adapter_fast_matches_when_cheap_checks_agree() {
        let key = AdapterKey {
            kind: "ble".into(),
            device: "66:1E:11:F3:40:B6".into(),
        };
        let saved = GarageSnapshotCar {
            id: "e350-uuid".into(),
            vin_source: String::new(),
            vin: String::new(),
            name: "1999 E-350".into(),
            fingerprint: Some(CarFingerprint {
                protocol: "1".into(),
                pid_bitmaps: vec!["BF9FB910".into()],
                ..Default::default()
            }),
            dedicated_adapters: vec![key.clone()],
        };
        let mut probe = e350_probe();
        let res = IdentifyRunner::new(&mut probe, &[saved], Some(key)).run();
        assert_eq!(res.terminal, Some(IdStep::SelectDedicated));
        assert_eq!(res.outcome, "selected");
        assert_eq!(res.car_id, "e350-uuid");
        assert!(!res.adapter_mismatch);
        // Skipped 0900, 0101, 0113, 011C!
        assert_eq!(probe.log, vec!["0902"]);
    }

    #[test]
    fn dedicated_adapter_never_overrides_contradicting_vehicle_checks() {
        let key = AdapterKey {
            kind: "ble".into(),
            device: "66:1E:11:F3:40:B6".into(),
        };
        let van = GarageSnapshotCar {
            id: "e350-uuid".into(),
            vin_source: String::new(),
            vin: String::new(),
            name: "1999 E-350".into(),
            fingerprint: Some(CarFingerprint {
                protocol: "1".into(),
                pid_bitmaps: vec!["BF9FB910".into()],
                ..Default::default()
            }),
            dedicated_adapters: vec![key.clone()],
        };
        // Plugged the van's dedicated adapter into a CAN car with a VIN:
        let mut probe = MockProbe {
            can: true,
            protocol: "6".into(),
            bitmaps: vec!["BE3FA813".into()],
            std_vin: ("1HGCM56896A000001".into(), "0902".into()),
            ..Default::default()
        };
        let res = IdentifyRunner::new(&mut probe, &[van], Some(key)).run();
        assert!(res.adapter_mismatch);
        assert_eq!(res.terminal, Some(IdStep::SelectObdVin));
        assert_eq!(res.car_id, "1HGCM56896A000001");
        // 0902 was cached, not sent twice.
        assert_eq!(probe.log, vec!["0902"]);
    }

    #[test]
    fn tie_breaks_with_dedicated_adapter_and_prompts_when_roaming() {
        let fp = CarFingerprint {
            protocol: "1".into(),
            pid_bitmaps: vec!["BF9FB910".into()],
            o2_layout: "13:33".into(),
            obd_standard: Some(1),
            ..Default::default()
        };
        let key = AdapterKey {
            kind: "ble".into(),
            device: "66:1E:11:F3:40:B6".into(),
        };
        let van_a = GarageSnapshotCar {
            id: "van-a".into(),
            vin_source: String::new(),
            vin: String::new(),
            name: "Van A".into(),
            fingerprint: Some(fp.clone()),
            dedicated_adapters: vec![key.clone()],
        };
        let van_b = GarageSnapshotCar {
            id: "van-b".into(),
            vin_source: String::new(),
            vin: String::new(),
            name: "Van B".into(),
            fingerprint: Some(fp),
            dedicated_adapters: vec![],
        };
        // Roaming adapter -> prompts among both candidates:
        let mut p1 = e350_probe();
        let r1 = IdentifyRunner::new(&mut p1, &[van_a.clone(), van_b.clone()], None).run();
        assert_eq!(r1.terminal, Some(IdStep::PromptPick));
        assert_eq!(r1.outcome, "chooseAmong");
        assert_eq!(r1.candidates, vec!["van-a", "van-b"]);

        // Dedicated adapter bound to van-a -> selects van-a:
        let mut p2 = e350_probe();
        let r2 = IdentifyRunner::new(&mut p2, &[van_a, van_b], Some(key)).run();
        assert_eq!(r2.terminal, Some(IdStep::SelectDedicated));
        assert_eq!(r2.car_id, "van-a");
    }

    #[test]
    fn single_fingerprint_match_with_adapter_dedicated_to_other_car_asks_confirmation() {
        let key = AdapterKey {
            kind: "ble".into(),
            device: "66:1E:11:F3:40:B6".into(),
        };
        let honda = GarageSnapshotCar {
            id: "honda-id".into(),
            vin_source: String::new(),
            vin: "1HGCM56896A000001".into(),
            name: "Honda".into(),
            fingerprint: Some(CarFingerprint {
                protocol: "6".into(),
                pid_bitmaps: vec!["BE3FA813".into()],
                ..Default::default()
            }),
            dedicated_adapters: vec![key.clone()],
        };
        let van = GarageSnapshotCar {
            id: "e350-uuid".into(),
            vin_source: String::new(),
            vin: String::new(),
            name: "1999 E-350".into(),
            fingerprint: Some(CarFingerprint {
                protocol: "1".into(),
                pid_bitmaps: vec!["BF9FB910".into()],
                o2_layout: "13:33".into(),
                obd_standard: Some(1),
                ..Default::default()
            }),
            dedicated_adapters: vec![],
        };
        let mut probe = e350_probe();
        let res = IdentifyRunner::new(&mut probe, &[honda, van], Some(key)).run();
        assert!(res.adapter_mismatch);
        assert_eq!(res.terminal, Some(IdStep::ConfirmAdapterMoved));
        assert_eq!(res.outcome, "confirmMovedAdapter");
        assert_eq!(res.car_id, "e350-uuid");
    }

    fn pinned_car(
        vin: &str,
        vin_source: &str,
        fingerprint: Option<CarFingerprint>,
    ) -> GarageSnapshotCar {
        GarageSnapshotCar {
            id: "car-000000000001".into(),
            vin: vin.into(),
            vin_source: vin_source.into(),
            name: "Pinned".into(),
            fingerprint,
            dedicated_adapters: vec![],
        }
    }

    #[test]
    fn cheap_checks_compare_manual_vin_with_reported_vin() {
        let pinned = pinned_car("1FTNE24W0XHA00001", "manual", None);
        // The connected car reports a different VIN: the adapter moved.
        assert!(!cheap_checks_agree(
            &pinned,
            "1HGCM56896A000001",
            "6",
            &["BE3FA813".into()]
        ));
        // The connected car reports the VIN the owner typed: agreement is fine.
        assert!(cheap_checks_agree(
            &pinned,
            "1ftne24w0xha00001",
            "6",
            &["BE3FA813".into()]
        ));
        // No reported VIN: the manual VIN cannot contradict anything.
        assert!(cheap_checks_agree(&pinned, "", "6", &["BE3FA813".into()]));
    }

    #[test]
    fn cheap_checks_reject_reported_vin_for_pinned_car_without_vin() {
        let pinned = pinned_car(
            "",
            "",
            Some(CarFingerprint {
                protocol: "6".into(),
                pid_bitmaps: vec!["BE3FA813".into()],
                ..Default::default()
            }),
        );
        assert!(!cheap_checks_agree(
            &pinned,
            "1HGCM56896A000001",
            "6",
            &["BE3FA813".into()]
        ));
        assert!(cheap_checks_agree(&pinned, "", "6", &["BE3FA813".into()]));
    }

    #[test]
    fn cheap_checks_compare_every_shared_pid_bitmap() {
        let pinned = pinned_car(
            "",
            "",
            Some(CarFingerprint {
                protocol: "6".into(),
                pid_bitmaps: vec!["BE3FA813".into(), "80000001".into()],
                ..Default::default()
            }),
        );
        assert!(!cheap_checks_agree(
            &pinned,
            "",
            "6",
            &["BE3FA813".into(), "80000000".into()]
        ));
        assert!(cheap_checks_agree(
            &pinned,
            "",
            "6",
            &["BE3FA813".into(), "80000001".into()]
        ));
        // An empty slot on either side is not compared.
        assert!(cheap_checks_agree(
            &pinned,
            "",
            "6",
            &["BE3FA813".into(), String::new()]
        ));
    }

    #[test]
    fn dedicated_adapter_of_manual_vin_car_does_not_select_car_reporting_other_vin() {
        let key = AdapterKey {
            kind: "ble".into(),
            device: "66:1E:11:F3:40:B6".into(),
        };
        let mut van = pinned_car("1FTNE24W0XHA00001", "manual", None);
        van.dedicated_adapters = vec![key.clone()];
        let mut probe = MockProbe {
            can: true,
            protocol: "6".into(),
            bitmaps: vec!["BE3FA813".into()],
            std_vin: ("1HGCM56896A000001".into(), "0902".into()),
            ..Default::default()
        };
        let res = IdentifyRunner::new(&mut probe, &[van], Some(key)).run();
        assert_ne!(res.terminal, Some(IdStep::SelectDedicated));
        assert!(res.adapter_mismatch);
    }

    #[test]
    fn dedicated_adapter_on_can_checks_uds_vin_when_0902_is_empty() {
        let adapter = AdapterKey {
            kind: "ble".into(),
            device: "AA:BB:CC:DD:EE:01".into(),
        };
        let garage = vec![GarageSnapshotCar {
            id: "car-111111111111".into(),
            name: "Pinned".into(),
            vin: String::new(),
            vin_source: String::new(),
            fingerprint: Some(CarFingerprint {
                protocol: "6".into(),
                pid_bitmaps: vec!["BE3FB813".into()],
                ..Default::default()
            }),
            dedicated_adapters: vec![adapter.clone()],
        }];
        let mut probe = MockProbe {
            protocol: "6".into(),
            bitmaps: vec!["BE3FB813".into()],
            can: true,
            uds_vin: "WBA12345678901234".into(),
            ..Default::default()
        };
        let res = IdentifyRunner::new(&mut probe, &garage, Some(adapter)).run();
        assert!(
            res.adapter_mismatch,
            "moved adapter on CAN must flag mismatch via 22 F190"
        );
        assert_eq!(res.vin, "WBA12345678901234");
        assert_ne!(res.car_id, "car-111111111111");
        assert_eq!(
            probe.log.iter().filter(|c| c.as_str() == "22F190").count(),
            1,
            "22 F190 should be probed once and cached across the fallback path"
        );
    }

    #[test]
    fn the_same_protocol_alone_names_no_car() {
        let only_protocol = CarFingerprint {
            protocol: "6".into(),
            ..Default::default()
        };
        let saved = CarFingerprint {
            pid_bitmaps: vec!["BE3FB813".into()],
            ..only_protocol.clone()
        };
        for (a, b) in [
            (&saved, &only_protocol),
            (&only_protocol, &saved),
            (&only_protocol, &only_protocol),
        ] {
            assert_eq!(fingerprint_match(a, b), FingerprintMatch::WeakCandidate);
        }
        assert_eq!(fingerprint_match(&saved, &saved), FingerprintMatch::Strong);
    }

    /// The monitors were saved in the language of the app, so after a change
    /// of it no car without a VIN was recognised any more.
    #[test]
    fn a_car_is_recognised_after_the_language_was_changed() {
        let saved = |names: &str| -> CarFingerprint {
            serde_json::from_str(&format!(
                r#"{{"protocol":"1","pidBitmaps":["BF9FB910"],"supportedMonitors":[{names}]}}"#
            ))
            .unwrap()
        };
        let german = saved(r#""Abgasrückführung","Verbrennungsaussetzer""#);
        let english = saved(r#""EGR system","Misfire""#);
        assert_eq!(
            fingerprint_match(&german, &english),
            FingerprintMatch::Strong
        );
        let other = saved(r#""Misfire""#);
        assert_eq!(
            fingerprint_match(&german, &other),
            FingerprintMatch::NoMatch
        );
    }

    #[test]
    fn weak_only_fingerprint_match_prompts_for_confirmation_when_stronger_fields_exist() {
        let saved_weak = CarFingerprint {
            protocol: "6".into(),
            pid_bitmaps: vec!["BE3FB813".into()],
            ..Default::default()
        };
        let seen_strong = CarFingerprint {
            protocol: "6".into(),
            pid_bitmaps: vec!["BE3FB813".into()],
            calid: "CAL-NEW-1".into(),
            ..Default::default()
        };
        assert_eq!(
            fingerprint_match(&saved_weak, &seen_strong),
            FingerprintMatch::WeakCandidate
        );
        assert_eq!(
            fingerprint_match(&seen_strong, &saved_weak),
            FingerprintMatch::WeakCandidate
        );
        assert!(!fingerprint_matches(&saved_weak, &seen_strong));

        let seen_composite = CarFingerprint {
            protocol: "6".into(),
            pid_bitmaps: vec!["BE3FB813".into()],
            supported_monitors: vec!["Misfire".into()],
            o2_layout: "13:03".into(),
            ..Default::default()
        };
        assert_eq!(
            fingerprint_match(&saved_weak, &seen_composite),
            FingerprintMatch::WeakCandidate
        );

        let garage = vec![GarageSnapshotCar {
            id: "car-222222222222".into(),
            name: "Weak".into(),
            vin: String::new(),
            vin_source: String::new(),
            fingerprint: Some(saved_weak),
            dedicated_adapters: Vec::new(),
        }];
        let mut probe = MockProbe {
            protocol: "6".into(),
            bitmaps: vec!["BE3FB813".into()],
            can: false,
            mode09: [0x04u8].into_iter().collect(),
            calid: "CAL-NEW-1".into(),
            ..Default::default()
        };
        let res = IdentifyRunner::new(&mut probe, &garage, None).run();
        // One saved car only: the common case selects it instead of asking.
        assert_eq!(res.outcome, "selected");
        assert_eq!(res.car_id, "car-222222222222");

        // With another saved car in the Garage, the weak match still asks.
        let mut garage2 = garage.clone();
        garage2.push(GarageSnapshotCar {
            id: "car-333333333333".into(),
            name: "Other".into(),
            vin: String::new(),
            vin_source: String::new(),
            fingerprint: Some(CarFingerprint {
                protocol: "1".into(),
                ..Default::default()
            }),
            dedicated_adapters: Vec::new(),
        });
        let mut probe = MockProbe {
            protocol: "6".into(),
            bitmaps: vec!["BE3FB813".into()],
            can: false,
            mode09: [0x04u8].into_iter().collect(),
            calid: "CAL-NEW-1".into(),
            ..Default::default()
        };
        let res = IdentifyRunner::new(&mut probe, &garage2, None).run();
        assert_eq!(res.outcome, "chooseAmong");
    }

    #[test]
    fn only_saved_car_without_fingerprint_is_selected_instead_of_asking() {
        let blank = GarageSnapshotCar {
            id: "car-444444444444".into(),
            name: "E-350".into(),
            vin: String::new(),
            vin_source: String::new(),
            fingerprint: None,
            dedicated_adapters: Vec::new(),
        };
        let mut probe = e350_probe();
        let res = IdentifyRunner::new(&mut probe, std::slice::from_ref(&blank), None).run();
        assert_eq!(res.outcome, "selected");
        assert_eq!(res.car_id, "car-444444444444");

        // The only saved car contradicts the connected car: ask.
        let other = GarageSnapshotCar {
            fingerprint: Some(CarFingerprint {
                protocol: "6".into(),
                ..Default::default()
            }),
            ..blank.clone()
        };
        let mut probe = e350_probe();
        let res = IdentifyRunner::new(&mut probe, &[other], None).run();
        assert_eq!(res.outcome, "chooseNewOrLink");

        // It told its VIN before, the connected car tells none: ask. A VIN
        // the owner typed says nothing about what the car answers.
        for (source, outcome) in [("obd", "chooseNewOrLink"), ("manual", "selected")] {
            let told = GarageSnapshotCar {
                vin: "WAUZZZ8E77A000001".into(),
                vin_source: source.into(),
                ..blank.clone()
            };
            let mut probe = e350_probe();
            let res = IdentifyRunner::new(&mut probe, &[told], None).run();
            assert_eq!(res.outcome, outcome, "{source}");
        }

        // Two saved cars, neither recognised: ask.
        let second = GarageSnapshotCar {
            id: "car-555555555555".into(),
            ..blank.clone()
        };
        let mut probe = e350_probe();
        let res = IdentifyRunner::new(&mut probe, &[blank, second], None).run();
        assert_eq!(res.outcome, "chooseNewOrLink");
    }

    /// The Garage joins the control units of several visits in the order
    /// they were seen.
    #[test]
    fn the_order_of_the_control_units_does_not_matter() {
        let units = |list: &[&str]| CarFingerprint {
            protocol: "6".into(),
            ecu_addresses: list.iter().map(|m| (*m).to_string()).collect(),
            ..Default::default()
        };
        let saved = units(&["7E9", "7E8"]);
        assert!(fingerprint_matches(&saved, &units(&["7E8", "7E9"])));
        assert!(!fingerprint_matches(&saved, &units(&["7E8", "7EA"])));
    }
}

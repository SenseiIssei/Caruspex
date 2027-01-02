//! What Caruspex can do with a control unit, in one table.
//!
//! The drivers take their locks from it (the output test and the basic
//! settings of KWP1281), the app asks it before it clears or starts
//! something, and the page "Functions" shows it. So the page cannot promise
//! what the code refuses.
//!
//! A function that is not in the table for a control unit is not known for
//! it: nothing is said about it then, neither that it works nor that the car
//! has it. What Caruspex keeps closed on purpose is not in here either.

use UnitFunction as F;
use caruspex_data::ecu_addresses::EcuKind;

use crate::kwp2000::KLineProtocol;

/// One thing to do with a control unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitFunction {
    Identify,
    ReadFaults,
    ClearFaults,
    Measure,
    BasicSetting,
    OutputTest,
}

impl UnitFunction {
    pub const ALL: [Self; 6] = [
        Self::Identify,
        Self::ReadFaults,
        Self::ClearFaults,
        Self::Measure,
        Self::BasicSetting,
        Self::OutputTest,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Identify => "identify",
            Self::ReadFaults => "faults",
            Self::ClearFaults => "clear",
            Self::Measure => "measure",
            Self::BasicSetting => "basic",
            Self::OutputTest => "output",
        }
    }
}

/// How a control unit is spoken to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    /// The services every car has to offer.
    Obd,
    Uds,
    /// KWP2000 over TP 2.0: VW, Audi, Seat and Skoda, about 2004 to 2012.
    Tp20,
    /// The two protocols on the K-line of the same makes.
    Kwp1281,
    Kwp2000,
    /// BMW up to about 2007.
    BmwKLine,
    /// Trucks.
    J1939,
}

impl Way {
    pub const ALL: [Self; 7] = [
        Self::Obd,
        Self::Uds,
        Self::Tp20,
        Self::Kwp1281,
        Self::Kwp2000,
        Self::BmwKLine,
        Self::J1939,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Obd => "obd",
            Self::Uds => "uds",
            Self::Tp20 => "tp20",
            Self::Kwp1281 => "kwp1281",
            Self::Kwp2000 => "kwp2000",
            Self::BmwKLine => "bmw",
            Self::J1939 => "j1939",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.key() == key)
    }

    /// The protocol a unit on the K-line of these makes answered in.
    pub fn on_k_line(protocol: KLineProtocol) -> Option<Self> {
        match protocol {
            KLineProtocol::Kwp1281 => Some(Self::Kwp1281),
            KLineProtocol::Kwp2000 => Some(Self::Kwp2000),
            KLineProtocol::Unknown => None,
        }
    }
}

/// What is between Caruspex and the car.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Port {
    /// An ELM327 or one of its copies.
    Elm327,
    /// An adapter with an STN chip, on a car with CAN.
    ObdLink,
    /// The same on a car without CAN.
    ObdLinkNoCan,
    /// J2534, SLCAN, SocketCAN.
    CanInterface,
    /// ENET, on a car that answers OBD there.
    Network,
    /// ENET, on a car that only answers unit by unit.
    NetworkNoObd,
    KklCable,
    /// A KKL cable on an Android phone.
    KklOnPhone,
    BmwCable,
}

impl Port {
    pub const ALL: [Self; 9] = [
        Self::Elm327,
        Self::ObdLink,
        Self::ObdLinkNoCan,
        Self::CanInterface,
        Self::Network,
        Self::NetworkNoObd,
        Self::KklCable,
        Self::KklOnPhone,
        Self::BmwCable,
    ];

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.key() == key)
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Elm327 => "elm327",
            Self::ObdLink => "obdlink",
            Self::ObdLinkNoCan => "obdlink-no-can",
            Self::CanInterface => "can",
            Self::Network => "network",
            Self::NetworkNoObd => "network-no-obd",
            Self::KklCable => "kkl",
            Self::KklOnPhone => "kkl-phone",
            Self::BmwCable => "kdcan",
        }
    }
}

/// Why a function does not work here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Why {
    /// The adapter cannot send single bytes, and the K-line needs that. An
    /// OBDLink can.
    SingleBytes,
    /// The unit is on the K-line, which this way does not reach.
    NeedsKkl,
    /// The cable only reaches units on the K-line.
    NeedsAdapter,
    /// The car answers no OBD over ENET.
    NoObd,
    /// Through an OBDLink Caruspex only reads these units.
    ObdLinkReads,
    /// Through this adapter Caruspex only reads units on TP 2.0.
    Tp20Reads,
    /// A KKL cable on a phone only reads.
    PhoneReads,
    /// BMW units on the K-line need a K+DCAN or a KKL cable.
    BmwCable,
    /// The unit has measuring blocks, the app shows only those of the engine.
    EngineValuesOnly,
    /// The unit gives values one by one, which ones is not public.
    ValuesUnknown,
    /// KWP2000: no safe way to adapt the throttle body is documented.
    NoSafeWay,
}

impl Why {
    pub fn key(self) -> &'static str {
        match self {
            Self::SingleBytes => "single-bytes",
            Self::NeedsKkl => "needs-kkl",
            Self::NeedsAdapter => "needs-adapter",
            Self::NoObd => "no-obd",
            Self::ObdLinkReads => "obdlink-reads",
            Self::Tp20Reads => "tp20-reads",
            Self::PhoneReads => "phone-reads",
            Self::BmwCable => "bmw-cable",
            Self::EngineValuesOnly => "engine-values-only",
            Self::ValuesUnknown => "values-unknown",
            Self::NoSafeWay => "no-safe-way",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FunctionState {
    /// Works now.
    Now,
    /// The control unit has it, Caruspex does not do it yet.
    NotYet(Why),
    /// Caruspex does it, but not with this adapter.
    OtherAdapter(Why),
}

/// A control unit as far as the table has to know it.
#[derive(Clone, Copy, Debug)]
pub struct UnitAt {
    pub way: Way,
    /// The engine control unit.
    pub engine: bool,
    /// The address of Volkswagen ("08"), for the ways that have one.
    pub address: Option<u8>,
    /// A unit that is known to measure something of its own. Of any other one
    /// nobody can say it.
    pub measures: bool,
}

impl UnitAt {
    /// A unit of a VW, Audi, Seat or Skoda by its address.
    pub fn vag(way: Way, address: u8) -> Self {
        Self {
            way,
            engine: address == ENGINE,
            address: Some(address),
            // Gearbox, climate, central electrics, cluster, comfort.
            measures: matches!(address, 0x02 | 0x08 | 0x09 | 0x17 | 0x46),
        }
    }

    /// A unit of the scan over UDS.
    pub fn uds(kind: EcuKind) -> Self {
        Self {
            way: Way::Uds,
            engine: kind == EcuKind::Engine,
            address: None,
            measures: matches!(
                kind,
                EcuKind::Gearbox
                    | EcuKind::Instruments
                    | EcuKind::Climate
                    | EcuKind::Battery
                    | EcuKind::Charger
                    | EcuKind::Hybrid
            ),
        }
    }
}

const ENGINE: u8 = 0x01;

#[derive(Clone, Copy, Debug)]
enum Units {
    All,
    Engine,
    /// Those that measure something, without the engine.
    Measuring,
    Addresses(&'static [u8]),
}

struct Rule {
    ways: &'static [Way],
    function: UnitFunction,
    units: Units,
    /// With what Caruspex does it. Empty: not at all yet, and `not_yet` says
    /// why.
    ports: &'static [Port],
    not_yet: Option<Why>,
}

const fn works(
    ways: &'static [Way],
    function: UnitFunction,
    units: Units,
    ports: &'static [Port],
) -> Rule {
    Rule {
        ways,
        function,
        units,
        ports,
        not_yet: None,
    }
}

const fn not_yet(way: &'static [Way], function: UnitFunction, units: Units, why: Why) -> Rule {
    Rule {
        ways: way,
        function,
        units,
        ports: &[],
        not_yet: Some(why),
    }
}

/// Every way to connect to the car as a whole.
const ADAPTERS: &[Port] = &[
    Port::Elm327,
    Port::ObdLink,
    Port::ObdLinkNoCan,
    Port::CanInterface,
    Port::Network,
];
const ON_CAN: &[Port] = &[
    Port::Elm327,
    Port::ObdLink,
    Port::CanInterface,
    Port::Network,
    Port::NetworkNoObd,
];
/// Also where OBD gives the live values of the engine.
const TP20: &[Port] = &[Port::Elm327, Port::ObdLink, Port::CanInterface];
const BMW: &[Port] = &[Port::BmwCable, Port::KklCable];
const K_LINE: &[Way] = &[Way::Kwp1281, Way::Kwp2000];
const K_LINE_READS: &[Port] = &[
    Port::ObdLink,
    Port::ObdLinkNoCan,
    Port::KklCable,
    Port::KklOnPhone,
];
/// The measuring blocks of the engine. A cable on a phone is left as it was.
const K_LINE_BLOCKS: &[Port] = &[Port::ObdLink, Port::ObdLinkNoCan, Port::KklCable];

/// The units whose output test may run. It moves real parts, so this is a
/// list of what is allowed: engine, air conditioning, central electrics.
/// Brakes, steering, airbag, immobiliser and every address nobody has looked
/// at stay out. So do the instrument cluster (17), which holds the
/// immobiliser in many of these cars, and the comfort system (46), which can
/// move windows and locks.
const OUTPUT_TEST_UNITS: &[u8] = &[ENGINE, 0x08, 0x09];

const TABLE: &[Rule] = &[
    works(&[Way::Obd], F::Identify, Units::All, ADAPTERS),
    works(&[Way::Obd], F::ReadFaults, Units::All, ADAPTERS),
    works(&[Way::Obd], F::ClearFaults, Units::All, ADAPTERS),
    works(&[Way::Obd], F::Measure, Units::All, ADAPTERS),
    works(&[Way::Uds], F::Identify, Units::All, ON_CAN),
    works(&[Way::Uds], F::ReadFaults, Units::All, ON_CAN),
    works(&[Way::Uds], F::ClearFaults, Units::All, ON_CAN),
    not_yet(
        &[Way::Uds],
        F::Measure,
        Units::Measuring,
        Why::ValuesUnknown,
    ),
    // The live values of the engine come over OBD.
    works(&[Way::Uds, Way::Tp20], F::Measure, Units::Engine, TP20),
    works(&[Way::Tp20], F::Identify, Units::All, TP20),
    works(&[Way::Tp20], F::ReadFaults, Units::All, TP20),
    works(
        &[Way::Tp20],
        F::ClearFaults,
        Units::All,
        &[Port::CanInterface],
    ),
    not_yet(
        &[Way::Tp20],
        F::Measure,
        Units::Measuring,
        Why::EngineValuesOnly,
    ),
    not_yet(&[Way::Tp20], F::BasicSetting, Units::Engine, Why::NoSafeWay),
    works(K_LINE, F::Identify, Units::All, K_LINE_READS),
    works(K_LINE, F::ReadFaults, Units::All, K_LINE_READS),
    works(K_LINE, F::ClearFaults, Units::All, &[Port::KklCable]),
    works(K_LINE, F::Measure, Units::Engine, K_LINE_BLOCKS),
    // On the page of all control units, over a connection with the cable.
    works(K_LINE, F::Measure, Units::Measuring, &[Port::KklCable]),
    // With the blocks 060 and 098 only, see `Kwp1281::basic_setting`.
    works(
        &[Way::Kwp1281],
        F::BasicSetting,
        Units::Engine,
        &[Port::KklCable],
    ),
    not_yet(
        &[Way::Kwp2000],
        F::BasicSetting,
        Units::Engine,
        Why::NoSafeWay,
    ),
    works(
        &[Way::Kwp1281],
        F::OutputTest,
        Units::Addresses(OUTPUT_TEST_UNITS),
        &[Port::KklCable],
    ),
    works(&[Way::BmwKLine], F::Identify, Units::All, BMW),
    works(&[Way::BmwKLine], F::ReadFaults, Units::All, BMW),
    works(&[Way::BmwKLine], F::ClearFaults, Units::All, BMW),
    works(&[Way::J1939], F::Identify, Units::All, ADAPTERS),
    works(&[Way::J1939], F::ReadFaults, Units::All, ADAPTERS),
    works(&[Way::J1939], F::ClearFaults, Units::All, ADAPTERS),
    works(&[Way::J1939], F::Measure, Units::All, ADAPTERS),
];

fn rule(unit: UnitAt, function: UnitFunction) -> Option<&'static Rule> {
    TABLE.iter().find(|r| {
        r.function == function
            && r.ways.contains(&unit.way)
            && match r.units {
                Units::All => true,
                Units::Engine => unit.engine,
                Units::Measuring => unit.measures && !unit.engine,
                Units::Addresses(list) => unit.address.is_some_and(|a| list.contains(&a)),
            }
    })
}

/// Why `port` does not do what the adapters of the rule, `others`, do.
fn missing(way: Way, function: UnitFunction, port: Port, others: &[Port]) -> Why {
    let k_line = matches!(way, Way::Kwp1281 | Way::Kwp2000);
    match port {
        _ if way == Way::BmwKLine => Why::BmwCable,
        Port::KklOnPhone if k_line => Why::PhoneReads,
        Port::KklCable | Port::KklOnPhone | Port::BmwCable if !k_line => Why::NeedsAdapter,
        Port::Elm327 if k_line && others.contains(&Port::ObdLink) => Why::SingleBytes,
        // An OBDLink shows only the measuring blocks of the engine.
        Port::ObdLink | Port::ObdLinkNoCan if k_line && function == F::Measure => Why::NeedsKkl,
        Port::ObdLink | Port::ObdLinkNoCan if k_line => Why::ObdLinkReads,
        Port::NetworkNoObd if !k_line => Why::NoObd,
        _ if k_line => Why::NeedsKkl,
        _ => Why::Tp20Reads,
    }
}

/// What can be said about a function of this unit through this adapter.
/// `None`: nothing is known, or it is closed on purpose.
pub fn function_state(unit: UnitAt, function: UnitFunction, port: Port) -> Option<FunctionState> {
    let rule = rule(unit, function)?;
    Some(match rule.not_yet {
        Some(why) => FunctionState::NotYet(why),
        None if rule.ports.contains(&port) => FunctionState::Now,
        None => FunctionState::OtherAdapter(missing(unit.way, function, port, rule.ports)),
    })
}

/// Whether Caruspex does this at the unit at all, with whatever adapter: the
/// lock in the drivers, which do not know what they are plugged into.
pub fn does(unit: UnitAt, function: UnitFunction) -> bool {
    rule(unit, function).is_some_and(|r| !r.ports.is_empty())
}

/// From this year on units of VW, Audi, Seat and Skoda may answer over
/// TP 2.0, which came with the diagnostic CAN.
pub const TP20_FROM: i32 = 2004;
/// Up to this year they may have units that do not know UDS.
pub const OLDER_VAG_UNTIL: i32 = 2012;
/// Up to this year a BMW may have its units on the K-line.
const BMW_K_LINE_UNTIL: i32 = 2007;

/// What a car most likely has, before anybody has asked it: a few units that
/// stand for the others. `family` is the key of the make in the address
/// lists, `year` 0 when it is not known.
pub fn expected_units(family: &str, year: i32) -> Vec<UnitAt> {
    let plain = |way, engine| UnitAt {
        way,
        engine,
        address: None,
        measures: false,
    };
    let mut units = vec![plain(Way::Obd, true)];
    match (family, year) {
        (_, ..=0) => {}
        ("VAG", ..TP20_FROM) => {
            units.extend([ENGINE, 0x03, 0x08].map(|a| UnitAt::vag(Way::Kwp1281, a)));
        }
        ("VAG", ..=OLDER_VAG_UNTIL) => {
            units.extend([ENGINE, 0x03].map(|a| UnitAt::vag(Way::Tp20, a)));
            // Which of the two protocols is not known; this one can do less.
            units.push(UnitAt::vag(Way::Kwp2000, 0x08));
        }
        ("BMW", ..=BMW_K_LINE_UNTIL) => units.push(plain(Way::BmwKLine, false)),
        // UDS became common with the CAN of about 2008.
        (_, 2008..) => units.push(plain(Way::Uds, false)),
        _ => {}
    }
    units
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What moves parts or stores something works through a KKL cable on a
    /// computer only, and only at the units of the list.
    #[test]
    fn what_moves_parts_is_only_open_where_it_was_looked_at() {
        for way in Way::ALL {
            for address in 0..=0xFF {
                let unit = UnitAt::vag(way, address);
                for port in Port::ALL {
                    let now = |f| function_state(unit, f, port) == Some(FunctionState::Now);
                    let cable = way == Way::Kwp1281 && port == Port::KklCable;
                    assert_eq!(
                        now(F::OutputTest),
                        cable && [0x01, 0x08, 0x09].contains(&address),
                        "output test {way:?} {address:02X} {port:?}"
                    );
                    assert_eq!(
                        now(F::BasicSetting),
                        cable && address == 0x01,
                        "basic settings {way:?} {address:02X} {port:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_rule_either_works_somewhere_or_says_why_not() {
        for rule in TABLE {
            assert_eq!(rule.ports.is_empty(), rule.not_yet.is_some());
        }
        // A unit is found by one rule per function, not by the first of two.
        for way in Way::ALL {
            for address in 0..=0xFF {
                let unit = UnitAt::vag(way, address);
                for function in F::ALL {
                    let hits = TABLE.iter().filter(|r| {
                        r.function == function
                            && r.ways.contains(&way)
                            && match r.units {
                                Units::All => true,
                                Units::Engine => unit.engine,
                                Units::Measuring => unit.measures && !unit.engine,
                                Units::Addresses(list) => list.contains(&address),
                            }
                    });
                    assert!(hits.count() <= 1, "{way:?} {address:02X} {function:?}");
                }
            }
        }
    }

    #[test]
    fn the_reason_names_the_adapter() {
        let climate = UnitAt::vag(Way::Kwp1281, 0x08);
        let state = |port| function_state(climate, F::ReadFaults, port);
        assert_eq!(state(Port::ObdLink), Some(FunctionState::Now));
        assert_eq!(
            state(Port::Elm327),
            Some(FunctionState::OtherAdapter(Why::SingleBytes))
        );
        assert_eq!(state(Port::ObdLinkNoCan), Some(FunctionState::Now));
        let engine = UnitAt::vag(Way::Kwp1281, 0x01);
        assert_eq!(
            function_state(engine, F::Measure, Port::ObdLinkNoCan),
            Some(FunctionState::Now)
        );
        assert_eq!(
            function_state(climate, F::ClearFaults, Port::ObdLink),
            Some(FunctionState::OtherAdapter(Why::ObdLinkReads))
        );
        // The blocks of the other units need the cable.
        assert_eq!(
            function_state(climate, F::Measure, Port::KklCable),
            Some(FunctionState::Now)
        );
        for port in [Port::Elm327, Port::ObdLink, Port::ObdLinkNoCan] {
            assert_eq!(
                function_state(climate, F::Measure, port),
                Some(FunctionState::OtherAdapter(Why::NeedsKkl))
            );
        }
        // Nothing is said about what nobody has looked at.
        let airbag = UnitAt::vag(Way::Kwp1281, 0x15);
        assert_eq!(function_state(airbag, F::OutputTest, Port::KklCable), None);
        let uds = UnitAt::uds(EcuKind::Engine);
        assert_eq!(function_state(uds, F::BasicSetting, Port::ObdLink), None);
        let other = UnitAt::uds(EcuKind::Other);
        assert_eq!(function_state(other, F::Measure, Port::ObdLink), None);
        assert_eq!(
            function_state(UnitAt::uds(EcuKind::Gearbox), F::Measure, Port::ObdLink),
            Some(FunctionState::NotYet(Why::ValuesUnknown))
        );
    }

    /// Whoever reads the faults of a unit also learns what it is.
    #[test]
    fn a_unit_that_is_read_also_says_what_it_is() {
        for way in Way::ALL {
            for port in Port::ALL {
                let state = |f| function_state(UnitAt::vag(way, 0x03), f, port);
                assert_eq!(state(F::Identify), state(F::ReadFaults), "{way:?} {port:?}");
            }
        }
    }

    #[test]
    fn the_keys_lead_back() {
        for port in Port::ALL {
            assert_eq!(Port::from_key(port.key()), Some(port));
        }
        for way in Way::ALL {
            assert_eq!(Way::from_key(way.key()), Some(way));
        }
    }

    #[test]
    fn a_car_nobody_asked_yet_gets_the_units_of_its_years() {
        let ways = |family, year| {
            let mut ways: Vec<Way> = expected_units(family, year).iter().map(|u| u.way).collect();
            ways.dedup();
            ways
        };
        assert_eq!(ways("VAG", 2001), [Way::Obd, Way::Kwp1281]);
        assert_eq!(ways("VAG", 2007), [Way::Obd, Way::Tp20, Way::Kwp2000]);
        assert_eq!(ways("VAG", 2019), [Way::Obd, Way::Uds]);
        assert_eq!(ways("BMW", 2003), [Way::Obd, Way::BmwKLine]);
        assert_eq!(ways("BMW", 2015), [Way::Obd, Way::Uds]);
        assert_eq!(ways("FORD", 2003), [Way::Obd]);
        assert_eq!(ways("VAG", 0), [Way::Obd]);
    }
}

// The page "Functions": what each control unit can do here, from the table the
// drivers take their locks from (caruspex_protocols::functions), and on which
// real cars it was done (data/tested.json).
use caruspex_data::ecu_addresses::EcuKind;
use caruspex_protocols::Ecu;
use caruspex_protocols::functions::{
    FunctionState, Port, UnitAt, UnitFunction, Way, expected_units, function_state,
};
use caruspex_protocols::kwp1281::ecu_name;
use serde::{Deserialize, Serialize};

const TESTED: &str = include_str!("../../../data/tested.json");

/// A control unit the page asks about.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UnitArg {
    /// The key of [`Way`].
    way: String,
    /// The address of a VW, Audi, Seat or Skoda, null for all others.
    address: Option<u8>,
    engine: bool,
    /// EcuKind of a unit from the scan over UDS.
    #[serde(default)]
    kind: Option<i32>,
}

/// The kinds the table tells apart, by their number; all others are alike.
fn kind_of(number: i32) -> EcuKind {
    use EcuKind as K;
    [
        K::Engine,
        K::Gearbox,
        K::Instruments,
        K::Climate,
        K::Battery,
        K::Charger,
        K::Hybrid,
    ]
    .into_iter()
    .find(|k| *k as i32 == number)
    .unwrap_or_default()
}

impl UnitArg {
    fn unit(&self) -> Option<UnitAt> {
        let way = Way::from_key(&self.way)?;
        let known = match (self.address, self.kind) {
            (Some(address), _) => UnitAt::vag(way, address),
            (_, Some(kind)) => UnitAt::uds(kind_of(kind)),
            _ => UnitAt::uds(EcuKind::Other),
        };
        Some(UnitAt {
            way,
            engine: self.engine,
            ..known
        })
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct ConfirmedOn {
    car: String,
    /// What it was read with, empty when the report does not say.
    adapter: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct FunctionRow {
    function: &'static str,
    /// "now", "not-yet" or "other-adapter".
    state: &'static str,
    /// The key of `Why`, empty for "now".
    why: &'static str,
    /// The real cars it was done on. Empty: on a simulated one only.
    confirmed: Vec<ConfirmedOn>,
}

#[derive(Debug, Serialize)]
pub(crate) struct ExpectedUnit {
    way: &'static str,
    address: Option<u8>,
    engine: bool,
    /// Empty when the unit stands for all others.
    name: &'static str,
    functions: Vec<FunctionRow>,
}

#[derive(Deserialize)]
struct Tested {
    car: String,
    interface: String,
    #[serde(default)]
    adapter: String,
    works: Vec<Vec<String>>,
    /// What the words of the table do not tell: way, function, addresses.
    #[serde(default)]
    ways: Vec<Vec<String>>,
}

fn tested() -> Vec<Tested> {
    serde_json::from_str(TESTED).unwrap_or_default()
}

/// The address behind a unit word of data/tested.json.
fn address_of(word: &str) -> Option<u8> {
    Some(match word {
        "engine" => 0x01,
        "abs" => 0x03,
        "climate" => 0x08,
        "airbag" => 0x15,
        "cluster" => 0x17,
        "immobilizer" => 0x25,
        "comfort" => 0x46,
        _ => return None,
    })
}

impl Tested {
    /// Whether the report says that Caruspex did this at such a unit.
    fn confirms(&self, unit: UnitAt, function: UnitFunction) -> bool {
        use UnitFunction as F;
        let k_line = matches!(unit.way, Way::Kwp1281 | Way::Kwp2000);
        let named = |words: &[String]| {
            words
                .iter()
                .any(|w| address_of(w).is_some() && address_of(w) == unit.address)
        };
        let by_words = self.works.iter().any(|work| {
            let Some((phrase, units)) = work.split_first() else {
                return false;
            };
            match (phrase.as_str(), function) {
                ("faults", F::Identify | F::ReadFaults)
                | ("answers", F::Identify)
                | ("cleared", F::ClearFaults) => k_line && self.interface == "kkl" && named(units),
                ("groups", F::Measure) => k_line && self.interface == "kkl" && unit.engine,
                ("count", F::Identify | F::ReadFaults) => unit.way == Way::Uds,
                ("obd", F::Identify | F::ReadFaults) | ("obd_no_vin", F::ReadFaults) => {
                    unit.way == Way::Obd
                }
                // The live values of the engine, whatever else it speaks.
                ("obd_no_vin", F::Measure) => {
                    unit.engine && matches!(unit.way, Way::Obd | Way::Uds | Way::Tp20)
                }
                _ => false,
            }
        });
        by_words
            || self.ways.iter().any(|entry| {
                let [way, done, addresses @ ..] = entry.as_slice() else {
                    return false;
                };
                let same_way = if k_line {
                    way == "kline"
                } else {
                    way == unit.way.key()
                };
                same_way
                    && done == function.key()
                    && (addresses.is_empty()
                        || unit.address.is_some_and(|a| {
                            addresses.iter().any(|x| u8::from_str_radix(x, 16) == Ok(a))
                        }))
            })
    }
}

fn rows_of(unit: UnitAt, port: Port, tested: &[Tested]) -> Vec<FunctionRow> {
    UnitFunction::ALL
        .into_iter()
        .filter_map(|function| {
            let (state, why) = match function_state(unit, function, port)? {
                FunctionState::Now => ("now", ""),
                FunctionState::NotYet(why) => ("not-yet", why.key()),
                FunctionState::OtherAdapter(why) => ("other-adapter", why.key()),
            };
            let confirmed = if state == "not-yet" {
                Vec::new()
            } else {
                tested
                    .iter()
                    .filter(|t| t.confirms(unit, function))
                    .map(|t| ConfirmedOn {
                        car: t.car.clone(),
                        adapter: match t.interface.as_str() {
                            "kkl" => "KKL".into(),
                            "enet" => "ENET".into(),
                            _ => t.adapter.clone(),
                        },
                    })
                    .collect()
            };
            Some(FunctionRow {
                function: function.key(),
                state,
                why,
                confirmed,
            })
        })
        .collect()
}

/// The functions of the units that were found, in their order. A way or an
/// adapter nobody knows has none.
pub(crate) fn unit_functions(port: &str, units: &[UnitArg]) -> Vec<Vec<FunctionRow>> {
    let tested = tested();
    units
        .iter()
        .map(|unit| {
            Port::from_key(port)
                .zip(unit.unit())
                .map_or_else(Vec::new, |(port, unit)| rows_of(unit, port, &tested))
        })
        .collect()
}

/// What can be expected of a make and a model year before a search.
pub(crate) fn expected_functions(family: &str, year: i32, port: &str) -> Vec<ExpectedUnit> {
    let Some(port) = Port::from_key(port) else {
        return Vec::new();
    };
    let units = expected_units(family, year);
    let tested = tested();
    units
        .into_iter()
        .map(|unit| ExpectedUnit {
            way: unit.way.key(),
            address: unit.address,
            engine: unit.engine,
            name: unit.address.map_or("", |a| ecu_name(Ecu::from_address(a))),
            functions: rows_of(unit, port, &tested),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cars(way: Way, address: u8, function: UnitFunction) -> Vec<String> {
        let unit = UnitAt::vag(way, address);
        tested()
            .iter()
            .filter(|t| t.confirms(unit, function))
            .map(|t| t.car.clone())
            .collect()
    }

    /// Nothing counts as confirmed that no report says.
    #[test]
    fn only_what_a_report_says_is_confirmed() {
        use UnitFunction as F;
        assert!(!tested().is_empty());
        assert!(tested().iter().all(|t| !t.car.is_empty()));
        let has = |way, address, function, car: &str| {
            cars(way, address, function)
                .iter()
                .any(|c| c.starts_with(car))
        };
        assert!(has(Way::Tp20, 0x01, F::ReadFaults, "Audi A4 B7"));
        assert!(!has(Way::Tp20, 0x08, F::ReadFaults, "Audi A4 B7"));
        assert!(has(Way::Kwp2000, 0x16, F::ReadFaults, "Audi A4 B7"));
        assert!(has(Way::Kwp1281, 0x08, F::ClearFaults, "VW Golf IV"));
        assert!(!has(Way::Kwp1281, 0x17, F::ClearFaults, "VW Golf IV"));
        assert!(has(Way::Obd, 0x01, F::ClearFaults, "Ford E-350"));
        assert!(has(Way::Uds, 0x03, F::ReadFaults, "BMW i4"));
        for way in Way::ALL {
            for address in 0..=0xFF {
                for function in [F::BasicSetting, F::OutputTest] {
                    assert!(cars(way, address, function).is_empty());
                }
            }
            assert!(cars(way, 0x42, F::ClearFaults).is_empty() || way == Way::Obd);
        }
    }

    /// Nobody can say of a unit that is only known by its address, or of one
    /// that switches things, that it has values to show.
    #[test]
    fn values_are_only_expected_where_they_are_known() {
        let ask = |kind| UnitArg {
            way: "uds".into(),
            address: None,
            engine: false,
            kind: Some(kind),
        };
        let kinds: Vec<i32> = (0..=EcuKind::Other as i32).collect();
        let units: Vec<UnitArg> = kinds.iter().map(|&k| ask(k)).collect();
        let answers = unit_functions("elm327", &units);
        let with_values: Vec<i32> = kinds
            .into_iter()
            .filter(|&k| answers[k as usize].iter().any(|r| r.function == "measure"))
            .collect();
        assert_eq!(with_values, [1, 5, 8, 14, 15, 16]);
    }

    #[test]
    fn an_old_car_with_an_obdlink_is_told_the_truth_before_the_search() {
        let units = expected_functions("VAG", 2001, "obdlink");
        assert_eq!(units.len(), 4);
        assert_eq!(units[0].way, "obd");
        assert!(units[0].functions.iter().all(|f| f.state == "now"));
        for unit in &units[1..] {
            assert!(!unit.name.is_empty());
            for row in unit.functions.iter().filter(|f| f.state != "not-yet") {
                let expected = if row.function == "measure" && !unit.engine {
                    ("other-adapter", "needs-kkl")
                } else if matches!(row.function, "identify" | "faults" | "measure") {
                    ("now", "")
                } else {
                    ("other-adapter", "obdlink-reads")
                };
                assert_eq!((row.state, row.why), expected, "{}", row.function);
            }
        }
        assert!(expected_functions("VAG", 2001, "nonsense").is_empty());
    }

    /// The demo in a browser has no Rust behind it. It gets the answers of
    /// the table as a file, so there is no second one to keep by hand.
    /// `CARUSPEX_WRITE=1 cargo test -p caruspex-app functions` writes it.
    #[test]
    fn the_demo_in_a_browser_has_the_same_table() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../src/api/mock/data/functions.json"
        );
        let mut table = std::collections::BTreeMap::new();
        for way in Way::ALL {
            // The engine, the units with an output test, one that measures
            // something and any other one.
            for (kind, unit) in [
                ("01", UnitAt::vag(way, 0x01)),
                ("08", UnitAt::vag(way, 0x08)),
                ("09", UnitAt::vag(way, 0x09)),
                ("measures", UnitAt::vag(way, 0x17)),
                ("", UnitAt::vag(way, 0xFF)),
            ] {
                for port in Port::ALL {
                    let rows: Vec<String> = rows_of(unit, port, &[])
                        .iter()
                        .map(|r| format!("{}:{}:{}", r.function, r.state, r.why))
                        .collect();
                    table.insert(
                        format!("{}/{kind}/{}", way.key(), port.key()),
                        rows.join(","),
                    );
                }
            }
        }
        // From which year on what can be expected.
        for family in ["VAG", "BMW", ""] {
            for year in [0, 1, 2004, 2008, 2013] {
                let units: Vec<String> = expected_units(family, year)
                    .iter()
                    .map(|u| {
                        let address = u.address.map_or(String::new(), |a| format!("{a:02X}"));
                        format!("{}/{address}/{}", u.way.key(), u.engine)
                    })
                    .collect();
                table.insert(format!("expected/{family}/{year}"), units.join(","));
            }
        }
        let mut text = serde_json::to_string_pretty(&table).unwrap();
        text.push('\n');
        if std::env::var_os("CARUSPEX_WRITE").is_some() {
            std::fs::write(path, &text).unwrap();
        }
        let file = std::fs::read_to_string(path).unwrap_or_default();
        assert_eq!(
            file.replace("\r\n", "\n"),
            text,
            "write app/src/api/mock/data/functions.json again, see above"
        );
    }
}

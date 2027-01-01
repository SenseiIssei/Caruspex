// The used car check: the VIN against the catalog and the papers, the
// odometers, readiness, faults, a short health check and the battery of
// electric cars, judged by analysis::used_car.
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use caruspex_analysis::health_check::{self, HealthInput};
use caruspex_analysis::inputs as ai;
use caruspex_analysis::readiness::readiness_from_status;
use caruspex_analysis::used_car::{
    BatteryFacts, Drive, FaultKind, HealthSummary, MileageReading, UsedCarFault, UsedCarInput,
    UsedCarReport, VinFacts, drive_from_fuel_type, evaluate_used_car, normalise_vin,
};
use caruspex_data::pids::PidCategory;
use caruspex_demo::DemoTransport;
use caruspex_i18n::l;
use caruspex_link::timing::{now_ms, pace, sleep_ms};
use caruspex_record::{
    BatteryValue, CustomPid, CustomPidReader, ObdbPack, car_packs_for, obdb_battery_values,
    obdb_packs_for, odometer_values, pack_category, pack_title, pack_values_en, packs_for_model,
};
use caruspex_vehicles::catalog;
use caruspex_vehicles::vin::{decode_vin, system_year};
use serde_json::json;

use super::convert::{fault_row, is_stored_kind, light, status_row, to_row};
use super::health::{
    analysis_fault, analysis_monitor, analysis_status, dtc_level, dtc_safety, engine_limits,
};
use super::{Worker, clock};
use crate::rows::*;
use crate::texts::{args, w};

/// What the VIN says about the car.
#[derive(Default)]
pub(super) struct Identity {
    pub(super) facts: Option<VinFacts>,
    /// The built-in packs of manufacturer values that fit the car.
    pub(super) packs: Vec<&'static str>,
    /// The OBDb packs of the car for its model year.
    pub(super) obdb: Vec<&'static ObdbPack>,
    /// The drive, where the catalog knows it for sure.
    pub(super) drive: Drive,
}

/// "SEAT Leon / Ateca" for a VIN that fits several models.
fn names_of(cars: &[&'static catalog::VehicleGeneration]) -> String {
    let mut names: Vec<String> = Vec::new();
    for g in cars {
        let name = if g.brand == cars[0].brand && !names.is_empty() {
            g.model.to_string()
        } else {
            format!("{} {}", g.brand, g.model)
        };
        let again = g.brand == cars[0].brand && g.model == cars[0].model && !names.is_empty();
        if !again && !names.contains(&name) {
            names.push(name);
        }
    }
    names.join(" / ")
}

/// What the VIN says about the car. When the VIN fits several models and the
/// owner has not `picked` one, only what holds for all of them.
pub(super) fn used_car_identity(vin: &str, picked: &str) -> Identity {
    let vin = vin.trim();
    if vin.is_empty() {
        return Identity::default();
    }
    let info = decode_vin(vin, 0);
    let mut facts = VinFacts {
        vin: info.vin.clone(),
        valid: info.valid,
        check_digit_applies: info.check_digit_applies,
        check_digit_ok: info.check_digit_ok,
        brand: info.brand.clone(),
        model_year: info.model_year,
        ..VinFacts::default()
    };
    // The demo car has a made-up maker code; its pack is the demo pack.
    if info.vin == DemoTransport::vin() {
        facts.vehicle = l("Caruspex Demo-Auto", "Caruspex demo car").to_string();
        facts.model_year = 2021;
        facts.year_from = 2021;
        return Identity {
            facts: Some(facts),
            packs: vec!["caruspex-demo"],
            ..Identity::default()
        };
    }
    let found = catalog::match_vin(&info);
    if facts.brand.is_empty() {
        facts.brand = found.brand.clone();
    }
    let cars = found.candidates(picked);
    // A brand and a year alone, without a guess, leave too many models open.
    let open = found.generation.is_none() && !found.narrowed && cars.len() != 1;
    let Some(first) = cars.first().filter(|_| !open) else {
        return Identity {
            facts: Some(facts),
            ..Identity::default()
        };
    };
    facts.vehicle = if cars.len() == 1 {
        catalog::display_name(first)
    } else {
        names_of(&cars)
    };
    facts.year_from = cars.iter().map(|g| g.year_from).min().unwrap_or(0);
    // 0 is "still built", later than any year.
    facts.year_to = if cars.iter().any(|g| g.year_to == 0) {
        0
    } else {
        cars.iter().map(|g| g.year_to).max().unwrap_or(0)
    };
    if found.year > 0 {
        facts.model_year = found.year;
    }
    let year = facts.model_year;
    let packs_of = |g: &catalog::VehicleGeneration| {
        let mut packs = packs_for_model(g.brand, g.model);
        packs.extend(car_packs_for(g.brand, g.model, year));
        packs
    };
    // Without the year nobody can say which of its packs counts.
    let obdb_of = |g: &catalog::VehicleGeneration| {
        if year > 0 {
            obdb_packs_for(g.brand, g.model, year)
        } else {
            Vec::new()
        }
    };
    let (mut packs, mut obdb) = (packs_of(first), obdb_of(first));
    for g in &cars[1..] {
        let (theirs, their_obdb) = (packs_of(g), obdb_of(g));
        packs.retain(|p| theirs.contains(p));
        obdb.retain(|p| their_obdb.iter().any(|other| other.id == p.id));
    }
    let electric = cars.iter().all(|g| g.powertrains == catalog::PT_ELECTRIC);
    Identity {
        facts: Some(facts),
        packs,
        obdb,
        drive: if electric {
            Drive::Electric
        } else {
            Drive::Unknown
        },
    }
}

/// The names `read_battery` knows the values of a pack by.
const BATTERY_NAMES: [&str; 11] = [
    "SOH",
    "SOH LBC",
    "Full kWh",
    "BOL kWh",
    "SOC display",
    "SOC",
    "SOC BMS",
    "SOC LBC",
    "Cell V max",
    "Cell V min",
    "Cell V diff",
];

type BatteryPack = (String, Vec<(&'static str, CustomPid)>);

/// The battery values of the car's packs, each with the title of the pack:
/// the built-in packs first, then the OBDb packs.
pub(super) fn battery_values(
    packs: &[&'static str],
    obdb: &[&'static ObdbPack],
) -> Vec<BatteryPack> {
    let built_in = packs
        .iter()
        .filter(|p| pack_category(p) == PidCategory::HybridEv)
        .map(|p| {
            let values = pack_values_en(p).into_iter().filter_map(|v| {
                let name = BATTERY_NAMES.iter().find(|n| **n == v.short_en)?;
                Some((*name, v.pid))
            });
            (pack_title(p), values.collect::<Vec<_>>())
        });
    let from_obdb = obdb.iter().map(|pack| {
        let values = obdb_battery_values(pack).into_iter().map(|(kind, pid)| {
            let name = match kind {
                BatteryValue::Health => "SOH",
                BatteryValue::Charge => "SOC",
                BatteryValue::HighestCell => "Cell V max",
                BatteryValue::LowestCell => "Cell V min",
            };
            (name, pid)
        });
        (pack.title(), values.collect::<Vec<_>>())
    });
    built_in
        .chain(from_obdb)
        .filter(|(_, values)| !values.is_empty())
        .collect()
}

/// What two packs say about the same battery: the first one that answered
/// counts, the other fills the gaps.
pub(super) fn both(first: BatteryFacts, next: BatteryFacts) -> BatteryFacts {
    if !next.read {
        return first;
    }
    if !first.read {
        return next;
    }
    BatteryFacts {
        pack: format!("{}, {}", first.pack, next.pack),
        soh: first.soh.or(next.soh),
        soc: first.soc.or(next.soc),
        cell_spread_v: first.cell_spread_v.or(next.cell_spread_v),
        ..first
    }
}

/// Seconds of live values for the health check inside the used car check.
pub(super) const USED_CAR_LIVE_SECONDS: i32 = 10;

fn used_car_row(
    input: &UsedCarInput,
    report: &UsedCarReport,
    lifetime: Option<LifetimeRow>,
) -> UsedCarRow {
    let count = |kind: FaultKind| -> i32 {
        if input.faults_read {
            input.faults.iter().filter(|f| f.kind == kind).count() as i32
        } else {
            -1
        }
    };
    let supported: Vec<_> = input.readiness.iter().filter(|m| m.supported).collect();
    let battery = input.battery.as_ref();
    UsedCarRow {
        light: light(report.light),
        headline: report.headline.text(),
        summary: report.summary.text(),
        vin: input
            .car_vin
            .as_ref()
            .map(|v| v.vin.clone())
            .unwrap_or_default(),
        papers_vin: normalise_vin(&input.papers_vin),
        vehicle: input
            .car_vin
            .as_ref()
            .map(|v| {
                if v.vehicle.is_empty() {
                    v.brand.clone()
                } else {
                    v.vehicle.clone()
                }
            })
            .unwrap_or_default(),
        model_year: input.car_vin.as_ref().map_or(0, |v| v.model_year),
        mileage: report
            .mileage
            .iter()
            .map(|m| UsedCarMileageRow {
                source: m.source.clone(),
                km: m.km,
            })
            .collect(),
        lifetime,
        distance_since_clear_km: input.distance_since_clear_km.unwrap_or(-1.0),
        minutes_since_clear: input.minutes_since_clear.unwrap_or(-1.0),
        warm_ups: input.warm_ups.unwrap_or(-1.0),
        readiness_complete: if input.readiness_read {
            supported.iter().filter(|m| m.complete).count() as i32
        } else {
            -1
        },
        readiness_total: if input.readiness_read {
            supported.len() as i32
        } else {
            -1
        },
        stored_faults: count(FaultKind::Stored)
            + input.unit_faults.as_ref().map_or(0, Vec::len) as i32,
        pending_faults: count(FaultKind::Pending),
        permanent_faults: count(FaultKind::Permanent),
        health_score: input.health.as_ref().and_then(|h| h.score).unwrap_or(-1),
        electric: input.drive.electric(),
        battery_pack: battery.map(|b| b.pack.clone()).unwrap_or_default(),
        battery_soh: battery.and_then(|b| b.soh).unwrap_or(-1.0),
        battery_soc: battery.and_then(|b| b.soc).unwrap_or(-1.0),
        items: report
            .items
            .iter()
            .map(|i| UsedCarItemRow {
                id: i.id.to_string(),
                section: i.section.key().to_string(),
                level: i.level as i32,
                title: i.title.text(),
                explanation: i.explanation.text(),
                ask: i.ask.text(),
            })
            .collect(),
        questions: report.questions().iter().map(|q| q.text()).collect(),
        not_checked: report
            .not_checked
            .iter()
            .map(|n| format!("{}: {}", n.title.text(), n.reason.text()))
            .collect(),
        truck: None,
    }
}

impl Worker {
    // The used car check: the VIN against the catalog and the papers, the
    // odometer of every control unit with a documented identifier, when the
    // fault memory was last cleared, readiness, faults, a short health check
    // and the battery of electric cars, judged by analysis::used_car.
    pub(super) fn run_used_car_check(&mut self, papers_vin: &str) {
        let _check = self.begin_demo_check();
        if self.truck_connected() {
            self.run_truck_used_check(papers_vin);
            return;
        }
        if !self.obd_ready {
            self.failed(
                l(
                    "Für die Gebrauchtwagen-Prüfung erst verbinden.",
                    "Connect first to check a used car.",
                )
                .to_string(),
            );
            return;
        }
        self.stop_live();
        self.cancel.store(false, Ordering::SeqCst);
        self.busy(true);
        let progress = |me: &Self, step: String, percent: i32| {
            me.emit(
                "used_car_progress",
                json!({ "step": step, "percent": percent }),
            );
        };
        let mut input = UsedCarInput {
            papers_vin: papers_vin.to_string(),
            current_year: system_year(),
            ..UsedCarInput::default()
        };

        progress(
            self,
            l("Fahrgestellnummer", "Vehicle identification number").to_string(),
            4,
        );
        let vin = self.read_car_vin();
        let Identity {
            facts,
            packs,
            obdb,
            drive,
        } = used_car_identity(&vin, self.picked_for(&vin));
        input.car_vin = facts;
        input.drive = drive;

        progress(
            self,
            w(
                "Bereitschaft und Fehlerlampe",
                "Readiness and check engine light",
            ),
            10,
        );
        let st = self.with_obd(|o| o.read_status());
        self.emit("status", json!({ "row": status_row(&st) }));
        let status = analysis_status(&st);
        if st.valid {
            input.mil_on = Some(st.mil_on);
            input.readiness_read = true;
            input.readiness = readiness_from_status(&status);
        }

        progress(self, w("Fehlerspeicher", "Fault memory"), 16);
        let read = self.read_brand_faults();
        let family = self.code_family().to_string();
        input.faults_read = read.is_ok();
        let faults = read.unwrap_or_default();
        if input.faults_read {
            let new = self.faults_shown(&faults);
            self.emit(
                "faults",
                json!({ "rows": faults.iter().map(fault_row).collect::<Vec<_>>() }),
            );
            self.report_new_faults(&new);
        }
        let permanent = l("dauerhaft", "permanent");
        input.faults = faults
            .iter()
            .map(|f| {
                let stored = is_stored_kind(&f.kind);
                UsedCarFault {
                    code: f.code.clone(),
                    text: f.text.clone(),
                    kind: if stored {
                        FaultKind::Stored
                    } else if f.kind == permanent || f.kind == "permanent" {
                        FaultKind::Permanent
                    } else {
                        FaultKind::Pending
                    },
                    level: dtc_level(&f.code, &family, &f.kind),
                }
            })
            .collect();

        // Said by the search over all units, without what OBD has already.
        input.unit_faults = self.unit_faults.as_ref().map(|units| {
            let mut keys: Vec<_> = units.keys().collect();
            keys.sort_unstable();
            keys.iter()
                .flat_map(|key| &units[key])
                .filter(|f| !input.faults.iter().any(|known| known.code == f.code))
                .cloned()
                .collect()
        });

        progress(
            self,
            l(
                "Kilometerstand und letztes Löschen",
                "Mileage and last clearing",
            )
            .to_string(),
            22,
        );
        let supported = self.with_obd(|o| o.supported_pids());
        let mut fuel_code = None;
        for pid in [0xA6, 0x31, 0x30, 0x4E, 0x21, 0x51] {
            if !supported.is_empty() && !supported.contains(&pid) {
                continue;
            }
            let Some(value) = self.with_obd(|o| o.read_live(pid)) else {
                continue;
            };
            self.emit_live(&[to_row(&value)]);
            let v = Some(value.value);
            match pid {
                0xA6 => input.odometer_km = v,
                0x31 => input.distance_since_clear_km = v,
                0x30 => input.warm_ups = v,
                0x4E => input.minutes_since_clear = v,
                0x21 => input.mil_distance_km = v,
                _ => fuel_code = Some(value.value as i32),
            }
        }
        // What the engine control unit counted itself since the car was new.
        let lifetime = self.with_obd(|o| o.read_lifetime(&supported, false));
        input.lifetime_km = lifetime.distance_km.lifetime;
        self.emit("lifetime", json!({ "row": LifetimeRow::of(&lifetime) }));
        if let Some(code) = fuel_code {
            let drive = drive_from_fuel_type(code);
            if drive != Drive::Unknown {
                input.drive = drive;
            }
        }

        // The odometer of other control units: only identifiers documented
        // in a pack that fits this car.
        let odometers: Vec<CustomPid> = packs.iter().flat_map(|p| odometer_values(p)).collect();
        if !odometers.is_empty() {
            progress(
                self,
                l(
                    "Kilometerstand in weiteren Steuergeräten",
                    "Mileage in other control units",
                )
                .to_string(),
                30,
            );
            let readings = {
                let lookup_tables = self.active_car_lookup_tables();
                let active_settings = self.active_car_settings();
                let mut odometers = odometers.clone();
                self.append_derived_sources(&mut odometers);
                let mut elm = std::mem::take(&mut self.elm);
                let readings = {
                    let mut reader = CustomPidReader::new(&mut elm);
                    reader.set_lookup_tables(lookup_tables);
                    reader.set_car_settings(active_settings);
                    reader.set_before_formulas(Box::new(|list, readings, state| {
                        self.chained_derived_for_round(list, readings, state)
                    }));
                    reader.read_all(&odometers)
                };
                self.elm = elm;
                readings
            };
            for (pid, reading) in odometers.iter().zip(readings) {
                if reading.ok {
                    self.emit_live(&[to_row(&reading.value)]);
                    input.other_mileage.push(MileageReading {
                        source: pid.name.clone(),
                        km: reading.value.value,
                    });
                }
            }
        }

        if let Some(km) = self.cluster_km {
            input.other_mileage.push(MileageReading {
                source: l("Kombiinstrument", "Instrument cluster").to_string(),
                km,
            });
        }

        // The traction battery, pack by pack until one gives its health: a
        // model can have changed its battery control unit over the years (Zoe).
        if input.drive.electric() {
            for (pack, values) in battery_values(&packs, &obdb) {
                progress(self, l("Akku", "Battery").to_string(), 36);
                let next = self.read_battery(pack, &values);
                let battery = match input.battery.take() {
                    Some(first) => both(first, next),
                    None => next,
                };
                let done = battery.soh.is_some();
                input.battery = Some(battery);
                if done {
                    break;
                }
            }
        }

        // A short health check along the way.
        let mut health = HealthInput::default();
        health.set_status(&status);
        health.faults_read = input.faults_read;
        health.faults = faults.iter().map(analysis_fault).collect();
        let of_advice = family.clone();
        health.fault_level = Some(Arc::new(move |f: &ai::Fault| {
            dtc_level(&f.code, &family, &f.kind)
        }));
        health.fault_advice = Some(Arc::new(move |f: &ai::Fault| {
            dtc_safety(&f.code, &of_advice, &f.kind)
        }));
        progress(
            self,
            w(
                "Bauteilprüfung (Modus 06)",
                "Component monitoring (mode 06)",
            ),
            42,
        );
        let monitors = self.with_obd(|o| o.read_monitor_results());
        if self.link_over() {
            // Nothing of what follows would get an answer either.
            self.busy(false);
            return;
        }
        // An error is not "all tests passed".
        health.monitor_results_read = monitors.is_ok();
        health.monitor_results = monitors
            .unwrap_or_default()
            .iter()
            .map(analysis_monitor)
            .collect();
        if let Some(code) = fuel_code {
            health.fuel = health_check::fuel_type_from_obd(code);
        }
        health.engine = engine_limits(&vin, self.picked_for(&vin), health.fuel);
        let pids: Vec<i32> = health_check::health_live_pids()
            .iter()
            .copied()
            .filter(|p| supported.is_empty() || supported.contains(p))
            .collect();
        let start = clock::sample_seconds();
        let live_seconds = self.used_car_live_seconds.max(1);
        let seconds = f64::from(live_seconds);
        while !pids.is_empty() && clock::sample_seconds() - start < seconds && !self.cancelled() {
            let began = clock::worker_now();
            let round = now_ms();
            let values = self.with_obd(|o| o.read_live_batch(&pids, false));
            self.demo_round_over(began);
            let t = clock::sample_seconds() - start;
            let snapshot: Vec<ai::LiveValue> = values
                .iter()
                .map(|v| ai::LiveValue {
                    pid: v.pid,
                    value: v.value,
                })
                .collect();
            health.add_snapshot(&snapshot, t);
            let rows: Vec<LiveRow> = values.iter().map(to_row).collect();
            self.emit_live(&rows);
            let elapsed = clock::sample_seconds() - start;
            let left = (live_seconds - elapsed as i32).max(0);
            progress(
                self,
                args(
                    &w(
                        "Messwerte sammeln, noch %1 s",
                        "Collecting values, %1 s left",
                    ),
                    &[&left],
                ),
                (48 + (47.0 * elapsed / seconds) as i32).min(95),
            );
            if values.is_empty() {
                if self.link_over() {
                    break;
                }
                sleep_ms(100);
            }
            pace(round, health_check::SNAPSHOT_EVERY_MS);
        }
        if self.link_over() {
            // Half a check says nothing about the car.
            self.busy(false);
            return;
        }
        if !self.cancelled() {
            let report = health_check::run_health_check(&health);
            input.health = Some(HealthSummary {
                score: report.score,
                grade: report.grade,
                summary: report.summary.text(),
            });
        }

        let report = evaluate_used_car(&input);
        self.publish_checked_battery(input.battery.as_ref());
        let lifetime_row = LifetimeRow::of(&lifetime);
        self.publish_lifetime_values(lifetime_row.as_ref());
        let row = used_car_row(&input, &report, lifetime_row);
        progress(self, w("Fertig", "Done"), 100);
        self.emit("used_car_result", json!({ "row": row }));
        self.busy(false);
    }

    /// Publishes lifetime counter values already read from the car without
    /// initiating any new OBD request.
    pub(super) fn publish_lifetime_values(&mut self, row: Option<&LifetimeRow>) {
        use caruspex_record::BuiltInDerived;
        let dist = row.and_then(|r| (r.distance_km >= 0.0).then_some(r.distance_km));
        let fuel = row.and_then(|r| (r.fuel_litres >= 0.0).then_some(r.fuel_litres));
        let econ = row.and_then(|r| (r.consumption > 0.0).then_some(100.0 / r.consumption));
        let recent =
            row.and_then(|r| (r.recent_consumption > 0.0).then_some(100.0 / r.recent_consumption));
        self.publish_derived_values(&[
            (BuiltInDerived::VehicleLifetimeDistance, dist),
            (BuiltInDerived::VehicleLifetimeFuel, fuel),
            (BuiltInDerived::VehicleLifetimeEconomy, econ),
            (BuiltInDerived::VehicleRecentEconomy, recent),
        ]);
    }

    /// Distance, fuel and run time since the car was new; `row` is null for a
    /// car that gives out none of them.
    pub(super) fn read_lifetime(&mut self) {
        let mut row = None;
        if self.obd_ready && !self.truck_connected() {
            self.busy(true);
            let supported = self.with_obd(|o| o.supported_pids());
            row = LifetimeRow::of(&self.with_obd(|o| o.read_lifetime(&supported, false)));
            self.busy(false);
        }
        self.publish_lifetime_values(row.as_ref());
        self.emit("lifetime", json!({ "row": row }));
    }

    /// Health, charge and cell spread of the traction battery: the values
    /// of [`battery_values`], from the pack with this title.
    fn read_battery(&mut self, pack: String, values: &[(&'static str, CustomPid)]) -> BatteryFacts {
        let pids: Vec<CustomPid> = values.iter().map(|(_, pid)| pid.clone()).collect();
        let readings = {
            let lookup_tables = self.active_car_lookup_tables();
            let active_settings = self.active_car_settings();
            let mut pids = pids;
            self.append_derived_sources(&mut pids);
            let mut elm = std::mem::take(&mut self.elm);
            let readings = {
                let mut reader = CustomPidReader::new(&mut elm);
                reader.set_lookup_tables(lookup_tables);
                reader.set_car_settings(active_settings);
                reader.set_before_formulas(Box::new(|list, readings, state| {
                    self.chained_derived_for_round(list, readings, state)
                }));
                reader.read_all(&pids)
            };
            self.elm = elm;
            readings
        };
        let mut facts = BatteryFacts {
            pack,
            ..BatteryFacts::default()
        };
        let mut got = HashMap::new();
        for ((name, pid), reading) in values.iter().zip(readings) {
            if reading.ok {
                self.emit_live(&[to_row(&reading.value)]);
                let scale = if pid.unit == "mV" { 0.001 } else { 1.0 };
                got.insert(*name, reading.value.value * scale);
            } else if facts.error.is_empty() {
                facts.error = reading.error;
            }
        }
        facts.read = !got.is_empty();
        // The check knows these values by its own names, also in OBDb packs
        // whose short names differ.
        let battery_rows = self.battery_rows_named(&facts.pack, &got);
        self.emit_live(&battery_rows);
        judge_battery(&mut facts, &got);
        facts
    }
}

/// Health, charge and cell spread out of the values that came.
fn judge_battery(facts: &mut BatteryFacts, got: &HashMap<&str, f64>) {
    let [health, _, spread, charge, _] =
        caruspex_record::battery_values(|name| got.get(name).copied());
    facts.soh = health;
    facts.soc = charge;
    facts.cell_spread_v = spread;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same as in app/src/pages/ev/battery.test.ts.
    #[test]
    fn a_battery_computer_that_has_not_measured_yet_says_nothing() {
        let of = |values: &[(&'static str, f64)]| {
            let mut facts = BatteryFacts::default();
            judge_battery(&mut facts, &values.iter().copied().collect());
            (facts.soh, facts.soc, facts.cell_spread_v)
        };
        let empty = [("SOH", 0.0), ("Cell V max", 3.9), ("Cell V min", 0.0)];
        assert_eq!(of(&empty), (None, None, None));
        assert_eq!(of(&[("SOH", 0.0), ("SOH LBC", 88.0)]).0, Some(88.0));
        assert_eq!(of(&[("Full kWh", 0.0), ("BOL kWh", 40.0)]).0, None);
        // Empty, and cells that are all alike: both are real.
        assert_eq!(of(&[("SOC", 0.0)]).1, Some(0.0));
        assert_eq!(of(&[("Cell V diff", 0.0)]).2, Some(0.0));
    }

    /// 1J is the Golf IV and the Bora.
    const VIN: &str = "WVWZZZ1JZ2W123456";

    #[test]
    fn a_vin_of_several_models_names_them_until_the_owner_picks_one() {
        let open = used_car_identity(VIN, "");
        let facts = open.facts.unwrap();
        assert!(facts.vehicle.contains("Golf"), "{}", facts.vehicle);
        assert!(facts.vehicle.contains("Bora"), "{}", facts.vehicle);

        let found = catalog::match_vin(&decode_vin(VIN, 0));
        let cars = found.candidates("");
        assert!(cars.len() > 1);
        for g in cars {
            let key = format!("{}|{}|{}", g.brand, g.model, g.generation);
            let car = used_car_identity(VIN, &key);
            let facts = car.facts.unwrap();
            assert_eq!(facts.vehicle, catalog::display_name(g));
            assert_eq!((facts.year_from, facts.year_to), (g.year_from, g.year_to));
            // Values are only read when they fit whatever the car is.
            assert!(open.packs.iter().all(|p| car.packs.contains(p)), "{key}");
            let fits = |p: &&ObdbPack| car.obdb.iter().any(|other| other.id == p.id);
            assert!(open.obdb.iter().all(fits), "{key}");
        }
        // A model this VIN does not fit does not count.
        let other = used_car_identity(VIN, "Audi|A2|8Z").facts.unwrap();
        assert_eq!(other.vehicle, facts.vehicle);
    }

    #[test]
    fn a_vin_of_one_model_needs_no_word_of_the_owner() {
        let vin = "WAUZZZ8Z02N000001";
        let cars = catalog::match_vin(&decode_vin(vin, 0)).candidates("");
        assert_eq!(cars.len(), 1);
        assert_eq!((cars[0].brand, cars[0].model), ("Audi", "A2"));
        let facts = used_car_identity(vin, "").facts.unwrap();
        assert_eq!(facts.vehicle, catalog::display_name(cars[0]));
    }
}

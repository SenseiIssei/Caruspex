// The measure pages on top of core/analysis: trip computer, performance
// timer and battery test.
use std::sync::Mutex;

use caruspex_analysis::battery_test::{
    BatteryInput, BatteryReport, BatteryType, VoltageSample, battery_test_steps as steps,
    evaluate_battery as evaluate,
};
use caruspex_analysis::common::FuelType;
use caruspex_analysis::performance_timer::{
    PerformanceReport, SpeedSample, TimedRun, analyze_performance as analyze,
};
use caruspex_analysis::trip_computer::{FuelSource, TripComputer, TripConfig, TripSummary};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::rows::LiveRow;

fn fuel_type(code: i32) -> FuelType {
    match code {
        1 => FuelType::Petrol,
        2 => FuelType::Diesel,
        _ => FuelType::Unknown,
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TripConfigArg {
    pub fuel: i32,
    pub displacement_litres: f64,
    pub volumetric_efficiency: f64,
    pub fuel_price_per_litre: f64,
    pub max_gap_seconds: f64,
    pub live_window_seconds: f64,
}

/// The trip computer of the trip page. While started, every live value the
/// worker reads goes in, like TripPage::onLiveValue.
pub struct Trip {
    computer: TripComputer,
    running: bool,
}

impl Default for Trip {
    fn default() -> Self {
        Self {
            computer: TripComputer::new(TripConfig::default()),
            running: false,
        }
    }
}

pub(crate) type TripState = Mutex<Trip>;

impl Trip {
    pub fn reset(&mut self, config: &TripConfigArg) {
        self.computer = TripComputer::new(TripConfig {
            fuel: fuel_type(config.fuel),
            displacement_litres: config.displacement_litres,
            volumetric_efficiency: config.volumetric_efficiency,
            fuel_price_per_litre: config.fuel_price_per_litre,
            max_gap_seconds: config.max_gap_seconds,
            live_window_seconds: config.live_window_seconds,
        });
    }
    /// Another car was chosen: the trip ends here and its last summary goes
    /// to the car that drove it. The next car starts with an empty, stopped
    /// trip computer and its own engine and price.
    pub fn end_for_car_switch(&mut self, config: TripConfigArg) -> Value {
        self.running = false;
        let summary = summary_json(&self.computer.summary());
        let previous = *self.computer.config();
        self.computer = TripComputer::new(TripConfig {
            fuel: fuel_type(config.fuel),
            displacement_litres: config.displacement_litres,
            fuel_price_per_litre: config.fuel_price_per_litre,
            ..previous
        });
        summary
    }

    pub fn set_price(&mut self, per_litre: f64, from_now: bool) {
        self.computer.set_price(per_litre, from_now);
    }
    /// Starts or goes on. True for a new trip, one that counted nothing yet.
    pub fn start(&mut self) -> bool {
        if !self.running {
            self.computer.take_up();
        }
        self.running = true;
        let so_far = self.computer.summary();
        so_far.driving_seconds + so_far.gap_seconds <= 0.0
    }
    pub fn stop(&mut self) -> Value {
        self.running = false;
        summary_json(&self.computer.summary())
    }
    pub fn summary(&self) -> Value {
        summary_json(&self.computer.summary())
    }

    /// Idle time, idle fuel, idle fuel rate, CO2, CO2 per km, average speed,
    /// moving average speed and maximum speed, as the trip summary has them.
    /// What the trip has nothing for yet is missing, not 0.
    pub fn metrics(&self) -> [Option<f64>; 8] {
        let s = self.computer.summary();
        let driven = s.driving_seconds > 0.0;
        let burned = driven && s.fuel_source != FuelSource::None;
        [
            driven.then_some(s.idle_seconds),
            burned.then_some(s.idle_litres),
            (burned && s.idle_litres_per_hour > 0.0).then_some(s.idle_litres_per_hour),
            burned.then_some(s.co2_kg),
            (burned && s.co2_grams_per_km > 0.0).then_some(s.co2_grams_per_km),
            driven.then_some(s.average_speed_kmh),
            (s.moving_seconds > 0.0).then_some(s.average_moving_speed_kmh),
            driven.then_some(s.max_speed_kmh),
        ]
    }
    pub fn feed(&mut self, row: &LiveRow) {
        if self.running {
            feed_computer(&mut self.computer, row);
        }
    }
}

/// The engine of the connected car, for the statistics.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineArg {
    pub fuel: i32,
    pub displacement_litres: f64,
}

/// Fuel and distance of the statistics page. The same calculation as in the
/// trip computer, so both say the same about the same drive; only where they
/// begin and start again differs. Every live value goes in.
pub struct Statistics {
    computer: TripComputer,
    config: TripConfig,
    before: Totals,
}

/// What was counted before the engine was set to something else.
#[derive(Clone, Copy, Default)]
struct Totals {
    distance_km: f64,
    fuel_litres: f64,
    engine_seconds: f64,
    source: FuelSource,
}

impl Default for Statistics {
    fn default() -> Self {
        let config = TripConfig::default();
        Self {
            computer: TripComputer::new(config),
            config,
            before: Totals::default(),
        }
    }
}

pub(crate) type StatisticsState = Mutex<Statistics>;

/// What the statistics page counted for one car.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedStatistics {
    pub fuel: i32,
    pub displacement_litres: f64,
    pub distance_km: f64,
    pub fuel_litres: f64,
    pub engine_seconds: f64,
    pub source: i32,
}

impl SavedStatistics {
    fn validate(&self) -> Result<(), String> {
        let values = [
            self.displacement_litres,
            self.distance_km,
            self.fuel_litres,
            self.engine_seconds,
        ];
        if !(0..=2).contains(&self.fuel)
            || !(0..=3).contains(&self.source)
            || !values.iter().all(|v| v.is_finite() && *v >= 0.0)
        {
            return Err("damaged drive statistics".into());
        }
        Ok(())
    }
}

fn feed_computer(computer: &mut TripComputer, row: &LiveRow) {
    if row.is_missing() {
        computer.forget_sample(row.pid);
    } else {
        computer.add_sample(row.pid, row.value, row.time);
    }
}

impl Statistics {
    pub fn feed(&mut self, row: &LiveRow) {
        feed_computer(&mut self.computer, row);
    }

    /// The fuel and distance of the statistics page, to keep for a car.
    pub fn saved(&self) -> SavedStatistics {
        let t = self.totals();
        SavedStatistics {
            fuel: match self.config.fuel {
                FuelType::Unknown => 0,
                FuelType::Petrol => 1,
                FuelType::Diesel => 2,
            },
            displacement_litres: self.config.displacement_litres,
            distance_km: t.distance_km,
            fuel_litres: t.fuel_litres,
            engine_seconds: t.engine_seconds,
            source: match t.source {
                FuelSource::None => 0,
                FuelSource::FuelRate => 1,
                FuelSource::MassAirFlow => 2,
                FuelSource::SpeedDensity => 3,
            },
        }
    }

    /// Goes on with what was kept for the car. With `add_current`, what was
    /// read before the car was recognised stays and is added.
    pub fn restore(&mut self, saved: &SavedStatistics, add_current: bool) -> Result<(), String> {
        saved.validate()?;
        let source = match saved.source {
            1 => FuelSource::FuelRate,
            2 => FuelSource::MassAirFlow,
            3 => FuelSource::SpeedDensity,
            _ => FuelSource::None,
        };
        let mut before = Totals {
            distance_km: saved.distance_km,
            fuel_litres: saved.fuel_litres,
            engine_seconds: saved.engine_seconds,
            source,
        };
        if add_current {
            let current = std::mem::take(&mut self.before);
            before.distance_km += current.distance_km;
            before.fuel_litres += current.fuel_litres;
            before.engine_seconds += current.engine_seconds;
            if current.source != FuelSource::None {
                before.source = current.source;
            }
            self.before = before;
        } else {
            let config = TripConfig {
                fuel: fuel_type(saved.fuel),
                displacement_litres: saved.displacement_litres,
                ..TripConfig::default()
            };
            self.config = config;
            self.computer = TripComputer::new(config);
            self.before = before;
        }
        Ok(())
    }

    /// Starts again at zero, with the same engine.
    pub fn reset(&mut self) {
        self.computer.reset();
        self.before = Totals::default();
    }

    /// Another fuel or displacement counts for the whole measurement: the car
    /// is often recognised only after the first values came in.
    pub fn set_engine(&mut self, engine: EngineArg) {
        let config = TripConfig {
            fuel: fuel_type(engine.fuel),
            displacement_litres: engine.displacement_litres,
            ..TripConfig::default()
        };
        if config == self.config {
            return;
        }
        let mut before = self.totals();
        let computer = TripComputer::new(config);
        let from_air = || computer.fuel_rate_from_maf(1.0) / self.computer.fuel_rate_from_maf(1.0);
        before.fuel_litres *= match before.source {
            FuelSource::MassAirFlow => from_air(),
            FuelSource::SpeedDensity
                if config.displacement_litres > 0.0 && self.config.displacement_litres > 0.0 =>
            {
                from_air() * config.displacement_litres / self.config.displacement_litres
            }
            _ => 1.0,
        };
        self.before = before;
        self.computer = computer;
        self.config = config;
    }

    fn totals(&self) -> Totals {
        let s = self.computer.summary();
        Totals {
            distance_km: self.before.distance_km + s.distance_km,
            fuel_litres: self.before.fuel_litres + s.fuel_litres,
            engine_seconds: self.before.engine_seconds + s.driving_seconds,
            source: match s.fuel_source {
                FuelSource::None => self.before.source,
                known => known,
            },
        }
    }

    pub fn summary(&self) -> Value {
        let t = self.totals();
        let per = |amount: f64, of: f64| if of > 0.0 { amount / of } else { 0.0 };
        // As in the trip computer, an average needs 100 m.
        let average = if t.distance_km >= 0.1 {
            per(t.fuel_litres, t.distance_km) * 100.0
        } else {
            0.0
        };
        json!({
            "distanceKm": t.distance_km,
            "fuelLitres": t.fuel_litres,
            "averageLitresPer100Km": average,
            "litresPerHour": per(t.fuel_litres, t.engine_seconds) * 3600.0,
        })
    }
}

fn summary_json(s: &TripSummary) -> Value {
    json!({
        "distanceKm": s.distance_km,
        "fuelLitres": s.fuel_litres,
        "drivingSeconds": s.driving_seconds,
        "movingSeconds": s.moving_seconds,
        "idleSeconds": s.idle_seconds,
        "gapSeconds": s.gap_seconds,
        "averageLitresPer100Km": s.average_litres_per_100_km,
        "liveLitresPer100Km": s.live_litres_per_100_km,
        "liveLitresPerHour": s.live_litres_per_hour,
        "idleLitresPerHour": s.idle_litres_per_hour,
        "co2GramsPerKm": s.co2_grams_per_km,
        "co2Kg": s.co2_kg,
        "cost": s.cost,
        "averageSpeedKmh": s.average_speed_kmh,
        "averageMovingSpeedKmh": s.average_moving_speed_kmh,
        "maxSpeedKmh": s.max_speed_kmh,
        "idleShare": s.idle_share,
        "fuelSource": s.fuel_source as i32,
        "fuelIsRough": s.fuel_is_rough,
        "fuelNote": s.fuel_note.text(),
        "eco": {
            "total": s.eco.total,
            "smoothness": s.eco.smoothness,
            "engineSpeed": s.eco.engine_speed,
            "idling": s.eco.idling,
            "harshAccelerations": s.eco.harsh_accelerations,
            "harshBrakings": s.eco.harsh_brakings,
            "explanation": s.eco.explanation.text(),
        },
    })
}

#[derive(Deserialize)]
pub(crate) struct SpeedSampleArg {
    pub t: f64,
    pub kmh: f64,
}

fn run_json(r: &TimedRun) -> Value {
    json!({
        "found": r.found,
        "seconds": r.seconds,
        "startTime": r.start_time,
        "endTime": r.end_time,
        "distanceMeters": r.distance_meters,
        "trapSpeedKmh": r.trap_speed_kmh,
        "reliable": r.reliable,
    })
}

fn performance_json(r: &PerformanceReport) -> Value {
    json!({
        "zeroTo100": run_json(&r.zero_to_100),
        "eightyTo120": run_json(&r.eighty_to_120),
        "zeroTo60mph": run_json(&r.zero_to_60_mph),
        "quarterMile": run_json(&r.quarter_mile),
        "brake100To0": run_json(&r.brake_100_to_0),
        "sampleRateHz": r.sample_rate_hz,
        "accuracySeconds": r.accuracy_seconds,
        "samplesUsed": r.samples_used,
        "samplesDropped": r.samples_dropped,
        "accuracyHint": r.accuracy_hint.text(),
    })
}

pub(crate) fn analyze_performance(samples: &[SpeedSampleArg]) -> Value {
    let samples = samples
        .iter()
        .map(|s| SpeedSample { t: s.t, kmh: s.kmh })
        .collect();
    performance_json(&analyze(samples))
}

#[derive(Deserialize)]
pub(crate) struct VoltageSampleArg {
    pub t: f64,
    pub volts: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatteryInputArg {
    #[serde(rename = "type")]
    pub battery_type: i32,
    pub start_stop: bool,
    pub resting_volts: Option<f64>,
    pub minutes_since_engine_off: Option<f64>,
    pub cranking: Vec<VoltageSampleArg>,
    pub cranking_minimum_volts: Option<f64>,
    pub idle_volts: Option<f64>,
    pub loaded_volts: Option<f64>,
    pub ambient_celsius: Option<f64>,
}

fn battery_json(r: &BatteryReport) -> Value {
    json!({
        "overall": r.overall as i32,
        "stateOfChargePercent": r.state_of_charge_percent,
        "steps": r.steps.iter().map(|s| json!({
            "id": s.id,
            "level": s.level as i32,
            "volts": s.volts,
            "title": s.title.text(),
            "explanation": s.explanation.text(),
            "advice": s.advice.text(),
        })).collect::<Vec<_>>(),
        "missingSteps": r.missing_steps,
        "summary": r.summary.text(),
        "crankingSampleRateHz": r.cranking_sample_rate_hz,
    })
}

pub(crate) fn evaluate_battery(input: &BatteryInputArg) -> Value {
    let input = BatteryInput {
        battery_type: match input.battery_type {
            1 => BatteryType::Flooded,
            2 => BatteryType::Efb,
            3 => BatteryType::Agm,
            _ => BatteryType::Unknown,
        },
        start_stop: input.start_stop,
        resting_volts: input.resting_volts,
        minutes_since_engine_off: input.minutes_since_engine_off,
        cranking: input
            .cranking
            .iter()
            .map(|s| VoltageSample {
                t: s.t,
                volts: s.volts,
            })
            .collect(),
        cranking_minimum_volts: input.cranking_minimum_volts,
        idle_volts: input.idle_volts,
        loaded_volts: input.loaded_volts,
        ambient_celsius: input.ambient_celsius,
    };
    battery_json(&evaluate(&input))
}

pub(crate) fn battery_test_steps() -> Value {
    Value::Array(
        steps()
            .iter()
            .map(|s| json!({ "id": s.id, "instruction": s.instruction.get() }))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trip_takes_values_only_while_started() {
        let mut trip = Trip::default();
        let row = |pid: i32, value: f64, time: f64| LiveRow {
            pid,
            value,
            time,
            ..LiveRow::default()
        };
        trip.feed(&row(0x0D, 50.0, 1.0));
        assert_eq!(trip.summary()["distanceKm"], 0.0);
        trip.start();
        for i in 0..20 {
            trip.feed(&row(0x0D, 50.0, 2.0 + f64::from(i)));
        }
        let s = trip.stop();
        assert!(s["distanceKm"].as_f64().unwrap() > 0.1, "{s}");
        assert!(battery_test_steps().as_array().unwrap().len() >= 3);
    }

    #[test]
    fn a_trip_adds_nothing_for_the_time_it_stood_still() {
        let row = |time: f64| LiveRow {
            pid: 0x0D,
            value: 90.0,
            time,
            ..LiveRow::default()
        };
        let drive = |trip: &mut Trip, from: f64| {
            trip.start();
            for i in 0..=40 {
                trip.feed(&row(from + f64::from(i)));
            }
            trip.stop()["distanceKm"].as_f64().unwrap()
        };
        // 40 s at 90 km/h are one kilometre. The clock after the break goes
        // on a little later, a long time later, or from the start again.
        for from in [43.0, 500.0, 0.0, 38.0] {
            let mut trip = Trip::default();
            assert!((drive(&mut trip, 0.0) - 1.0).abs() < 1e-6);
            let both = drive(&mut trip, from);
            assert!((both - 2.0).abs() < 1e-6, "{both} km from {from} s");
        }
    }

    #[test]
    fn a_missing_value_is_no_zero_for_the_trip_or_the_statistics() {
        let marker = |pid: i32, t: i32| LiveRow {
            text: "\u{a0}".into(),
            reason: "no value".into(),
            ..live(pid, 0.0, t)
        };
        let derived = LiveRow {
            text: "\u{a0}".into(),
            ..live(0x0D, 0.0, 5)
        };
        let config = TripConfigArg {
            fuel: 1,
            displacement_litres: 1.4,
            volumetric_efficiency: 0.85,
            fuel_price_per_litre: 0.0,
            max_gap_seconds: 5.0,
            live_window_seconds: 5.0,
        };
        for missing in [
            vec![marker(0x0D, 5), marker(0x0C, 5), marker(0x5E, 5)],
            vec![derived, marker(0x0C, 5), marker(0x5E, 5)],
        ] {
            let mut trip = Trip::default();
            trip.reset(&config);
            trip.start();
            let mut stats = Statistics::default();
            stats.set_engine(PETROL);
            let mut send = |r: LiveRow| {
                trip.feed(&r);
                stats.feed(&r);
            };
            for t in 0..5 {
                send(live(0x0D, 36.0, t));
                send(live(0x0C, 2000.0, t));
                send(live(0x5E, 7.2, t));
            }
            for r in missing {
                send(r);
            }
            let before = (trip.summary(), stats.summary());
            // A real zero is still a reading: it only advances the time here.
            trip.feed(&live(0x05, 0.0, 6));
            stats.feed(&live(0x05, 0.0, 6));
            trip.feed(&live(0x05, 0.0, 7));
            stats.feed(&live(0x05, 0.0, 7));
            let after = (trip.summary(), stats.summary());
            for (a, b) in [(&before.0, &after.0), (&before.1, &after.1)] {
                assert!(number(a, "distanceKm") > 0.0, "{a}");
                assert_eq!(a["distanceKm"], b["distanceKm"], "{b}");
                assert_eq!(a["fuelLitres"], b["fuelLitres"], "{b}");
                assert_eq!(a["drivingSeconds"], b["drivingSeconds"], "{b}");
            }
            // The next real readings count again, whatever the speed before.
            for t in 8..12 {
                for (pid, value) in [(0x0D, 200.0), (0x0C, 0.0)] {
                    trip.feed(&live(pid, value, t));
                    stats.feed(&live(pid, value, t));
                }
            }
            assert!(
                number(&trip.summary(), "distanceKm") > number(&after.0, "distanceKm"),
                "{}",
                trip.summary()
            );
            assert!(
                number(&stats.summary(), "distanceKm") > number(&after.1, "distanceKm"),
                "{}",
                stats.summary()
            );
        }
    }

    fn number(v: &Value, name: &str) -> f64 {
        v[name].as_f64().unwrap()
    }

    /// The same values into the trip computer and into the statistics, one
    /// round a second.
    fn drive(seconds: i32, values: &[(i32, f64)]) -> (Value, Value) {
        let mut trip = Trip::default();
        trip.reset(&TripConfigArg {
            fuel: 1,
            displacement_litres: 1.4,
            volumetric_efficiency: 0.85,
            fuel_price_per_litre: 0.0,
            max_gap_seconds: 5.0,
            live_window_seconds: 5.0,
        });
        trip.start();
        let mut stats = Statistics::default();
        stats.set_engine(PETROL);
        feed(&mut stats, 0, seconds, values);
        for t in 0..=seconds {
            for &(pid, value) in values {
                trip.feed(&live(pid, value, t));
            }
        }
        (trip.stop(), stats.summary())
    }

    const PETROL: EngineArg = EngineArg {
        fuel: 1,
        displacement_litres: 1.4,
    };

    fn live(pid: i32, value: f64, t: i32) -> LiveRow {
        LiveRow {
            pid,
            value,
            time: f64::from(t),
            ..LiveRow::default()
        }
    }

    fn feed(stats: &mut Statistics, from: i32, to: i32, values: &[(i32, f64)]) {
        for t in from..=to {
            for &(pid, value) in values {
                stats.feed(&live(pid, value, t));
            }
        }
    }

    #[test]
    fn statistics_and_trip_computer_say_the_same_about_a_drive() {
        let cases: [&[(i32, f64)]; 4] = [
            // The fuel rate the engine names, before the air mass.
            &[(0x0D, 50.0), (0x0C, 2000.0), (0x5E, 4.0), (0x10, 40.0)],
            &[(0x0D, 50.0), (0x0C, 2000.0), (0x10, 12.0)],
            // No air mass sensor: from the pressure in the intake.
            &[(0x0D, 50.0), (0x0C, 2000.0), (0x0B, 45.0), (0x0F, 25.0)],
            // Rolling with the engine off burns nothing.
            &[(0x0D, 50.0), (0x0C, 0.0), (0x10, 0.6)],
        ];
        for (i, values) in cases.into_iter().enumerate() {
            let (trip, stats) = drive(600, values);
            for name in ["distanceKm", "fuelLitres", "averageLitresPer100Km"] {
                assert_eq!(trip[name], stats[name], "{name} of case {i}");
            }
            assert!(number(&stats, "distanceKm") > 8.0);
            assert_eq!(number(&stats, "fuelLitres") > 0.0, i < 3, "case {i}");
        }
    }

    #[test]
    fn statistics_start_again_by_themselves() {
        let mut stats = Statistics::default();
        stats.set_engine(PETROL);
        feed(&mut stats, 0, 60, &[(0x0C, 800.0), (0x5E, 0.6)]);
        // A break adds neither fuel nor time.
        feed(&mut stats, 3000, 3060, &[(0x0C, 800.0), (0x5E, 0.6)]);
        assert!((number(&stats.summary(), "litresPerHour") - 0.6).abs() < 1e-9);
        stats.reset();
        assert_eq!(number(&stats.summary(), "fuelLitres"), 0.0);
        assert_eq!(number(&stats.summary(), "litresPerHour"), 0.0);
        // The engine stays known.
        let drive = [(0x0D, 50.0), (0x0C, 2000.0), (0x0B, 45.0), (0x0F, 25.0)];
        feed(&mut stats, 4000, 4060, &drive);
        assert!(number(&stats.summary(), "fuelLitres") > 0.0);
    }

    #[test]
    fn a_fuel_set_later_counts_for_the_whole_measurement() {
        const DIESEL: EngineArg = EngineArg {
            fuel: 2,
            displacement_litres: 2.0,
        };
        let air = [(0x0D, 50.0), (0x0C, 2000.0), (0x10, 12.0)];
        let pressure = [(0x0D, 50.0), (0x0C, 2000.0), (0x0B, 45.0), (0x0F, 25.0)];
        let rate = [(0x0D, 50.0), (0x0C, 2000.0), (0x5E, 4.0)];
        for values in [&air[..], &pressure[..], &rate[..]] {
            let mut late = Statistics::default();
            late.set_engine(PETROL);
            feed(&mut late, 0, 600, values);
            // As it is typed in, no value between.
            late.set_engine(EngineArg {
                displacement_litres: 1.0,
                ..DIESEL
            });
            late.set_engine(DIESEL);
            let mut early = Statistics::default();
            early.set_engine(DIESEL);
            feed(&mut early, 0, 600, values);
            let (late, early) = (late.summary(), early.summary());
            for name in ["distanceKm", "fuelLitres", "litresPerHour"] {
                let (a, b) = (number(&late, name), number(&early, name));
                assert!((a - b).abs() < 1e-9, "{name}: {a} and {b}");
            }
        }
    }

    #[test]
    fn performance_and_battery_shapes() {
        let samples: Vec<SpeedSampleArg> = (0..120)
            .map(|i| SpeedSampleArg {
                t: f64::from(i) * 0.1,
                kmh: (f64::from(i) * 1.2).min(130.0),
            })
            .collect();
        let report = analyze_performance(&samples);
        assert!(report["zeroTo100"]["found"].as_bool().unwrap());
        let battery = evaluate_battery(&BatteryInputArg {
            battery_type: 1,
            start_stop: false,
            resting_volts: Some(12.6),
            minutes_since_engine_off: Some(120.0),
            cranking: vec![],
            cranking_minimum_volts: None,
            idle_volts: Some(14.1),
            loaded_volts: None,
            ambient_celsius: None,
        });
        assert!(battery["stateOfChargePercent"].as_i64().is_some());
    }
}

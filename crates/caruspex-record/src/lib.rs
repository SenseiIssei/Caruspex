//! Recordings and replay of adapter sessions, custom values (Torque CSV,
//! equations, manufacturer PID packs, the packs imported from OBDb) and the
//! small JSON writer of the console tool.
#![forbid(unsafe_code)]

pub mod below_empty;
mod car_check;
pub mod custom_pids;
#[rustfmt::skip]
mod generated;
pub mod drive_log;
pub mod fuel_economy;
pub mod fuel_source;
pub mod json_writer;
pub mod live_log;
pub mod mask;
pub mod obdb;
pub mod pid_packs;
pub mod recording;
pub mod report;
pub mod session;
pub mod share;
mod single_bytes;
mod stn;
pub mod twins;

pub use below_empty::{BelowEmpty, compute_reserve_remaining, learned_reserve};
pub use car_check::{traffic_facts, zip};
pub use custom_pids::{
    AddressBytes, Ambiguity, CAR_KEY_BASE, CarSetting, CarSettings, CarValue, ChainStage,
    ChainTarget, ChainValue, CurveKind, CurveOwner, CurveSample, CustomPid, CustomPidReader,
    CustomReading, CycleError, DirectAsk, EquationFault, EquationState, EquationValue,
    EquationValues, ExclusiveHelperMap, LegacySelfRef, LocalHelper, LookupTables, NoValue,
    OutsideConsumer, PACK_KEY_BASE, Sources, StageValues, TorqueEquation, USER_KEY_BASE,
    UnitAnswer, ambiguities, car_setting_pid, chains_in_cycles, check_cycles, convert_stage_output,
    convert_stage_unit, curve_owner, custom_is_text, dependency_cycle, detect_legacy_self_refs,
    equation_sources, exclusive_helpers, imported_formulas_in_or_reading_loops, is_custom_key,
    parse_request_hex, parse_torque_csv, read_custom, single_unit, stage_is_identity, standard_pid,
    start_curve_samples, take_curve_samples, values_by_unit, write_torque_csv,
};
pub use drive_log::read_drive;
pub use fuel_economy::{
    BUILTIN_DERIVED_KEY_BASE, BuiltInDerived, FuelEconomyIntegrator, FuelRateInputs,
    FuelRateReading, FuelRateSource, FuelTotalsSnapshot, Increment, MAX_GAP_SECS, PairedTotals,
    RecentWindowConfig, battery_values, compute_distance_to_empty, compute_fuel_rate,
    compute_fuel_remaining, economy_km_per_l, instant_cost_per_km, trip_cost_per_km,
};
pub use fuel_source::{
    FuelHit, FuelSearch, car_known, decide_fuel_answers, exact_fuel_candidates,
    family_fuel_candidates, header_fits_protocol, resolve_fuel_key,
};
pub use json_writer::{JsonWriter, ToJson};
pub use live_log::{LiveFrame, live_frames};
pub use mask::{VIN_KEEP, mask_private, plain_port};
pub use obdb::{
    BatteryValue, OBDB_KEY_BASE, ObdbPack, ObdbStats, obdb_battery_values, obdb_pack,
    obdb_pack_pids, obdb_packs, obdb_packs_for, obdb_pid, obdb_search, obdb_stats,
};
pub use pid_packs::{
    NamedValue, built_in_packs, built_in_pid, car_packs_for, listen_pack_cars, listen_packs_for,
    odometer_values, pack_brand, pack_category, pack_listens, pack_names, pack_names_cars,
    pack_pids, pack_title, pack_title_en, pack_values_en, packs_for_model,
};
pub use recording::{
    RECORDING_VERSION, RawLog, RecordedDirection, RecordedEvent, Recording, RecordingHandle,
    RecordingInfo, RecordingMeta, RecordingTransport, ReplayClock, ReplayPacing, ReplayTransport,
    SharedReplayTransport, active_recording, describe_recording, load_recording, parse_recording,
    recording_summary, start_recording, stop_recording, write_recording,
};
pub use report::{
    Known, LogView, ProblemReport, REPORT_BYTES, REPORT_VERSION, Trace, clean_shown, clean_text,
    holds_known, pack_report, unpack_report,
};
pub use session::ExtendedSessions;
pub use share::{
    SharePreview, SharedRecording, VIN_HIDDEN, find_vins, share_recording, share_recording_with,
};
pub use twins::twin_keys;

//! The shape of a car for the 3D X-ray view: outer dimensions and where the
//! engine, the driven axles, the motors and the batteries sit.
//!
//! Nothing here comes from construction data (that belongs to the makers).
//! The dimensions come from the makers' published technical data for a few
//! popular generations Wikidata lacks (`data/dimensions_manual.csv`, with the
//! document per row), from Wikidata (CC0) where it has them for the
//! generation (`tools/gen_dimensions.py`, about half of the catalog), and are
//! estimates of the model (`size` in `data/shapes/`) or typical values per
//! body type and era otherwise; the drivetrain follows a short rule, with the
//! corrections of single generations in `data/shapes/` (`drive`, `motor`):
//!
//! - A pure electric car has its battery in the floor and one motor on the
//!   axle its platform drives (rear for Tesla, BMW, the Volkswagen ID family
//!   and the like, otherwise front), two motors for large electric SUVs and
//!   the dual motor Teslas.
//! - A combustion engine sits in front and across (transverse) with front
//!   wheel drive, the layout of most cars since the 1980s.
//! - A short table lists the exceptions: brands and models with the engine
//!   along the car (BMW, Mercedes outside the compact class, Audi from the
//!   A4 upwards, Jaguar, Land Rover, Subaru's boxer, pick-ups and so on),
//!   mid engines (Boxster, Cayman, most Ferraris, R8, Elise) and rear
//!   engines (911, Beetle, Smart Fortwo, Twingo III).
//! - A hybrid keeps that layout and adds a motor at the gearbox and a small
//!   battery under the rear seat; a plug-in hybrid a larger one.
//! - A motorcycle has its engine in the frame between the wheels and drives
//!   the rear wheel.
//!
//! A value Wikidata lacks for a generation that has others is derived from
//! the typical ones in proportion (a missing wheelbase from the real length),
//! and [`Dimensions::measured`] says which values are real.

use crate::catalog::{
    BodyType, PT_DIESEL, PT_ELECTRIC, PT_GAS, PT_HYBRID, PT_PETROL, PT_PLUG_IN, VehicleGeneration,
};
use crate::generated::dimensions::MEASURED;
use crate::shapes;
use caruspex_i18n::l;

/// Values of one catalog generation from the makers' data and Wikidata
/// (generated table), in millimetres and kilograms, 0 where neither has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measured {
    pub brand: &'static str,
    pub model: &'static str,
    pub generation: &'static str,
    pub length: u32,
    pub width: u32,
    pub height: u32,
    pub wheelbase: u32,
    pub track: u32,
    pub mass: u32,
    /// The Wikidata item ids the values come from, "|" between several.
    pub item: &'static str,
    /// The maker's document (with its year) of the values listed by hand in
    /// `data/dimensions_manual.csv`, [`REGISTER`] when the Dutch vehicle
    /// register filled in values, "" when all come from Wikidata.
    pub doc: &'static str,
}

/// [`Measured::doc`] of the values from the open data of the Dutch vehicle
/// register (CC0, `data/rdw/dimensions.csv`).
pub const REGISTER: &str = "RDW Open Data, Gekentekende voertuigen";

/// Bits of [`Dimensions::measured`]: which values are real.
pub(crate) const MEASURED_LENGTH: u8 = 1;
pub(crate) const MEASURED_WIDTH: u8 = 2;
pub(crate) const MEASURED_HEIGHT: u8 = 4;
pub(crate) const MEASURED_WHEELBASE: u8 = 8;
pub(crate) const MEASURED_TRACK: u8 = 16;

/// Outer dimensions in millimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dimensions {
    pub length: u32,
    pub width: u32,
    pub height: u32,
    pub wheelbase: u32,
    /// Distance between the centres of the left and right wheels.
    pub track: u32,
    /// Outer diameter of a wheel with its tyre.
    pub wheel: u32,
    /// `MEASURED_*` bits of the values that are real (from Wikidata); the
    /// others are typical or derived from the real ones.
    pub measured: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimensionSource {
    /// Typical values for the body type and era.
    Typical,
    /// Rounded estimates for this model (`data/shapes/`), no sourced ones.
    Estimate,
    /// Length or wheelbase (and what else Wikidata has) of this generation
    /// from Wikidata.
    Wikidata,
    /// Length or wheelbase from the technical data the maker published
    /// ([`dimension_document`] names it), the rest from Wikidata or typical.
    Manufacturer,
    /// Length and wheelbase from the Dutch vehicle register, in whole
    /// centimetres, because Wikidata and the maker's table have neither.
    Register,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineLayout {
    /// No combustion engine.
    None,
    FrontTransverse,
    FrontLongitudinal,
    /// Between the cabin and the rear axle.
    Mid,
    /// Behind the rear axle.
    Rear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrivenAxles {
    Front,
    Rear,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TractionBattery {
    None,
    /// Hybrid without a plug: a small pack under the rear seat.
    Hybrid,
    /// Plug-in hybrid: a larger pack under the rear seat and boot floor.
    PlugIn,
    /// Electric car: the whole floor between the axles.
    Floor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drivetrain {
    pub engine: EngineLayout,
    pub driven: DrivenAxles,
    pub front_motor: bool,
    pub rear_motor: bool,
    pub battery: TractionBattery,
    /// Petrol, diesel or gas tank.
    pub fuel_tank: bool,
}

// --- Dimensions ------------------------------------------------------------------

/// Length, width, height, wheelbase, track of a car from about 1995 to 2009.
fn base_dimensions(body: BodyType) -> [u32; 5] {
    match body {
        BodyType::Hatchback => [4120, 1720, 1470, 2540, 1490],
        BodyType::Sedan => [4620, 1770, 1440, 2710, 1530],
        BodyType::Estate => [4600, 1770, 1490, 2690, 1530],
        BodyType::Suv => [4520, 1850, 1690, 2670, 1580],
        // Trucks take the van's shape in the X-ray view.
        BodyType::Van | BodyType::Truck => [4900, 1910, 1950, 3000, 1630],
        BodyType::Coupe => [4450, 1790, 1360, 2620, 1530],
        BodyType::Convertible => [4380, 1770, 1390, 2580, 1510],
        BodyType::Pickup => [5250, 1860, 1790, 3090, 1570],
        BodyType::Mpv => [4560, 1800, 1640, 2760, 1540],
        BodyType::Microcar => [2700, 1560, 1550, 1870, 1360],
        BodyType::Roadster => [4020, 1740, 1270, 2420, 1480],
        // A mid-size motorcycle: width over the handlebar, the track is the
        // width of the rear tyre.
        BodyType::Motorcycle => [2150, 850, 1250, 1450, 180],
    }
}

/// Typical outer dimensions of a car of this body type and year. Cars grew
/// over the decades, so older ones come out a little smaller and newer ones
/// a little larger, with bigger wheels.
pub fn typical_dimensions(body: BodyType, year: i32) -> Dimensions {
    let [length, width, height, wheelbase, track] = base_dimensions(body);
    // Per mille: length, width, wheelbase and track; height stays.
    let (grow, wide, wheel) = if year > 0 && year < 1995 {
        (960, 950, 590)
    } else if year >= 2010 {
        (1030, 1035, 670)
    } else {
        (1000, 1000, 630)
    };
    let wheel = match body {
        BodyType::Suv | BodyType::Pickup => wheel + 80,
        BodyType::Van | BodyType::Truck => wheel + 30,
        BodyType::Microcar => wheel - 60,
        _ => wheel,
    };
    let scale = |v: u32, per_mille: u32| (v * per_mille + 500) / 1000;
    Dimensions {
        length: scale(length, grow),
        width: scale(width, wide),
        height,
        wheelbase: scale(wheelbase, grow),
        track: scale(track, wide),
        wheel,
        measured: 0,
    }
}

/// The Wikidata values of a generation, if it has any.
pub(crate) fn measured_for(g: &VehicleGeneration) -> Option<&'static Measured> {
    MEASURED
        .binary_search_by(|m| {
            (
                m.brand.as_bytes(),
                m.model.as_bytes(),
                m.generation.as_bytes(),
            )
                .cmp(&(
                    g.brand.as_bytes(),
                    g.model.as_bytes(),
                    g.generation.as_bytes(),
                ))
        })
        .ok()
        .map(|i| &MEASURED[i])
}

/// Typical dimensions with the real values put in. A value Wikidata lacks
/// follows the real ones in proportion: wheelbase and length from each
/// other, track from the width, so a short car keeps a short wheelbase.
pub(crate) fn merge_measured(typical: Dimensions, m: &Measured) -> Dimensions {
    let ratio = |real: u32, typ: u32, value: u32| -> u32 {
        if real == 0 || typ == 0 {
            value
        } else {
            ((u64::from(value) * u64::from(real) + u64::from(typ) / 2) / u64::from(typ)) as u32
        }
    };
    let mut d = typical;
    let mut measured = 0;
    // Length and wheelbase stand for each other's proportion.
    let (length, wheelbase) = match (m.length, m.wheelbase) {
        (0, 0) => (typical.length, typical.wheelbase),
        (0, wb) => (ratio(wb, typical.wheelbase, typical.length), wb),
        (len, 0) => (len, ratio(len, typical.length, typical.wheelbase)),
        (len, wb) => (len, wb),
    };
    d.length = length;
    d.wheelbase = wheelbase.min(length * 4 / 5);
    if m.length > 0 {
        measured |= MEASURED_LENGTH;
    }
    if m.wheelbase > 0 && d.wheelbase == m.wheelbase {
        measured |= MEASURED_WHEELBASE;
    }
    if m.width > 0 {
        d.width = m.width;
        measured |= MEASURED_WIDTH;
    }
    d.track = if m.track > 0 {
        measured |= MEASURED_TRACK;
        m.track
    } else {
        ratio(d.width, typical.width, typical.track)
    };
    d.track = d.track.min(d.width.saturating_sub(150));
    if m.height > 0 {
        d.height = m.height;
        measured |= MEASURED_HEIGHT;
    }
    // The wheel stays typical, but fits under the real roof.
    d.wheel = d.wheel.min(d.height / 2);
    d.measured = measured;
    d
}

/// The estimated size of a model in place of the typical one of its class;
/// track and wheel follow in proportion.
fn estimated(typical: Dimensions, e: shapes::Estimate) -> Dimensions {
    let track = (typical.track * e.width + typical.width / 2) / typical.width.max(1);
    Dimensions {
        length: e.length,
        width: e.width,
        height: e.height,
        wheelbase: e.wheelbase.min(e.length * 4 / 5),
        track: track.min(e.width.saturating_sub(150)),
        wheel: typical.wheel.min(e.height / 2),
        measured: 0,
    }
}

/// The dimensions for one generation: from Wikidata where it has its length
/// or wheelbase, otherwise estimated for the model or typical for its body
/// type and year. Sourced values always win over the estimates, which only
/// fill what is missing.
pub fn dimensions_for(g: &VehicleGeneration, year: i32) -> (Dimensions, DimensionSource) {
    let year = if year > 0 { year } else { g.year_from };
    let typical = typical_dimensions(g.body, year);
    let estimate = shapes::own_shape(g).and_then(shapes::Row::estimate);
    let (typical, unsourced) = match estimate {
        Some(e) => (estimated(typical, e), DimensionSource::Estimate),
        None => (typical, DimensionSource::Typical),
    };
    match measured_for(g) {
        Some(m) if m.doc == REGISTER && m.item.is_empty() => {
            (merge_measured(typical, m), DimensionSource::Register)
        }
        Some(m) if (m.length > 0 || m.wheelbase > 0) && !m.doc.is_empty() && m.doc != REGISTER => {
            (merge_measured(typical, m), DimensionSource::Manufacturer)
        }
        Some(m) if m.length > 0 || m.wheelbase > 0 => {
            (merge_measured(typical, m), DimensionSource::Wikidata)
        }
        Some(m) => (merge_measured(typical, m), unsourced),
        None => (typical, unsourced),
    }
}

/// The Wikidata item a generation's values come from (the first of several),
/// "" without.
pub fn wikidata_item(g: &VehicleGeneration) -> &'static str {
    measured_for(g)
        .map(|m| m.item.split('|').next().unwrap_or(""))
        .unwrap_or("")
}

/// The maker's document a generation's values come from (name and year) or
/// the register that filled in values, "" when all come from Wikidata.
pub fn dimension_document(g: &VehicleGeneration) -> &'static str {
    measured_for(g).map_or("", |m| m.doc)
}

/// Empty weight from Wikidata in kilograms, 0 if it has none.
pub fn wikidata_mass(g: &VehicleGeneration) -> u32 {
    measured_for(g).map_or(0, |m| m.mass)
}

pub fn dimension_source_text(source: DimensionSource) -> &'static str {
    match source {
        DimensionSource::Typical => l(
            "Typische Maße für diesen Aufbau und dieses Baujahr, nicht die genauen des Modells.",
            "Typical dimensions for this body type and year, not the exact ones of the model.",
        ),
        DimensionSource::Estimate => l(
            "Geschätzte, gerundete Maße dieses Modells, die Form ist ihm nachempfunden; genaue Werte aus einer belegten Quelle fehlen noch.",
            "Estimated, rounded dimensions of this model, the shape is modelled after it; exact values from a documented source are still missing.",
        ),
        DimensionSource::Wikidata => l(
            "Maße dieses Modells aus Wikidata, die Form ist ihm nachempfunden; mit ≈ markierte Werte fehlen dort und sind geschätzt.",
            "Dimensions of this model from Wikidata, the shape is modelled after it; values marked ≈ are missing there and estimated.",
        ),
        DimensionSource::Manufacturer => l(
            "Maße dieses Modells aus den technischen Daten des Herstellers, die Form ist ihm nachempfunden; mit ≈ markierte Werte fehlen dort und sind geschätzt.",
            "Dimensions of this model from the maker's technical data, the shape is modelled after it; values marked ≈ are missing there and estimated.",
        ),
        DimensionSource::Register => l(
            "Maße dieses Modells aus dem niederländischen Fahrzeugregister (RDW), auf den Zentimeter genau, die Form ist ihm nachempfunden; mit ≈ markierte Werte fehlen dort und sind geschätzt.",
            "Dimensions of this model from the Dutch vehicle register (RDW), exact to one centimetre, the shape is modelled after it; values marked ≈ are missing there and estimated.",
        ),
    }
}

// --- Drivetrain -------------------------------------------------------------------

/// The engine variant the model shows by default: the first combustion
/// engine the generation has, electric only when there is no other.
pub fn default_powertrain(powertrains: u32) -> u32 {
    for flag in [
        PT_PETROL,
        PT_DIESEL,
        PT_GAS,
        PT_HYBRID,
        PT_PLUG_IN,
        PT_ELECTRIC,
    ] {
        if powertrains & flag != 0 {
            return flag;
        }
    }
    PT_PETROL
}

/// Every single variant of a flag set, in the order of [`default_powertrain`].
pub fn powertrain_variants(powertrains: u32) -> Vec<u32> {
    [
        PT_PETROL,
        PT_DIESEL,
        PT_GAS,
        PT_HYBRID,
        PT_PLUG_IN,
        PT_ELECTRIC,
    ]
    .into_iter()
    .filter(|flag| powertrains & flag != 0)
    .collect()
}

struct Exception {
    brand: &'static str,
    /// Prefix of the model name, "" for every model of the brand.
    model: &'static str,
    from: i32,
    to: i32,
    engine: EngineLayout,
    driven: DrivenAxles,
}

const fn ex(
    brand: &'static str,
    model: &'static str,
    engine: EngineLayout,
    driven: DrivenAxles,
) -> Exception {
    Exception {
        brand,
        model,
        from: 0,
        to: 9999,
        engine,
        driven,
    }
}

const fn ex_years(
    brand: &'static str,
    model: &'static str,
    from: i32,
    to: i32,
    engine: EngineLayout,
    driven: DrivenAxles,
) -> Exception {
    Exception {
        brand,
        model,
        from,
        to,
        engine,
        driven,
    }
}

use DrivenAxles::{All, Front, Rear};
use EngineLayout::{FrontLongitudinal as Long, FrontTransverse as Across, Mid, Rear as Back};

/// The first matching row wins, so the specific rows come before the rule
/// for the whole brand.
const EXCEPTIONS: &[Exception] = &[
    // Rear and mid engines.
    ex("Porsche", "911", Back, Rear),
    ex("Porsche", "718", Mid, Rear),
    ex("Porsche", "Boxster", Mid, Rear),
    ex("Porsche", "Cayman", Mid, Rear),
    ex("Porsche", "Carrera GT", Mid, Rear),
    ex("Porsche", "918", Mid, All),
    ex("Porsche", "Cayenne", Long, All),
    ex("Porsche", "Macan", Long, All),
    ex("Porsche", "", Long, Rear),
    ex("Volkswagen", "Käfer", Back, Rear),
    ex("Smart", "Fortwo", Back, Rear),
    ex("Smart", "Roadster", Back, Rear),
    ex_years("Smart", "Forfour", 2014, 9999, Back, Rear),
    ex_years("Renault", "Twingo", 2014, 2024, Back, Rear),
    ex("DeLorean", "", Back, Rear),
    ex("Škoda", "105", Back, Rear),
    ex("Ferrari", "456", Long, Rear),
    ex("Ferrari", "550", Long, Rear),
    ex("Ferrari", "575", Long, Rear),
    ex("Ferrari", "599", Long, Rear),
    ex("Ferrari", "612", Long, Rear),
    ex("Ferrari", "812", Long, Rear),
    ex("Ferrari", "California", Long, Rear),
    ex("Ferrari", "F12", Long, Rear),
    ex("Ferrari", "FF", Long, All),
    ex("Ferrari", "Portofino", Long, Rear),
    ex("Ferrari", "Purosangue", Long, All),
    ex("Ferrari", "Roma", Long, Rear),
    ex("Ferrari", "", Mid, Rear),
    ex("Lamborghini", "Urus", Long, All),
    ex("Lamborghini", "", Mid, All),
    ex("McLaren", "", Mid, Rear),
    ex("Lotus", "Elise", Mid, Rear),
    ex("Lotus", "Exige", Mid, Rear),
    ex("Lotus", "Evora", Mid, Rear),
    ex("Lotus", "Emira", Mid, Rear),
    ex("Lotus", "Esprit", Mid, Rear),
    ex("Audi", "R8", Mid, All),
    ex("Honda", "NSX", Mid, Rear),
    ex("Alpine", "A110", Mid, Rear),
    ex("Alpine", "A610", Back, Rear),
    ex("Toyota", "MR2", Mid, Rear),
    ex("Alfa Romeo", "4C", Mid, Rear),
    // Engine along the car.
    ex("Audi", "A1", Across, Front),
    ex("Audi", "A2", Across, Front),
    ex("Audi", "A3", Across, Front),
    ex("Audi", "Q2", Across, Front),
    ex("Audi", "Q3", Across, Front),
    ex("Audi", "TT", Across, Front),
    ex("Audi", "Q5", Long, All),
    ex("Audi", "Q7", Long, All),
    ex("Audi", "Q8", Long, All),
    ex("Audi", "A8", Long, All),
    ex("Audi", "A6 allroad", Long, All),
    ex("Audi", "Quattro", Long, All),
    ex("Audi", "", Long, Front),
    ex_years("BMW", "1er", 2019, 9999, Across, Front),
    ex("BMW", "2er Active", Across, Front),
    ex("BMW", "2er Gran Coupé", Across, Front),
    ex("BMW", "2er Gran Tourer", Across, Front),
    ex("BMW", "X2", Across, Front),
    ex_years("BMW", "X1", 2015, 9999, Across, Front),
    ex("BMW", "X", Long, All),
    ex("BMW", "", Long, Rear),
    ex("Alpina", "", Long, Rear),
    ex("Mercedes-Benz", "A-Klasse", Across, Front),
    ex("Mercedes-Benz", "B-Klasse", Across, Front),
    ex("Mercedes-Benz", "CLA", Across, Front),
    ex("Mercedes-Benz", "GLA", Across, Front),
    ex("Mercedes-Benz", "GLB", Across, Front),
    ex("Mercedes-Benz", "Vaneo", Across, Front),
    ex("Mercedes-Benz", "Citan", Across, Front),
    ex("Mercedes-Benz", "G-Klasse", Long, All),
    ex("Mercedes-Benz", "GL", Long, All),
    ex("Mercedes-Benz", "M-Klasse", Long, All),
    ex("Mercedes-Benz", "X-Klasse", Long, All),
    ex("Mercedes-Benz", "", Long, Rear),
    ex("Jaguar", "", Long, Rear),
    ex("Land Rover", "Discovery Sport", Across, All),
    ex("Land Rover", "Range Rover Evoque", Across, All),
    ex("Land Rover", "Freelander", Across, All),
    ex("Land Rover", "", Long, All),
    ex("Maserati", "", Long, Rear),
    ex("Aston Martin", "", Long, Rear),
    ex("Bentley", "", Long, All),
    ex("Rolls-Royce", "", Long, Rear),
    ex("Subaru", "BRZ", Long, Rear),
    // The small cars from before the boxer, and the vans built on them.
    ex("Subaru", "360", Back, Rear),
    ex("Subaru", "450", Back, Rear),
    ex("Subaru", "R-2", Back, Rear),
    ex_years("Subaru", "Rex", 1972, 1981, Back, Rear),
    ex("Subaru", "Libero", Back, Rear),
    // Subaru's own Sambar; from 2012 it is a Daihatsu Hijet.
    ex_years("Subaru", "Sambar", 1961, 2011, Back, Rear),
    ex("Subaru", "Sambar", Long, Rear),
    // The first boxers drive the front wheels.
    ex("Subaru", "1000", Long, Front),
    ex("Subaru", "FF-1", Long, Front),
    // Kei cars with the engine in front, and cars of other makers.
    ex("Subaru", "Rex", Across, Front),
    ex("Subaru", "Vivio", Across, Front),
    ex("Subaru", "Pleo", Across, Front),
    ex("Subaru", "R1", Across, Front),
    ex("Subaru", "R2", Across, Front),
    ex("Subaru", "Stella", Across, Front),
    ex("Subaru", "Lucra", Across, Front),
    ex("Subaru", "Chiffon", Across, Front),
    ex("Subaru", "Dex", Across, Front),
    ex("Subaru", "Traviq", Across, Front),
    ex("Subaru", "Leone Van", Across, Front),
    ex("Subaru", "Trezia", Across, Front),
    ex("Subaru", "Justy", Across, Front),
    ex("Subaru", "", Long, All),
    ex("Alfa Romeo", "75", Long, Rear),
    ex("Alfa Romeo", "Alfetta", Long, Rear),
    ex_years("Alfa Romeo", "Giulia", 2015, 9999, Long, Rear),
    ex("Alfa Romeo", "Stelvio", Long, All),
    ex("Lexus", "GS", Long, Rear),
    ex("Lexus", "IS", Long, Rear),
    ex("Lexus", "LS", Long, Rear),
    ex("Lexus", "LC", Long, Rear),
    ex("Lexus", "SC", Long, Rear),
    ex("Lexus", "LFA", Long, Rear),
    ex("Lexus", "GX", Long, All),
    ex("Lexus", "LX", Long, All),
    ex("Volvo", "240", Long, Rear),
    ex("Volvo", "740", Long, Rear),
    ex("Volvo", "760", Long, Rear),
    ex("Volvo", "940", Long, Rear),
    ex("Volvo", "960", Long, Rear),
    ex("Toyota", "Supra", Long, Rear),
    ex("Toyota", "GT86", Long, Rear),
    ex("Toyota", "GR86", Long, Rear),
    ex("Toyota", "Land Cruiser", Long, All),
    ex("Toyota", "4Runner", Long, All),
    ex("Toyota", "FJ Cruiser", Long, All),
    ex("Toyota", "Sequoia", Long, All),
    ex("Nissan", "GT-R", Long, All),
    ex("Nissan", "350Z", Long, Rear),
    ex("Nissan", "370Z", Long, Rear),
    ex("Nissan", "Patrol", Long, All),
    // The big van for North America; the others with NV in front are not.
    ex("Nissan", "NV100", Mid, Rear),
    ex("Nissan", "NV2", Across, Front),
    ex("Nissan", "NV300", Across, Front),
    ex("Nissan", "NV400", Across, Front),
    ex("Nissan", "NV", Long, Rear),
    ex("Infiniti", "QX4", Long, All),
    ex("Mitsubishi", "Pajero Sport", Long, All),
    ex("Mitsubishi", "L300", Long, Rear),
    ex("Suzuki", "APV", Long, Rear),
    ex("Great Wall", "Haval H9", Long, All),
    ex("Great Wall", "Tank 500", Long, All),
    ex("Maxus", "D90", Long, All),
    ex("Mazda", "MX-5", Long, Rear),
    ex("Mazda", "RX-", Long, Rear),
    ex("Mazda", "CX-60", Long, Rear),
    ex("Mazda", "CX-80", Long, Rear),
    ex("Mazda", "CX-90", Long, Rear),
    ex("Jeep", "Wrangler", Long, All),
    ex("Jeep", "Grand Cherokee", Long, All),
    ex("Jeep", "Gladiator", Long, All),
    ex("Jeep", "Commander", Long, All),
    ex("Jeep", "Wagoneer", Long, All),
    ex("Dodge", "Challenger", Long, Rear),
    ex("Dodge", "Charger", Long, Rear),
    ex("Dodge", "Viper", Long, Rear),
    ex("Dodge", "Ram Van", Long, Rear),
    ex("Dodge", "Sprinter", Long, Rear),
    ex("Dodge", "Intrepid", Long, Front),
    ex("Chrysler", "LHS", Long, Front),
    ex("Chrysler", "Aspen", Long, Rear),
    // The second Thema is a Chrysler 300.
    ex_years("Lancia", "Thema", 2011, 2014, Long, Rear),
    ex("Chevrolet", "Camaro", Long, Rear),
    ex("Chevrolet", "Corvette", Long, Rear),
    ex("Chevrolet", "Tahoe", Long, Rear),
    ex("Chevrolet", "SS", Long, Rear),
    ex("Chevrolet", "Caprice", Long, Rear),
    ex("GMC", "Suburban", Long, Rear),
    ex("GMC", "Safari", Long, Rear),
    ex("Holden", "Statesman", Long, Rear),
    ex("Ford", "Mustang", Long, Rear),
    ex("Ford", "Sierra", Long, Rear),
    ex("Ford", "Scorpio", Long, Rear),
    ex("Ford", "Granada", Long, Rear),
    ex("Ford", "Capri", Long, Rear),
    ex("Ford", "Everest", Long, All),
    ex("Ford", "Territory (Australia)", Long, Rear),
    ex("Volkswagen", "Touareg", Long, All),
    ex("Volkswagen", "Phaeton", Long, All),
    ex_years("Volkswagen", "Passat", 1996, 2005, Long, Front),
    ex_years("Škoda", "Superb", 2001, 2008, Long, Front),
];

fn exception(brand: &str, model: &str, year: i32) -> Option<&'static Exception> {
    EXCEPTIONS.iter().find(|e| {
        e.brand.eq_ignore_ascii_case(brand)
            && model.starts_with(e.model)
            && (year <= 0 || (e.from..=e.to).contains(&year))
    })
}

/// Electric platforms that drive the rear wheels with a single motor.
fn rear_motor_platform(brand: &str, model: &str) -> bool {
    let rear_brands = ["Tesla", "BMW", "Mercedes-Benz", "Porsche", "Smart"];
    if rear_brands.iter().any(|b| b.eq_ignore_ascii_case(brand)) {
        return !(brand == "Mercedes-Benz" && (model == "EQA" || model == "EQB"));
    }
    match brand {
        "Volkswagen" => model.starts_with("ID."),
        "Škoda" => model.starts_with("Enyaq") || model.starts_with("Elroq"),
        "Cupra" => model.starts_with("Born") || model.starts_with("Tavascan"),
        "Audi" => model.starts_with("Q4"),
        "Renault" => model.starts_with("Twingo"),
        _ => false,
    }
}

/// Electric SUVs with a single motor, unlike most of their kind.
fn one_motor_suv(brand: &str, model: &str, year: i32) -> bool {
    match brand {
        "Volkswagen" | "Škoda" | "Cupra" => true,
        // The first iX3 has its motor at the rear axle only.
        "BMW" => model == "iX3" && year < 2025,
        "GAC" => model == "Aion V",
        "Maxus" => model == "eUniq 6",
        "Dongfeng" => model == "Vigo",
        "JAC" => model == "E-JS4",
        _ => false,
    }
}

/// Drivetrain of a car of this brand, model and body with one engine
/// variant (`PT_*`, one flag; 0 takes petrol).
pub fn drivetrain(brand: &str, model: &str, body: BodyType, year: i32, variant: u32) -> Drivetrain {
    corrected_drivetrain(brand, model, body, year, variant, None, None)
}

/// The rules with the corrections of a generation: engine and driven axles
/// (`drive`), and the driven axles of its electric version (`motor`).
fn corrected_drivetrain(
    brand: &str,
    model: &str,
    body: BodyType,
    year: i32,
    variant: u32,
    drive: Option<(EngineLayout, DrivenAxles)>,
    motor: Option<DrivenAxles>,
) -> Drivetrain {
    let variant = if variant == 0 { PT_PETROL } else { variant };
    // A motorcycle: the engine sits in the frame between the wheels and
    // drives the rear wheel by chain, belt or shaft; an electric one has its
    // battery in the frame and the motor at the swingarm.
    if body == BodyType::Motorcycle {
        let electric = variant & PT_ELECTRIC != 0;
        return Drivetrain {
            engine: if electric {
                EngineLayout::None
            } else {
                EngineLayout::Mid
            },
            driven: Rear,
            front_motor: false,
            rear_motor: electric,
            battery: if electric {
                TractionBattery::Floor
            } else {
                TractionBattery::None
            },
            fuel_tank: !electric,
        };
    }
    if variant & PT_ELECTRIC != 0 {
        let dual = motor.map_or(
            body == BodyType::Suv && !one_motor_suv(brand, model, year)
                || (brand == "Tesla" && (model.contains('S') || model.contains('X')))
                || model.contains("GT"),
            |m| m == All,
        );
        // Electric trucks drive the rear axle like the diesel ones.
        let rear = motor.map_or(
            rear_motor_platform(brand, model) || body == BodyType::Truck,
            |m| m == Rear,
        );
        return Drivetrain {
            engine: EngineLayout::None,
            driven: if dual {
                All
            } else if rear {
                Rear
            } else {
                Front
            },
            front_motor: dual || !rear,
            rear_motor: dual || rear,
            battery: TractionBattery::Floor,
            fuel_tank: false,
        };
    }
    let rule = exception(brand, model, year).map(|e| (e.engine, e.driven));
    let (engine, mut driven) = match drive.or(rule) {
        Some(d) => d,
        None if body == BodyType::Pickup => (Long, Rear),
        // Trucks and buses: engine along the frame, rear axle driven. The
        // X-ray view places a bus engine at the back itself.
        None if body == BodyType::Truck => (Long, Rear),
        None => (Across, Front),
    };
    if body == BodyType::Pickup && engine == Long {
        driven = if driven == Front { All } else { driven };
    }
    let battery = match variant {
        PT_HYBRID => TractionBattery::Hybrid,
        PT_PLUG_IN => TractionBattery::PlugIn,
        _ => TractionBattery::None,
    };
    let hybrid = battery != TractionBattery::None;
    Drivetrain {
        engine,
        driven,
        // The motor of a hybrid sits at the gearbox, on the axle the engine drives.
        front_motor: hybrid && matches!(engine, Across | Long) && driven != Rear,
        rear_motor: hybrid && (driven == Rear || matches!(engine, Mid | Back)),
        battery,
        fuel_tank: variant & (PT_PETROL | PT_DIESEL | PT_GAS | PT_HYBRID | PT_PLUG_IN) != 0,
    }
}

pub fn generation_drivetrain(g: &VehicleGeneration, year: i32, variant: u32) -> Drivetrain {
    let variant = if variant == 0 {
        default_powertrain(g.powertrains)
    } else {
        variant
    };
    // The layout belongs to the generation. In the year of a change the old
    // and the new one are both sold, so its middle decides, not the year.
    let year = if g.year_to > 0 {
        i32::midpoint(g.year_from, g.year_to)
    } else {
        year.max(g.year_from + 1)
    };
    let row = shapes::own_shape(g);
    let drive = row.and_then(shapes::Row::drive);
    let motor = row.and_then(shapes::Row::motor);
    corrected_drivetrain(g.brand, g.model, g.body, year, variant, drive, motor)
}

pub fn engine_layout_name(engine: EngineLayout) -> &'static str {
    match engine {
        EngineLayout::None => l("Kein Verbrennungsmotor", "No combustion engine"),
        EngineLayout::FrontTransverse => l("Motor vorn quer", "Front engine, transverse"),
        EngineLayout::FrontLongitudinal => l("Motor vorn längs", "Front engine, longitudinal"),
        EngineLayout::Mid => l("Mittelmotor", "Mid engine"),
        EngineLayout::Rear => l("Heckmotor", "Rear engine"),
    }
}

pub fn driven_axles_name(driven: DrivenAxles) -> &'static str {
    match driven {
        DrivenAxles::Front => l("Frontantrieb", "Front-wheel drive"),
        DrivenAxles::Rear => l("Hinterradantrieb", "Rear-wheel drive"),
        DrivenAxles::All => l("Allradantrieb", "All-wheel drive"),
    }
}

/// One sentence on why the model is laid out like this; where the usual one
/// names other driven wheels than those of the car, just its layout.
pub fn drivetrain_reason(d: &Drivetrain) -> String {
    let usual = match d.engine {
        EngineLayout::FrontTransverse => d.driven == DrivenAxles::Front,
        EngineLayout::Mid | EngineLayout::Rear => d.driven == DrivenAxles::Rear,
        EngineLayout::None | EngineLayout::FrontLongitudinal => true,
    };
    let hybrid = matches!(d.battery, TractionBattery::Hybrid | TractionBattery::PlugIn);
    if !usual && !hybrid {
        return format!(
            "{}, {}.",
            engine_layout_name(d.engine),
            driven_axles_name(d.driven)
        );
    }
    match (d.engine, d.battery) {
        // One line per text: tools/i18n_rust.py reads the literals as JSON
        // strings, which have no line continuation.
        (EngineLayout::None, _) => l(
            "Elektroauto: der Akku liegt flach im Boden zwischen den Achsen, die Motoren sitzen direkt an den angetriebenen Achsen.",
            "Electric car: the battery lies flat in the floor between the axles, the motors sit right at the driven axles.",
        ),
        (_, TractionBattery::Hybrid | TractionBattery::PlugIn) => l(
            "Hybrid: der Verbrenner bleibt, wo er bei diesem Modell sitzt, dazu ein Elektromotor am Getriebe und ein Akku unter der Rückbank.",
            "Hybrid: the combustion engine stays where it sits in this model, plus an electric motor at the gearbox and a battery under the rear seat.",
        ),
        (EngineLayout::FrontTransverse, _) => l(
            "Motor vorn quer mit Frontantrieb: so sind die meisten Autos seit den 1980ern gebaut.",
            "Front engine across the car with front-wheel drive: the layout of most cars since the 1980s.",
        ),
        (EngineLayout::FrontLongitudinal, _) => l(
            "Motor vorn längs: typisch für diese Marke oder dieses Modell, meist mit Hinterrad- oder Allradantrieb.",
            "Front engine along the car: typical for this brand or model, mostly with rear or all-wheel drive.",
        ),
        (EngineLayout::Mid | EngineLayout::Rear, _) => l(
            "Motor hinten: bei diesem Modell sitzt er hinter dem Fahrer und treibt die Hinterräder an.",
            "Engine at the back: in this model it sits behind the driver and drives the rear wheels.",
        ),
    }
    .to_string()
}

/// The engine layout of a motorcycle, in place of [`engine_layout_name`].
pub fn motorcycle_engine_name() -> &'static str {
    l(
        "Motor im Rahmen zwischen den Rädern",
        "Engine in the frame between the wheels",
    )
}

/// One sentence on how a motorcycle is laid out, in place of
/// [`drivetrain_reason`].
pub fn motorcycle_reason() -> &'static str {
    l(
        "Motorrad: der Motor hängt im Rahmen unter dem Tank, Kette, Riemen oder Kardan treiben das Hinterrad; Batterie, Steuergerät und Diagnosestecker sitzen meist unter der Sitzbank.",
        "Motorcycle: the engine hangs in the frame under the tank, a chain, belt or shaft drives the rear wheel; battery, control unit and diagnostic plug usually sit under the seat.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;

    /// Every engine position noted for a Subaru belongs to one of the catalog.
    #[test]
    fn every_subaru_layout_is_used() {
        for e in EXCEPTIONS.iter().filter(|e| e.brand == "Subaru") {
            let used = catalog::all().iter().any(|g| {
                let year = if g.year_to > 0 {
                    i32::midpoint(g.year_from, g.year_to)
                } else {
                    g.year_from + 1
                };
                g.brand == e.brand
                    && exception(g.brand, g.model, year)
                        .is_some_and(|x| (x.model, x.from, x.to) == (e.model, e.from, e.to))
            });
            assert!(used, "Subaru {} {} to {}", e.model, e.from, e.to);
        }
    }

    #[test]
    fn every_generation_has_a_sensible_shape() {
        for g in catalog::all() {
            for year in [g.year_from, if g.year_to > 0 { g.year_to } else { 2026 }] {
                let (d, _) = dimensions_for(g, year);
                assert!(d.wheelbase < d.length, "{} {}", g.brand, g.model);
                assert!(d.track < d.width);
                assert!(
                    d.wheel * 2 < d.height + d.wheel,
                    "wheels fit under the roof"
                );
                // Motorcycles are narrower than a metre, so are the tilting
                // Carver and the smallest electric carriers; a few racing cars
                // are lower than one.
                let min_width = match g.body {
                    catalog::BodyType::Motorcycle => 500,
                    catalog::BodyType::Microcar => 750,
                    _ => 1000,
                };
                assert!(
                    d.length > d.width && d.width > min_width && d.height > 900,
                    "{} {} {}: {} x {} x {} mm",
                    g.brand,
                    g.model,
                    g.generation,
                    d.length,
                    d.width,
                    d.height
                );
                for variant in powertrain_variants(g.powertrains) {
                    let t = generation_drivetrain(g, year, variant);
                    // Something has to drive the car.
                    assert!(
                        t.engine != EngineLayout::None || t.front_motor || t.rear_motor,
                        "{} {}",
                        g.brand,
                        g.model
                    );
                    assert_eq!(t.engine == EngineLayout::None, !t.fuel_tank);
                }
            }
        }
    }

    fn generation(brand: &str, model: &str, code: &str) -> &'static VehicleGeneration {
        catalog::all()
            .iter()
            .find(|g| g.brand == brand && g.model == model && g.generation == code)
            .unwrap_or_else(|| panic!("{brand} {model} {code} is in the catalog"))
    }

    #[test]
    fn wikidata_dimensions_come_through() {
        // The table is sorted for the binary search, and every row is a
        // generation of the catalog.
        assert!(MEASURED.windows(2).all(|w| {
            (
                w[0].brand.as_bytes(),
                w[0].model.as_bytes(),
                w[0].generation.as_bytes(),
            ) < (
                w[1].brand.as_bytes(),
                w[1].model.as_bytes(),
                w[1].generation.as_bytes(),
            )
        }));
        for m in MEASURED {
            let g = generation(m.brand, m.model, m.generation);
            assert_eq!(measured_for(g), Some(m));
        }
        // Golf VII: everything from Wikidata (Q62362).
        let golf = generation("Volkswagen", "Golf", "VII");
        let (d, source) = dimensions_for(golf, 2015);
        assert_eq!(source, DimensionSource::Wikidata);
        assert_eq!(
            (d.length, d.width, d.height, d.wheelbase),
            (4255, 1799, 1452, 2637)
        );
        assert_eq!(
            d.measured,
            MEASURED_LENGTH | MEASURED_WIDTH | MEASURED_HEIGHT | MEASURED_WHEELBASE
        );
        assert_eq!(wikidata_item(golf), "Q62362");
        // The makers' data come first: Wikidata has only the series values
        // for the F36, the press kit all four (1.39 m high).
        let f36 = generation("BMW", "4er Gran Coupé", "F36");
        let (d, source) = dimensions_for(f36, 2016);
        assert_eq!(source, DimensionSource::Manufacturer);
        assert_eq!(
            (d.length, d.width, d.height, d.wheelbase),
            (4638, 1825, 1389, 2810)
        );
        assert_eq!(
            d.measured,
            MEASURED_LENGTH | MEASURED_WIDTH | MEASURED_HEIGHT | MEASURED_WHEELBASE
        );
        assert!(dimension_document(f36).contains("2014"));
        assert_eq!(dimension_document(golf), "");
        // The Dutch vehicle register, where neither has anything.
        let id_cross = generation("Volkswagen", "ID. Cross", "I");
        let (d, source) = dimensions_for(id_cross, 2026);
        assert_eq!(source, DimensionSource::Register);
        assert_eq!(
            (d.length, d.width, d.height, d.wheelbase),
            (4150, 1790, 1580, 2600)
        );
        assert_eq!(dimension_document(id_cross), REGISTER);
        assert_eq!(wikidata_item(id_cross), "");
        // Generations Wikidata lacks entirely come from the makers' data.
        for (brand, model, code) in [
            ("BMW", "3er", "F30"),
            ("Ford", "Focus", "Mk2"),
            ("Ford", "Focus", "Mk3"),
            ("Ford", "Focus", "Mk4"),
            ("Škoda", "Octavia", "II"),
            ("Škoda", "Octavia", "III"),
            ("Škoda", "Octavia", "IV"),
        ] {
            let g = generation(brand, model, code);
            let (d, source) = dimensions_for(g, 0);
            assert_eq!(
                source,
                DimensionSource::Manufacturer,
                "{brand} {model} {code}"
            );
            assert_eq!(d.measured & 15, 15, "{brand} {model} {code}");
        }
        // Only a wheelbase: the length is derived in proportion, not invented.
        let m = Measured {
            brand: "",
            model: "",
            generation: "",
            length: 0,
            width: 0,
            height: 0,
            wheelbase: 2400,
            track: 0,
            mass: 0,
            item: "Q1",
            doc: "",
        };
        let typical = typical_dimensions(BodyType::Hatchback, 2005);
        let d = merge_measured(typical, &m);
        assert_eq!(d.wheelbase, 2400);
        assert_eq!(
            d.length,
            (typical.length * 2400 + typical.wheelbase / 2) / typical.wheelbase
        );
        assert_eq!(d.measured, MEASURED_WHEELBASE);
    }

    #[test]
    fn dimensions_belong_to_the_generation() {
        // Wikidata often has one item for a name several cars share. These
        // rows once had the values of another car: the first generation, the
        // show car, the saloon for India, the car of the sixties.
        for (brand, model, code, length, wheelbase) in [
            ("Aston Martin", "Vantage", "II", 4465, 2704),
            ("Bentley", "Flying Spur", "III", 5320, 3190),
            ("Rolls-Royce", "Cullinan", "I", 5340, 3295),
            ("Kia", "EV9", "MV", 5020, 3100),
            ("Subaru", "Crosstrek", "GU", 4500, 2670),
            ("Škoda", "Rapid", "NH", 4304, 2590),
            ("Volvo", "C70", "II", 4580, 2640),
            ("SsangYong", "Musso EV", "I", 5160, 3150),
            ("Suzuki", "Wagon R+", "MM", 3540, 2360),
        ] {
            let (d, _) = dimensions_for(generation(brand, model, code), 0);
            assert_eq!(
                (d.length, d.wheelbase),
                (length, wheelbase),
                "{brand} {model} {code}"
            );
        }
        // No value rather than that of the older car of the same name.
        for (brand, model, code) in [
            ("Lincoln", "Aviator", "II"),
            ("Tata", "Safari", "II"),
            ("Mahindra", "Thar", "II"),
            ("Fiat", "Topolino", "I"),
            ("Volkswagen", "1500", "I"),
        ] {
            assert_eq!(
                measured_for(generation(brand, model, code)),
                None,
                "{brand} {model} {code}"
            );
        }
    }

    #[test]
    fn layouts_follow_the_rule() {
        let truck = drivetrain("MAN", "TGX", BodyType::Truck, 2020, PT_DIESEL);
        assert_eq!(
            (truck.engine, truck.driven),
            (EngineLayout::FrontLongitudinal, DrivenAxles::Rear)
        );
        let etruck = drivetrain("Volvo", "FH Electric", BodyType::Truck, 2023, PT_ELECTRIC);
        assert_eq!(
            (etruck.driven, etruck.rear_motor),
            (DrivenAxles::Rear, true)
        );
        let golf = drivetrain("Volkswagen", "Golf", BodyType::Hatchback, 2005, PT_PETROL);
        assert_eq!(golf.engine, EngineLayout::FrontTransverse);
        assert_eq!(golf.driven, DrivenAxles::Front);
        let e46 = drivetrain("BMW", "3er", BodyType::Sedan, 2002, PT_DIESEL);
        assert_eq!((e46.engine, e46.driven), (Long, Rear));
        let f40 = drivetrain("BMW", "1er", BodyType::Hatchback, 2020, PT_PETROL);
        assert_eq!((f40.engine, f40.driven), (Across, Front));
        let e87 = drivetrain("BMW", "1er", BodyType::Hatchback, 2008, PT_PETROL);
        assert_eq!((e87.engine, e87.driven), (Long, Rear));
        let a4 = drivetrain("Audi", "A4", BodyType::Estate, 2010, PT_DIESEL);
        assert_eq!((a4.engine, a4.driven), (Long, Front));
        let small = |model, year| {
            let d = drivetrain("Subaru", model, BodyType::Hatchback, year, PT_PETROL);
            (d.engine, d.driven)
        };
        assert_eq!(small("360", 1965), (Back, Rear));
        assert_eq!(small("Rex", 1976), (Back, Rear));
        assert_eq!(small("Rex", 1984), (Across, Front));
        assert_eq!(small("Sambar", 2005), (Back, Rear));
        assert_eq!(small("Sambar", 2016), (Long, Rear));
        assert_eq!(small("Leone Van", 1996), (Across, Front));
        assert_eq!(small("Leone", 1986), (Long, All));
        let suv = |brand, model, year| {
            let d = drivetrain(brand, model, BodyType::Suv, year, PT_PETROL);
            (d.engine, d.driven)
        };
        assert_eq!(suv("Mitsubishi", "Pajero Sport", 2012), (Long, All));
        assert_eq!(suv("Ford", "Territory (Australia)", 2008), (Long, Rear));
        assert_eq!(suv("Ford", "Territory", 2020), (Across, Front));
        let van = |model| drivetrain("Nissan", model, BodyType::Van, 2016, PT_PETROL).engine;
        assert_eq!((van("NV"), van("NV200")), (Long, Across));
        let thema = |year| drivetrain("Lancia", "Thema", BodyType::Sedan, year, PT_DIESEL).engine;
        assert_eq!((thema(1989), thema(2012)), (Across, Long));
        let f74 = drivetrain("BMW", "2er Gran Coupé", BodyType::Sedan, 2025, PT_PETROL);
        assert_eq!((f74.engine, f74.driven), (Across, Front));
        let ix3 = |year| drivetrain("BMW", "iX3", BodyType::Suv, year, PT_ELECTRIC).driven;
        assert_eq!((ix3(2022), ix3(2026)), (Rear, All));
        let p911 = drivetrain("Porsche", "911", BodyType::Coupe, 2015, PT_PETROL);
        assert_eq!(p911.engine, EngineLayout::Rear);
        let id3 = drivetrain("Volkswagen", "ID.3", BodyType::Hatchback, 2021, PT_ELECTRIC);
        assert_eq!(id3.battery, TractionBattery::Floor);
        assert!(id3.rear_motor && !id3.front_motor);
        let zoe = drivetrain("Renault", "Zoe", BodyType::Hatchback, 2019, PT_ELECTRIC);
        assert!(zoe.front_motor && !zoe.rear_motor);
        let prius = drivetrain("Toyota", "Prius", BodyType::Hatchback, 2018, PT_HYBRID);
        assert_eq!(prius.battery, TractionBattery::Hybrid);
        assert!(prius.front_motor && prius.fuel_tank);
        let hilux = drivetrain("Toyota", "Hilux", BodyType::Pickup, 2018, PT_DIESEL);
        assert_eq!(hilux.engine, Long);
        // A motorcycle drives its rear wheel from the engine in the frame.
        let mt07 = drivetrain("Yamaha", "MT-07", BodyType::Motorcycle, 2020, PT_PETROL);
        assert_eq!((mt07.engine, mt07.driven), (Mid, Rear));
        assert!(mt07.fuel_tank && !mt07.front_motor && !mt07.rear_motor);
        let electric = drivetrain("Zero", "SR", BodyType::Motorcycle, 2022, PT_ELECTRIC);
        assert!(electric.rear_motor && !electric.fuel_tank);
    }

    #[test]
    fn the_reason_names_no_other_driven_wheels_than_the_car() {
        let car = |engine, driven| Drivetrain {
            engine,
            driven,
            front_motor: false,
            rear_motor: false,
            battery: TractionBattery::None,
            fuel_tank: true,
        };
        for engine in [Across, Mid, Back] {
            let reason = drivetrain_reason(&car(engine, All));
            assert_eq!(
                reason,
                format!(
                    "{}, {}.",
                    engine_layout_name(engine),
                    driven_axles_name(All)
                )
            );
        }
        let golf = drivetrain_reason(&car(Across, Front));
        assert!(golf.len() > 40, "{golf}");
    }

    #[test]
    fn newer_cars_are_larger() {
        let old = typical_dimensions(BodyType::Hatchback, 1988);
        let new = typical_dimensions(BodyType::Hatchback, 2020);
        assert!(new.length > old.length && new.width > old.width && new.wheel > old.wheel);
        assert_eq!(default_powertrain(PT_HYBRID | PT_PETROL), PT_PETROL);
        assert_eq!(default_powertrain(PT_ELECTRIC), PT_ELECTRIC);
        assert_eq!(
            powertrain_variants(PT_PETROL | PT_ELECTRIC),
            vec![PT_PETROL, PT_ELECTRIC]
        );
    }
}

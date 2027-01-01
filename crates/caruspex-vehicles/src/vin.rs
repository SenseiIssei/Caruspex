//! Vehicle identification number (VIN) decoder.
//!
//! A 17 character VIN after ISO 3779 consists of three parts:
//!   positions 1-3   WMI, world manufacturer identifier
//!   positions 4-9   VDS, vehicle descriptor section (maker specific,
//!                   position 9 is the check digit in North America and China)
//!   positions 10-17 VIS, vehicle identifier section (10 model year,
//!                   11 plant, 12-17 serial number)
//!
//! Only the WMI and the overall layout are standardised worldwide. The model
//! year at position 10 is mandatory in North America and China, but optional
//! in Europe, and several European makers put something else there. The
//! decoder therefore says how sure it is instead of pretending.
//!
//! Texts in `VinInfo` (country, region, problems, notes) come out in the
//! language that is active at decode time (see `caruspex_i18n`).

use crate::frames;
use caruspex_i18n::{Text, l};

/// How a maker uses position 10.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VinYearRule {
    /// Model year after the norm.
    Standard,
    /// Not known for this maker, the value is only a guess.
    Unknown,
    /// The maker does not put the model year there.
    None,
}

/// Where the maker writes its own model code into the VIN, if we know it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VinModelCodeRule {
    #[default]
    None,
    /// Volkswagen group: positions 7 and 8 (8Z = Audi A2, 1J = Golf IV).
    Vag78,
    /// Mercedes-Benz and smart, European layout: positions 4 to 6 (203 = W203).
    Mercedes456,
    /// Porsche: positions 7 and 8 (99 = 911, Y1 = Taycan).
    Porsche78,
    /// Tesla: position 4 is the model (S, X, 3, Y, C = Cybertruck, R = Roadster).
    Tesla4,
    /// Land Rover and the SUVs of Jaguar: position 4 is the model (E =
    /// Defender, H = I-Pace). Older Land Rovers for Europe have L there and
    /// the model one place later, for which no free source was found.
    LandRover4,
}

#[derive(Clone, Copy, Debug)]
pub struct WmiEntry {
    /// Two or three characters; two means "any third character".
    pub wmi: &'static str,
    /// Company behind the code.
    pub manufacturer: &'static str,
    /// Catalog brand names, several separated by '|'.
    pub brands: &'static str,
    pub year_rule: VinYearRule,
    pub code_rule: VinModelCodeRule,
    /// Only set where the plant country differs from the code range.
    pub country: Text,
}

#[derive(Clone, Debug, Default)]
pub struct VinInfo {
    /// 17 characters, none of them forbidden; or a known frame number.
    pub valid: bool,
    /// The frame number of a car built for Japan (NHP10-1234567), no VIN.
    /// `model_code` is the part before the dash.
    pub frame: bool,
    /// Normalised: upper case, no spaces or dashes.
    pub vin: String,
    /// Positions 1-3.
    pub wmi: String,
    /// Empty if the WMI is unknown.
    pub manufacturer: String,
    /// Catalog brand, empty if unknown or ambiguous.
    pub brand: String,
    /// All brands the WMI stands for.
    pub brand_candidates: Vec<String>,
    /// From the first two characters.
    pub country: String,
    /// Continent.
    pub region: String,
    /// Built for or in North America (position 1 = 1..5, 7).
    pub north_america: bool,

    /// Candidates, most likely first; empty if not encoded.
    pub model_years: Vec<i32>,
    /// `model_years.first()`, or 0.
    pub model_year: i32,
    /// False: several candidates or the maker is unknown.
    pub model_year_certain: bool,
    /// Position 10 as written, '\0' if absent.
    pub year_code: char,

    /// The check digit is mandatory for this VIN.
    pub check_digit_applies: bool,
    /// Position 9 matches the calculated digit.
    pub check_digit_ok: bool,
    /// Position 9 as written.
    pub check_digit: char,
    /// Calculated, '\0' if the VIN is not complete.
    pub expected_check_digit: char,

    /// Position 11.
    pub plant: char,
    /// Positions 12-17.
    pub serial: String,
    /// Maker specific model code, see `VinModelCodeRule`.
    pub model_code: String,
    pub model_code_rule: VinModelCodeRule,

    /// Things that are wrong with the number.
    pub problems: Vec<String>,
    /// Things worth knowing, not errors.
    pub notes: Vec<String>,
}

// Short names keep the table below readable.
const STD: VinYearRule = VinYearRule::Standard;
const UNK: VinYearRule = VinYearRule::Unknown;
const NO_YEAR: VinYearRule = VinYearRule::None;
const NO_CODE: VinModelCodeRule = VinModelCodeRule::None;
const VAG: VinModelCodeRule = VinModelCodeRule::Vag78;
const MB: VinModelCodeRule = VinModelCodeRule::Mercedes456;
const POR: VinModelCodeRule = VinModelCodeRule::Porsche78;
const TESLA: VinModelCodeRule = VinModelCodeRule::Tesla4;
const JLR: VinModelCodeRule = VinModelCodeRule::LandRover4;

// Plant countries that differ from the ISO range of the code.
const IN_AUSTRIA: Text = Text::new("Österreich", "Austria");
const IN_GERMANY: Text = Text::new("Deutschland", "Germany");
const IN_FRANCE: Text = Text::new("Frankreich", "France");
const NO_COUNTRY: Text = Text::new("", "");

const fn w(
    wmi: &'static str,
    manufacturer: &'static str,
    brands: &'static str,
    year_rule: VinYearRule,
    code_rule: VinModelCodeRule,
    country: Text,
) -> WmiEntry {
    WmiEntry {
        wmi,
        manufacturer,
        brands,
        year_rule,
        code_rule,
        country,
    }
}

// World manufacturer identifiers. Three character entries are exact, the
// two character entry JT catches the rest of a range that belongs to one
// maker (JT is Toyota unless a more specific entry says otherwise).
//
// Every code here is in a public domain or CC0 source, checked on
// 2026-11-20: NHTSA vPIC (vpic.nhtsa.dot.gov, US government work, public
// domain), DecodeWMI for the code, or GetWMIsForManufacturer for the six
// character codes of small makers (VF9 Bugatti as VF9795, LA9 BYD as
// LA9LC0); or Wikidata, property P6793 "WMI code" (CC0: ZLA, WMA, YS2, TMT,
// LE4, 8A1). For JT every code vPIC lists is Toyota. The maker names, brand
// lists and the year and model code rules are Caruspex's own. Where a code is
// shared by several brands of one group, all of them are listed and the
// catalog decides by the model code or leaves it open.
// Second round on 2026-12-22: vPIC DecodeWMI again for the codes owners name
// in the NHTSA complaints (public domain) and for the GM codes, which vPIC
// gives one brand each. Where vPIC lists a whole group, only the brands the
// complaints show are taken. vPIC has Lexus under JT6 and JT8.
//
// Codes these sources do not have (mostly makers that do not sell in the
// USA) follow the WMI list on Wikibooks, which is under CC BY-SA 4.0; they
// are kept apart in data/wmi/ under that licence and come in as WMI_CC_BY_SA.
#[rustfmt::skip]
static WMI: &[WmiEntry] = &[
    // --- Germany ---------------------------------------------------------
    w("WAU", "Audi AG", "Audi", STD, VAG, NO_COUNTRY),
    w("WA1", "Audi AG (SUV)", "Audi", STD, VAG, NO_COUNTRY),
    w("WUA", "Audi Sport GmbH", "Audi", STD, VAG, NO_COUNTRY),
    w("WU1", "Audi Sport GmbH (SUV)", "Audi", STD, VAG, NO_COUNTRY),
    w("TRU", "Audi Hungaria", "Audi", STD, VAG, NO_COUNTRY),
    w("WVW", "Volkswagen AG", "Volkswagen", STD, VAG, NO_COUNTRY),
    w("WVG", "Volkswagen AG (SUV)", "Volkswagen", STD, VAG, NO_COUNTRY),
    w("WV1", "Volkswagen Nutzfahrzeuge", "Volkswagen", STD, VAG, NO_COUNTRY),
    w("WV2", "Volkswagen Nutzfahrzeuge", "Volkswagen", STD, VAG, NO_COUNTRY),
    w("WV3", "Volkswagen Nutzfahrzeuge (Fahrgestell)", "Volkswagen", STD, VAG, NO_COUNTRY),
    w("1VW", "Volkswagen of America", "Volkswagen", STD, VAG, NO_COUNTRY),
    w("1V1", "Volkswagen of America", "Volkswagen", STD, VAG, NO_COUNTRY),
    w("1V2", "Volkswagen of America (SUV)", "Volkswagen", STD, VAG, NO_COUNTRY),
    w("3VW", "Volkswagen de México", "Volkswagen", STD, VAG, NO_COUNTRY),
    w("3VV", "Volkswagen de México (SUV)", "Volkswagen", STD, VAG, NO_COUNTRY),
    w("9BW", "Volkswagen do Brasil", "Volkswagen", STD, VAG, NO_COUNTRY),
    w("WP0", "Porsche AG", "Porsche", STD, POR, NO_COUNTRY),
    w("WP1", "Porsche AG (SUV)", "Porsche", STD, POR, NO_COUNTRY),
    w("WBA", "BMW AG", "BMW", STD, NO_CODE, NO_COUNTRY),
    w("WBS", "BMW M GmbH", "BMW", STD, NO_CODE, NO_COUNTRY),
    w("WBX", "BMW AG (SUV)", "BMW", UNK, NO_CODE, NO_COUNTRY),
    w("WBY", "BMW AG (BMW i)", "BMW", STD, NO_CODE, NO_COUNTRY),
    w("WB5", "BMW AG (BMW i, SUV)", "BMW", UNK, NO_CODE, NO_COUNTRY),
    w("4US", "BMW Manufacturing USA", "BMW", STD, NO_CODE, NO_COUNTRY),
    w("5UX", "BMW Manufacturing USA (SUV)", "BMW", STD, NO_CODE, NO_COUNTRY),
    w("5YM", "BMW Manufacturing USA (M SUV)", "BMW", STD, NO_CODE, NO_COUNTRY),
    w("3MW", "BMW de México", "BMW", STD, NO_CODE, NO_COUNTRY),
    w("5UM", "BMW Manufacturing USA (M)", "BMW", STD, NO_CODE, NO_COUNTRY),
    w("WMW", "BMW AG (MINI)", "Mini", STD, NO_CODE, NO_COUNTRY),
    w("WMZ", "BMW AG (MINI, SUV)", "Mini", UNK, NO_CODE, NO_COUNTRY),
    w("WAP", "Alpina", "Alpina", UNK, NO_CODE, NO_COUNTRY),
    w("WDB", "Mercedes-Benz", "Mercedes-Benz|Maybach", UNK, MB, NO_COUNTRY),
    w("WDD", "Mercedes-Benz (Pkw)", "Mercedes-Benz", UNK, MB, NO_COUNTRY),
    w("WDC", "Mercedes-Benz (SUV)", "Mercedes-Benz", UNK, MB, NO_COUNTRY),
    w("W1K", "Mercedes-Benz (Pkw)", "Mercedes-Benz", STD, MB, NO_COUNTRY),
    w("W1L", "Mercedes-Benz (Pkw)", "Mercedes-Benz", STD, MB, NO_COUNTRY),
    w("W1N", "Mercedes-Benz (SUV)", "Mercedes-Benz", STD, MB, NO_COUNTRY),
    w("W1W", "Mercedes-Benz (Transporter, Nordamerika)", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("W1X", "Mercedes-Benz (Transporter, Nordamerika)", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("W1Y", "Mercedes-Benz (Transporter, Nordamerika)", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("W1Z", "Mercedes-Benz (Transporter, Nordamerika)", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("WD3", "Mercedes-Benz (Transporter, Nordamerika)", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("WDA", "Mercedes-Benz (Transporter, Nordamerika)", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("WDZ", "Mercedes-Benz (Transporter, Nordamerika)", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("8BN", "Mercedes-Benz (Sprinter, Argentinien)", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("WD4", "Mercedes-Benz (Sprinter, Nordamerika)", "Mercedes-Benz|Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("WDP", "Sprinter (Freightliner)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("WDR", "Sprinter (Freightliner)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("WDY", "Sprinter (Freightliner)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("WD0", "Sprinter (Dodge)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("WD8", "Sprinter (Dodge)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("WDX", "Sprinter (Dodge)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("WD2", "Sprinter (Dodge, Freightliner)", "Dodge|Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("WD5", "Sprinter (Dodge, Freightliner)", "Dodge|Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("W1H", "Freightliner Econic", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("W2W", "Sprinter (Freightliner)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("W2X", "Sprinter (Freightliner)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("W2Y", "Sprinter (Freightliner)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("W2Z", "Sprinter (Freightliner)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("WCD", "Sprinter (Freightliner)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("WD1", "Sprinter (Dodge, Freightliner)", "Dodge|Freightliner|Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("WD6", "Unimog (Freightliner)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("WDW", "Sprinter (Dodge)", "Dodge|Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("1MB", "Mercedes-Benz Truck Company (USA)", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("2FU", "Freightliner (Kanada)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("2FV", "Freightliner (Kanada)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("2FW", "Sterling Trucks", "Sterling", STD, NO_CODE, NO_COUNTRY),
    w("2FZ", "Sterling Trucks", "Sterling", STD, NO_CODE, NO_COUNTRY),
    w("480", "Sterling Trucks", "Sterling", STD, NO_CODE, NO_COUNTRY),
    w("49H", "Sterling Trucks", "Sterling", STD, NO_CODE, NO_COUNTRY),
    w("3F6", "Sterling Trucks (Mexiko)", "Sterling", STD, NO_CODE, NO_COUNTRY),
    w("2WK", "Western Star", "Western Star", STD, NO_CODE, NO_COUNTRY),
    w("2WL", "Western Star", "Western Star", STD, NO_CODE, NO_COUNTRY),
    w("2WM", "Western Star", "Western Star", STD, NO_CODE, NO_COUNTRY),
    w("5CJ", "Western Star", "Western Star", STD, NO_CODE, NO_COUNTRY),
    w("5CK", "Western Star", "Western Star", STD, NO_CODE, NO_COUNTRY),
    w("5KJ", "Western Star", "Western Star", STD, NO_CODE, NO_COUNTRY),
    w("5KK", "Western Star", "Western Star", STD, NO_CODE, NO_COUNTRY),
    w("3BH", "Daimler Vehículos Comerciales México", "Freightliner|Western Star", STD, NO_CODE, NO_COUNTRY),
    w("3BJ", "Daimler Vehículos Comerciales México", "Freightliner|Western Star", STD, NO_CODE, NO_COUNTRY),
    w("WEB", "EvoBus (Mercedes-Benz, Omnibusse)", "Mercedes-Benz", UNK, MB, NO_COUNTRY),
    w("4JG", "Mercedes-Benz U.S. International (SUV)", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("55S", "Mercedes-Benz U.S. International", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("LE4", "Beijing Benz", "Mercedes-Benz", STD, NO_CODE, NO_COUNTRY),
    w("WME", "smart", "Smart", UNK, MB, NO_COUNTRY),
    w("W1A", "smart", "Smart", UNK, NO_CODE, NO_COUNTRY),
    w("W0L", "Adam Opel AG", "Opel", STD, NO_CODE, NO_COUNTRY),
    w("W0V", "Opel Automobile GmbH", "Opel", STD, NO_CODE, NO_COUNTRY),
    w("W04", "Adam Opel AG (Buick)", "Buick", STD, NO_CODE, NO_COUNTRY),
    w("W06", "Adam Opel AG (Cadillac Catera)", "Cadillac|Opel", STD, NO_CODE, NO_COUNTRY),
    w("W08", "Adam Opel AG (Saturn Astra)", "Saturn|Opel", STD, NO_CODE, NO_COUNTRY),
    w("WF0", "Ford-Werke (Ford of Europe)", "Ford", UNK, NO_CODE, NO_COUNTRY),
    w("WF1", "Ford-Werke (Merkur)", "Merkur", STD, NO_CODE, NO_COUNTRY),
    w("WMA", "MAN Truck & Bus", "MAN", UNK, NO_CODE, NO_COUNTRY),
    w("WZ1", "Toyota Supra, gebaut von Magna Steyr", "Toyota", STD, NO_CODE, IN_AUSTRIA),

    // --- France ----------------------------------------------------------
    w("VF1", "Renault", "Renault|Dacia|Alpine", NO_YEAR, NO_CODE, NO_COUNTRY),
    w("VF3", "Peugeot", "Peugeot", UNK, NO_CODE, NO_COUNTRY),
    w("VF9", "Bugatti Automobiles", "Bugatti", UNK, NO_CODE, NO_COUNTRY),
    w("VNK", "Toyota Motor Manufacturing France", "Toyota", UNK, NO_CODE, NO_COUNTRY),

    // --- Italy -----------------------------------------------------------
    w("ZFA", "Fiat", "Fiat|Abarth", UNK, NO_CODE, NO_COUNTRY),
    w("ZAR", "Alfa Romeo", "Alfa Romeo", UNK, NO_CODE, NO_COUNTRY),
    w("ZAS", "Alfa Romeo", "Alfa Romeo", UNK, NO_CODE, NO_COUNTRY),
    w("ZLA", "Lancia", "Lancia", UNK, NO_CODE, NO_COUNTRY),
    w("ZAA", "Alfa Romeo (Junior)", "Alfa Romeo", STD, NO_CODE, NO_COUNTRY),
    w("VXF", "Fiat, gebaut von Stellantis", "Fiat", STD, NO_CODE, NO_COUNTRY),
    w("ZFF", "Ferrari", "Ferrari", UNK, NO_CODE, NO_COUNTRY),
    w("ZHW", "Lamborghini", "Lamborghini", STD, NO_CODE, NO_COUNTRY),
    w("ZPB", "Lamborghini (SUV)", "Lamborghini", STD, NO_CODE, NO_COUNTRY),
    w("ZAM", "Maserati", "Maserati", UNK, NO_CODE, NO_COUNTRY),
    w("ZN6", "Maserati (SUV)", "Maserati", UNK, NO_CODE, NO_COUNTRY),
    w("ZAC", "FCA Italy (Jeep, Dodge)", "Jeep|Dodge", UNK, NO_CODE, NO_COUNTRY),
    w("ZFB", "Fiat (Van, SUV)", "Fiat|Ram", UNK, NO_CODE, NO_COUNTRY),
    w("ZCF", "Iveco", "Iveco", UNK, NO_CODE, NO_COUNTRY),
    w("3C3", "FCA México", "Fiat|Chrysler", STD, NO_CODE, NO_COUNTRY),

    // --- United Kingdom --------------------------------------------------
    w("SAJ", "Jaguar Cars", "Jaguar", STD, NO_CODE, NO_COUNTRY),
    w("SAD", "Jaguar Land Rover (Jaguar SUV)", "Jaguar", STD, JLR, NO_COUNTRY),
    w("SAL", "Land Rover", "Land Rover", STD, JLR, NO_COUNTRY),
    w("SC6", "INEOS Automotive (SUV)", "INEOS", STD, NO_CODE, NO_COUNTRY),
    w("SH7", "INEOS Automotive (pick-up)", "INEOS", STD, NO_CODE, NO_COUNTRY),
    w("SAX", "Austin Rover Group", "Austin|Rover|MG|Mini|Triumph", UNK, NO_CODE, NO_COUNTRY),
    w("SCA", "Rolls-Royce", "Rolls-Royce", STD, NO_CODE, NO_COUNTRY),
    w("SLA", "Rolls-Royce (SUV)", "Rolls-Royce", STD, NO_CODE, NO_COUNTRY),
    w("SCB", "Bentley", "Bentley", STD, NO_CODE, NO_COUNTRY),
    w("SJA", "Bentley (SUV)", "Bentley", STD, NO_CODE, NO_COUNTRY),
    w("SCC", "Lotus Cars", "Lotus", STD, NO_CODE, NO_COUNTRY),
    w("SCE", "DeLorean Motor Company", "DeLorean", STD, NO_CODE, NO_COUNTRY),
    w("SCF", "Aston Martin", "Aston Martin", STD, NO_CODE, NO_COUNTRY),
    w("SBM", "McLaren Automotive", "McLaren", STD, NO_CODE, NO_COUNTRY),
    w("SFZ", "Tesla Roadster, gebaut von Lotus", "Tesla", STD, NO_CODE, NO_COUNTRY),
    w("SHH", "Honda of the UK Manufacturing", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("SHS", "Honda of the UK Manufacturing (SUV)", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("SJK", "Nissan Motor Manufacturing UK (Infiniti)", "Infiniti", UNK, NO_CODE, NO_COUNTRY),
    w("SB1", "Toyota Motor Manufacturing UK", "Toyota", UNK, NO_CODE, NO_COUNTRY),

    // --- Sweden, Finland, Netherlands -----------------------------------
    w("YV1", "Volvo Cars", "Volvo", STD, NO_CODE, NO_COUNTRY),
    w("XLB", "Volvo Car (NedCar)", "Volvo", STD, NO_CODE, NO_COUNTRY),
    w("YV4", "Volvo Cars (SUV)", "Volvo", STD, NO_CODE, NO_COUNTRY),
    w("7JR", "Volvo Car USA", "Volvo", STD, NO_CODE, NO_COUNTRY),
    w("7JD", "Volvo Car USA (SUV)", "Volvo", STD, NO_CODE, NO_COUNTRY),
    w("LVY", "Volvo Cars Daqing", "Volvo", STD, NO_CODE, NO_COUNTRY),
    w("LYV", "Volvo Cars Chengdu / Luqiao", "Volvo|Polestar", STD, NO_CODE, NO_COUNTRY),
    w("LPS", "Polestar", "Polestar", STD, NO_CODE, NO_COUNTRY),
    w("YSM", "Polestar", "Polestar", STD, NO_CODE, NO_COUNTRY),
    w("YSR", "Polestar (SUV)", "Polestar", STD, NO_CODE, NO_COUNTRY),
    w("7SY", "Polestar (USA)", "Polestar", STD, NO_CODE, NO_COUNTRY),
    w("YS3", "Saab Automobile", "Saab", STD, NO_CODE, NO_COUNTRY),
    w("YSC", "Cadillac BLS, gebaut von Saab", "Cadillac", STD, NO_CODE, NO_COUNTRY),
    w("YK1", "Saab, gebaut von Valmet Automotive", "Saab", STD, NO_CODE, NO_COUNTRY),
    w("3G0", "Saab 9-4X (GM México)", "Saab", STD, NO_CODE, NO_COUNTRY),
    w("5S3", "Saab 9-7X (General Motors)", "Saab", STD, NO_CODE, NO_COUNTRY),
    w("YH4", "Fisker Automotive (Karma), gebaut von Valmet", "Fisker|Karma", STD, NO_CODE, NO_COUNTRY),
    w("YV2", "Volvo Trucks", "Volvo Trucks", STD, NO_CODE, NO_COUNTRY),
    w("YS2", "Scania (Lkw)", "Scania", UNK, NO_CODE, NO_COUNTRY),

    // --- Central and Eastern Europe, Russia, Turkey ---------------------
    w("TMT", "Tatra", "Tatra", UNK, NO_CODE, NO_COUNTRY),
    w("U5Y", "Kia Slovakia", "Kia|Hyundai", STD, NO_CODE, NO_COUNTRY),
    w("VCF", "Fisker Ocean, gebaut von Magna Steyr", "Fisker", STD, NO_CODE, NO_COUNTRY),
    // Econovan, Trader and Courier from Mazda, only in the register of New Zealand.
    w("JC6", "Mazda (for Ford)", "Ford", UNK, NO_CODE, NO_COUNTRY),
    w("NM0", "Ford Otosan", "Ford", UNK, NO_CODE, NO_COUNTRY),
    w("NMT", "Toyota Motor Manufacturing Turkey", "Toyota", UNK, NO_CODE, NO_COUNTRY),

    // --- Japan -----------------------------------------------------------
    w("JT", "Toyota Motor Corporation", "Toyota", UNK, NO_CODE, NO_COUNTRY),
    w("J81", "Isuzu Motors (Geo, Chevrolet)", "Geo|Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("JD1", "Daihatsu Motor Co.", "Daihatsu", UNK, NO_CODE, NO_COUNTRY),
    w("JD2", "Daihatsu Motor Co. (SUV)", "Daihatsu", UNK, NO_CODE, NO_COUNTRY),
    w("JHA", "Hino Motors (Lkw)", "Hino", UNK, NO_CODE, NO_COUNTRY),
    w("JHB", "Hino Motors (Lkw)", "Hino", UNK, NO_CODE, NO_COUNTRY),
    w("JHH", "Hino Motors (Lkw)", "Hino", UNK, NO_CODE, NO_COUNTRY),
    w("JH6", "Hino Motors (Lkw)", "Hino", UNK, NO_CODE, NO_COUNTRY),
    w("2AY", "Hino Motors Canada", "Hino", STD, NO_CODE, NO_COUNTRY),
    w("2AZ", "Hino Motors Canada", "Hino", STD, NO_CODE, NO_COUNTRY),
    w("5PV", "Hino Motors Manufacturing USA", "Hino", STD, NO_CODE, NO_COUNTRY),
    w("7H4", "Hino Motors Manufacturing USA", "Hino", STD, NO_CODE, NO_COUNTRY),
    // Small, former and foreign makers, confirmed by NHTSA vPIC.
    w("4P3", "Diamond-Star Motors / Mitsubishi Motors North America", "Mitsubishi|Plymouth", STD, NO_CODE, NO_COUNTRY),
    w("JA7", "Mitsubishi Motors (pick-up)", "Mitsubishi", UNK, NO_CODE, NO_COUNTRY),
    w("JE4", "Mitsubishi Motors (SUV)", "Mitsubishi|Eagle", UNK, NO_CODE, NO_COUNTRY),
    w("KPH", "Hyundai (Mitsubishi Precis)", "Mitsubishi", UNK, NO_CODE, NO_COUNTRY),
    w("JW6", "Mitsubishi Fuso", "Fuso", UNK, NO_CODE, NO_COUNTRY),
    w("JW7", "Mitsubishi Fuso", "Fuso", UNK, NO_CODE, NO_COUNTRY),
    w("JL6", "Mitsubishi Fuso", "Fuso", UNK, NO_CODE, NO_COUNTRY),
    w("JL7", "Mitsubishi Fuso", "Fuso", UNK, NO_CODE, NO_COUNTRY),
    w("JLS", "Mitsubishi Fuso (Sterling 360)", "Fuso|Sterling", UNK, NO_CODE, NO_COUNTRY),
    w("12A", "Avanti Motor Corporation", "Avanti", UNK, NO_CODE, NO_COUNTRY),
    w("1AC", "American Motors Corporation", "AMC", UNK, NO_CODE, NO_COUNTRY),
    w("1AM", "American Motors Corporation", "AMC", UNK, NO_CODE, NO_COUNTRY),
    w("1CM", "Checker Motors Corporation", "Checker", UNK, NO_CODE, NO_COUNTRY),
    w("1XA", "Excalibur Automobile Corporation", "Excalibur", UNK, NO_CODE, NO_COUNTRY),
    w("2CC", "American Motors Canada", "AMC", UNK, NO_CODE, NO_COUNTRY),
    w("2CM", "American Motors Canada", "AMC", UNK, NO_CODE, NO_COUNTRY),
    w("2E3", "Chrysler Canada (Eagle)", "Eagle", STD, NO_CODE, NO_COUNTRY),
    w("2EZ", "Electra Meccanica Vehicles Corporation", "Electra Meccanica", UNK, NO_CODE, NO_COUNTRY),
    w("2FH", "Zenn Motor Company Limited", "ZENN", UNK, NO_CODE, NO_COUNTRY),
    w("2XM", "AMC Canada (Eagle Premier)", "Eagle", STD, NO_CODE, NO_COUNTRY),
    w("3B4", "Chrysler de México", "Dodge", UNK, NO_CODE, NO_COUNTRY),
    w("3BK", "Kenworth (Mexico)", "Kenworth", UNK, NO_CODE, NO_COUNTRY),
    w("3BP", "Peterbilt (Mexico)", "Peterbilt", UNK, NO_CODE, NO_COUNTRY),
    w("3CA", "Chrysler de México", "Chrysler", UNK, NO_CODE, NO_COUNTRY),
    w("3D2", "Chrysler de México", "Dodge", UNK, NO_CODE, NO_COUNTRY),
    w("3E4", "Chrysler de México", "Fiat", UNK, NO_CODE, NO_COUNTRY),
    w("3MA", "Ford México", "Mercury", UNK, NO_CODE, NO_COUNTRY),
    w("3NE", "Polaris Industries Inc.", "Polaris", UNK, NO_CODE, NO_COUNTRY),
    w("3NS", "Polaris Industries Inc.", "Polaris", UNK, NO_CODE, NO_COUNTRY),
    w("3P3", "Chrysler de México", "Plymouth", UNK, NO_CODE, NO_COUNTRY),
    w("3WK", "Kenworth (Mexico)", "Kenworth", UNK, NO_CODE, NO_COUNTRY),
    w("3WP", "Peterbilt (Mexico)", "Peterbilt", UNK, NO_CODE, NO_COUNTRY),
    w("3X1", "Mack Trucks (Mexico)", "Mack", UNK, NO_CODE, NO_COUNTRY),
    w("3X2", "Mack Trucks (Mexico)", "Mack", UNK, NO_CODE, NO_COUNTRY),
    w("43C", "Consulier Industries, Inc.", "Consulier", UNK, NO_CODE, NO_COUNTRY),
    w("4E3", "Diamond-Star Motors (Eagle)", "Eagle", STD, NO_CODE, NO_COUNTRY),
    w("4XA", "Polaris Industries Inc.", "Polaris", UNK, NO_CODE, NO_COUNTRY),
    w("50G", "Karma Automotive, Inc.", "Karma", UNK, NO_CODE, NO_COUNTRY),
    w("523", "The Vehicle Production Group LLC", "VPG", UNK, NO_CODE, NO_COUNTRY),
    w("52C", "Polaris Industries Inc.", "GEM", UNK, NO_CODE, NO_COUNTRY),
    w("537", "Azure Dynamics", "Azure Dynamics", UNK, NO_CODE, NO_COUNTRY),
    w("53G", "Coda Automotive, Inc.", "Coda", UNK, NO_CODE, NO_COUNTRY),
    w("53T", "Think North America Inc.", "Think", UNK, NO_CODE, NO_COUNTRY),
    w("57W", "AM General LLC", "AM General", UNK, NO_CODE, NO_COUNTRY),
    w("57X", "Polaris Industries Inc.", "Polaris", UNK, NO_CODE, NO_COUNTRY),
    w("5AS", "Polaris Industries Inc.", "GEM", UNK, NO_CODE, NO_COUNTRY),
    w("5BP", "Solectria Corporation", "Solectria", UNK, NO_CODE, NO_COUNTRY),
    w("5CX", "Shelby American, Inc.", "Shelby", UNK, NO_CODE, NO_COUNTRY),
    w("5R6", "Azure Dynamics Inc.", "Azure Dynamics", UNK, NO_CODE, NO_COUNTRY),
    w("5VP", "Polaris Industries Inc.", "Polaris", UNK, NO_CODE, NO_COUNTRY),
    w("7F7", "Arcimoto Inc.", "Arcimoto", UNK, NO_CODE, NO_COUNTRY),
    w("7G0", "Faraday&Future Inc.", "Faraday Future", UNK, NO_CODE, NO_COUNTRY),
    w("7KG", "Vanderhall Motor Works Inc", "Vanderhall", UNK, NO_CODE, NO_COUNTRY),
    w("7NY", "Lordstown Ev Corporation", "Lordstown", UNK, NO_CODE, NO_COUNTRY),
    w("7TN", "Canoo Technologies Inc.", "Canoo", UNK, NO_CODE, NO_COUNTRY),
    w("7TU", "Moke Assembly, LLC", "Moke", UNK, NO_CODE, NO_COUNTRY),
    w("7WB", "Vanderhall North America LLC", "Vanderhall", UNK, NO_CODE, NO_COUNTRY),
    w("7WT", "Canoo Technologies Inc.", "Canoo", UNK, NO_CODE, NO_COUNTRY),
    w("8BR", "Mercedes-Benz Argentina", "Mercedes-Benz", UNK, NO_CODE, NO_COUNTRY),
    w("8BT", "Mercedes-Benz Argentina", "Mercedes-Benz", UNK, NO_CODE, NO_COUNTRY),
    w("8BU", "Mercedes-Benz Argentina", "Mercedes-Benz", UNK, NO_CODE, NO_COUNTRY),
    w("932", "Harley-Davidson do Brasil", "Harley-Davidson", UNK, NO_CODE, NO_COUNTRY),
    w("97N", "Triumph (Brazil)", "Triumph", UNK, NO_CODE, NO_COUNTRY),
    w("9BV", "Volvo do Brasil", "Volvo Trucks", UNK, NO_CODE, NO_COUNTRY),
    w("9C2", "Moto Honda da Amazônia", "Honda", UNK, NO_CODE, NO_COUNTRY),
    w("9C6", "Yamaha Motor da Amazônia", "Yamaha", UNK, NO_CODE, NO_COUNTRY),
    w("J87", "Isuzu (Asüna)", "Asüna|Pontiac", UNK, NO_CODE, NO_COUNTRY),
    w("JE3", "Mitsubishi (Eagle)", "Eagle", STD, NO_CODE, NO_COUNTRY),
    w("MN3", "Mitsubishi Thailand (Eagle Vista)", "Eagle", UNK, NO_CODE, NO_COUNTRY),
    w("SD8", "Moke International Limited", "Moke", UNK, NO_CODE, NO_COUNTRY),
    w("TAP", "Polaris Industries Inc.", "Polaris|Goupil", UNK, NO_CODE, NO_COUNTRY),
    w("UU3", "ARO", "ARO", UNK, NO_CODE, NO_COUNTRY),
    w("VX1", "Zavodi Crvena Zastava", "Yugo|Zastava", UNK, NO_CODE, NO_COUNTRY),
    w("ZAP", "Piaggio & C.S.P.A.", "Piaggio", UNK, NO_CODE, NO_COUNTRY),
    w("ZBB", "Carrozzeria Bertone Spa", "Bertone", UNK, NO_CODE, NO_COUNTRY),
    w("ZFR", "Pininfarina", "Pininfarina", UNK, NO_CODE, NO_COUNTRY),
    w("ZLF", "Tazzari Gl Spa", "Tazzari", UNK, NO_CODE, NO_COUNTRY),
    w("ZRG", "Tazzari Gl Imola Spa", "Tazzari", UNK, NO_CODE, NO_COUNTRY),
    w("JTH", "Toyota Motor Corporation (Lexus)", "Lexus", UNK, NO_CODE, NO_COUNTRY),
    w("JTJ", "Toyota Motor Corporation (Lexus SUV)", "Lexus", UNK, NO_CODE, NO_COUNTRY),
    w("JT6", "Toyota Motor Corporation (Lexus SUV, bis 2002)", "Lexus", UNK, NO_CODE, NO_COUNTRY),
    w("JT8", "Toyota Motor Corporation (Lexus, bis 2002)", "Lexus", UNK, NO_CODE, NO_COUNTRY),
    w("JTK", "Toyota Motor Corporation (Scion)", "Scion|Toyota", STD, NO_CODE, NO_COUNTRY),
    w("JTL", "Toyota Motor Corporation (Scion)", "Scion|Toyota", STD, NO_CODE, NO_COUNTRY),
    w("YBC", "Toyota GR Supra, gebaut von Magna Steyr", "Toyota", UNK, NO_CODE, IN_AUSTRIA),
    w("JHM", "Honda Motor Co.", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("JHL", "Honda Motor Co. (SUV)", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("SD7", "Aston Martin (DBX)", "Aston Martin", STD, NO_CODE, NO_COUNTRY),
    w("JH4", "Honda Motor Co. (Acura)", "Acura", STD, NO_CODE, NO_COUNTRY),
    w("JR2", "Isuzu Oasis, gebaut von Honda", "Isuzu", STD, NO_CODE, NO_COUNTRY),
    w("JH1", "Honda Motor Co. (Pick-up)", "Honda", UNK, NO_CODE, NO_COUNTRY),
    w("JNT", "Nissan Motor Co.", "Nissan", UNK, NO_CODE, NO_COUNTRY),
    w("JNX", "Nissan Motor Co.", "Nissan", UNK, NO_CODE, NO_COUNTRY),
    w("JN1", "Nissan Motor Co.", "Nissan|Infiniti", UNK, NO_CODE, NO_COUNTRY),
    w("JN3", "Nissan Motor Co.", "Nissan", UNK, NO_CODE, NO_COUNTRY),
    w("JNA", "UD Trucks (Nissan Diesel)", "UD Trucks", STD, NO_CODE, NO_COUNTRY),
    w("JNE", "UD Trucks (Nissan Diesel)", "UD Trucks", STD, NO_CODE, NO_COUNTRY),
    // Only in the register of New Zealand, about 3,500 trucks, all with a 0 at
    // position 10.
    w("JNB", "UD Trucks (Nissan Diesel)", "UD Trucks", NO_YEAR, NO_CODE, NO_COUNTRY),
    w("JN6", "Nissan Motor Co.", "Nissan", UNK, NO_CODE, NO_COUNTRY),
    w("JN8", "Nissan Motor Co.", "Nissan|Infiniti", UNK, NO_CODE, NO_COUNTRY),
    w("JNK", "Nissan Motor Co. (Infiniti)", "Infiniti", UNK, NO_CODE, NO_COUNTRY),
    w("JNR", "Nissan Motor Co. (Infiniti SUV)", "Infiniti", UNK, NO_CODE, NO_COUNTRY),
    w("JM1", "Mazda Motor Corporation", "Mazda", UNK, NO_CODE, NO_COUNTRY),
    w("JM3", "Mazda Motor Corporation (SUV)", "Mazda", UNK, NO_CODE, NO_COUNTRY),
    w("JM0", "Mazda Motor Corporation", "Mazda", UNK, NO_CODE, NO_COUNTRY),
    w("JM4", "Mazda Motor Corporation", "Mazda", NO_YEAR, NO_CODE, NO_COUNTRY),
    w("JM6", "Mazda Motor Corporation", "Mazda", NO_YEAR, NO_CODE, NO_COUNTRY),
    w("YCM", "Mazda (Europa)", "Mazda", NO_YEAR, NO_CODE, NO_COUNTRY),
    w("MM0", "Mazda (Thailand)", "Mazda", NO_YEAR, NO_CODE, NO_COUNTRY),
    w("MP2", "Mazda BT-50, gebaut von Isuzu", "Mazda", NO_YEAR, NO_CODE, NO_COUNTRY),
    w("LVR", "Changan Mazda", "Mazda", STD, NO_CODE, NO_COUNTRY),
    w("JC1", "Mazda Motor Corporation (Fiat 124 Spider)", "Fiat|Mazda", STD, NO_CODE, NO_COUNTRY),
    w("JA3", "Mitsubishi Motors", "Mitsubishi", UNK, NO_CODE, NO_COUNTRY),
    w("JA4", "Mitsubishi Motors (SUV)", "Mitsubishi", UNK, NO_CODE, NO_COUNTRY),
    w("JMF", "Mitsubishi Motors (Australien, Neuseeland)", "Mitsubishi", STD, NO_CODE, NO_COUNTRY),
    w("JMA", "Mitsubishi Motors", "Mitsubishi", UNK, NO_CODE, NO_COUNTRY),
    w("JMP", "Mitsubishi Motors", "Mitsubishi", UNK, NO_CODE, NO_COUNTRY),
    w("MMC", "Mitsubishi Motors Thailand", "Mitsubishi", STD, NO_CODE, NO_COUNTRY),
    w("MMT", "Mitsubishi Motors Thailand", "Mitsubishi", UNK, NO_CODE, NO_COUNTRY),
    w("MK2", "Mitsubishi Motors Indonesia", "Mitsubishi", UNK, NO_CODE, NO_COUNTRY),
    w("XMD", "NedCar (Mitsubishi)", "Mitsubishi", STD, NO_CODE, NO_COUNTRY),
    w("XNC", "NedCar (Mitsubishi)", "Mitsubishi", UNK, NO_CODE, NO_COUNTRY),
    w("4MB", "Mitsubishi Motors North America", "Mitsubishi", STD, NO_CODE, NO_COUNTRY),
    w("JB3", "Mitsubishi Motors (Dodge)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("JF1", "Subaru (Fuji Heavy Industries)", "Subaru", UNK, NO_CODE, NO_COUNTRY),
    w("JF2", "Subaru (Fuji Heavy Industries, SUV)", "Subaru", UNK, NO_CODE, NO_COUNTRY),
    w("JF3", "Subaru (Fuji Heavy Industries, SUV)", "Subaru", UNK, NO_CODE, NO_COUNTRY),
    w("JF4", "Saab 9-2X, gebaut von Subaru", "Saab", STD, NO_CODE, NO_COUNTRY),
    w("JS2", "Suzuki Motor Corporation", "Suzuki", UNK, NO_CODE, NO_COUNTRY),
    w("JS3", "Suzuki Motor Corporation (SUV)", "Suzuki", UNK, NO_CODE, NO_COUNTRY),
    w("JSA", "Suzuki Motor Corporation (Europa)", "Suzuki", UNK, NO_CODE, NO_COUNTRY),
    w("JS4", "Suzuki Motor Corporation (SUV)", "Suzuki", UNK, NO_CODE, NO_COUNTRY),
    w("JST", "Suzuki Across, gebaut von Toyota", "Suzuki", UNK, NO_CODE, NO_COUNTRY),
    w("MMS", "Suzuki Motor Thailand", "Suzuki", UNK, NO_CODE, NO_COUNTRY),
    w("MHY", "Suzuki Indomobil", "Suzuki", UNK, NO_CODE, NO_COUNTRY),
    w("JG7", "Suzuki (Swift, General Motors)", "Suzuki", UNK, NO_CODE, NO_COUNTRY),
    w("JGC", "Suzuki (SUV, General Motors)", "Suzuki|Geo", UNK, NO_CODE, NO_COUNTRY),
    w("JG1", "Suzuki (Chevrolet)", "Chevrolet|Geo", UNK, NO_CODE, NO_COUNTRY),
    // Motorcycles.
    w("JH2", "Honda Motor Co. (Motorrad)", "Honda", UNK, NO_CODE, NO_COUNTRY),
    w("1HF", "Honda (Motorrad, ATV, USA)", "Honda", UNK, NO_CODE, NO_COUNTRY),
    w("JS1", "Suzuki Motor Corporation (Motorrad)", "Suzuki", UNK, NO_CODE, NO_COUNTRY),
    w("JYA", "Yamaha Motor Co. (Motorrad)", "Yamaha", UNK, NO_CODE, NO_COUNTRY),
    w("LPR", "Yamaha (Motorrad, China)", "Yamaha", UNK, NO_CODE, NO_COUNTRY),
    w("MH3", "Yamaha (Motorrad, Indonesien)", "Yamaha", UNK, NO_CODE, NO_COUNTRY),
    w("RKR", "Yamaha Motor Taiwan (Motorrad)", "Yamaha", UNK, NO_CODE, NO_COUNTRY),
    w("JKA", "Kawasaki Motors (Motorrad)", "Kawasaki", UNK, NO_CODE, NO_COUNTRY),
    w("ML5", "Kawasaki Motors (Motorrad, Thailand)", "Kawasaki", UNK, NO_CODE, NO_COUNTRY),
    w("VBK", "KTM", "KTM|Husqvarna|GasGas", UNK, NO_CODE, NO_COUNTRY),
    w("ZDM", "Ducati Motor Holding", "Ducati", UNK, NO_CODE, NO_COUNTRY),
    w("ML0", "Ducati (Thailand)", "Ducati", UNK, NO_CODE, NO_COUNTRY),
    w("SMT", "Triumph Motorcycles", "Triumph", UNK, NO_CODE, NO_COUNTRY),
    w("1HD", "Harley-Davidson", "Harley-Davidson", UNK, NO_CODE, NO_COUNTRY),
    w("WB1", "BMW Motorrad", "BMW", UNK, NO_CODE, NO_COUNTRY),
    // Plants outside the home country of the brand (DecodeWMI, 2026-12-14).
    w("MLH", "Thai Honda (Motorrad)", "Honda", UNK, NO_CODE, NO_COUNTRY),
    w("MH4", "Kawasaki Motors (Motorrad, Indonesien)", "Kawasaki", UNK, NO_CODE, NO_COUNTRY),
    // Bajaj builds under its own name and the small KTM and Husqvarna.
    w("MD2", "Bajaj Auto", "KTM|Husqvarna|Bajaj", UNK, NO_CODE, NO_COUNTRY),
    w("VTT", "Suzuki (Motorrad, Spanien)", "Suzuki", UNK, NO_CODE, NO_COUNTRY),
    w("5HD", "Harley-Davidson (USA)", "Harley-Davidson", UNK, NO_CODE, NO_COUNTRY),
    w("WB3", "BMW Motorrad (Indien)", "BMW", UNK, NO_CODE, NO_COUNTRY),
    w("WB4", "BMW Motorrad (Roller)", "BMW", STD, NO_CODE, NO_COUNTRY),
    w("JKB", "Kawasaki Motors (Motorrad)", "Kawasaki", UNK, NO_CODE, NO_COUNTRY),
    w("RLH", "Honda Vietnam", "Honda", UNK, NO_CODE, NO_COUNTRY),
    w("JAA", "Isuzu Motors", "Isuzu|Holden|Opel", UNK, NO_CODE, NO_COUNTRY),
    w("JAC", "Isuzu Motors (SUV)", "Isuzu|Holden|Opel", UNK, NO_CODE, NO_COUNTRY),
    w("JAL", "Isuzu Motors (Lkw)", "Isuzu|Chevrolet|Hino", UNK, NO_CODE, NO_COUNTRY),

    // --- Korea -----------------------------------------------------------
    w("KMH", "Hyundai Motor Company", "Hyundai", STD, NO_CODE, NO_COUNTRY),
    w("Z94", "Hyundai Motor Manufacturing Rus", "Hyundai|Kia", STD, NO_CODE, NO_COUNTRY),
    w("KM8", "Hyundai Motor Company (SUV)", "Hyundai", STD, NO_CODE, NO_COUNTRY),
    w("KMF", "Hyundai Motor Company (Transporter)", "Hyundai", STD, NO_CODE, NO_COUNTRY),
    w("KMT", "Genesis Motor", "Genesis", STD, NO_CODE, NO_COUNTRY),
    w("KMU", "Genesis Motor (SUV)", "Genesis", STD, NO_CODE, NO_COUNTRY),
    w("KNA", "Kia Corporation", "Kia", STD, NO_CODE, NO_COUNTRY),
    w("KND", "Kia Corporation (SUV)", "Kia", STD, NO_CODE, NO_COUNTRY),
    w("KLA", "Daewoo Motor", "Daewoo|Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("KL1", "GM Daewoo / GM Korea", "Chevrolet|Daewoo", STD, NO_CODE, NO_COUNTRY),
    w("KL4", "GM Korea (Buick)", "Buick", STD, NO_CODE, NO_COUNTRY),
    w("KL7", "GM Korea (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("KL8", "GM Korea (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("KNM", "Renault Samsung Motors", "Renault|Nissan|Renault Samsung", STD, NO_CODE, NO_COUNTRY),
    w("KL5", "GM Daewoo (Suzuki)", "Suzuki", STD, NO_CODE, NO_COUNTRY),

    // --- China, Vietnam, India, South East Asia -------------------------
    w("LSG", "SAIC-GM", "Buick|Chevrolet|Cadillac", STD, NO_CODE, NO_COUNTRY),
    w("LRB", "SAIC-GM (Export)", "Buick|Cadillac", STD, NO_CODE, NO_COUNTRY),
    w("LGX", "BYD Auto", "BYD|Fang Cheng Bao", STD, NO_CODE, NO_COUNTRY),
    w("LC0", "BYD Auto", "BYD|Denza|Fang Cheng Bao|Yangwang", STD, NO_CODE, NO_COUNTRY),
    w("LPE", "BYD Auto", "BYD", STD, NO_CODE, NO_COUNTRY),
    w("LMP", "Geely Farizon", "Geely", STD, NO_CODE, NO_COUNTRY),
    w("LMX", "Dongfeng Forthing", "Dongfeng", STD, NO_CODE, NO_COUNTRY),
    w("MNU", "Great Wall Motor Thailand", "ORA|Great Wall", STD, NO_CODE, NO_COUNTRY),
    w("LA9", "BYD Auto", "BYD", STD, NO_CODE, NO_COUNTRY),
    w("L6T", "Zhejiang Geely (Geely, Zeekr, Lynk & Co)", "Geely|Zeekr|Lynk & Co|Polestar", STD, NO_CODE, NO_COUNTRY),
    w("LFP", "FAW Car (Hongqi, Bestune)", "Hongqi|FAW|Mazda", STD, NO_CODE, NO_COUNTRY),
    w("RLL", "VinFast", "VinFast", STD, NO_CODE, NO_COUNTRY),
    w("MAJ", "Ford India", "Ford", UNK, NO_CODE, NO_COUNTRY),
    // 28 and 6 cars of the register of Pudahuel, Chile, all of one maker.
    w("MZB", "Kia India", "Kia", UNK, NO_CODE, NO_COUNTRY),
    w("MF3", "Hyundai Motor Indonesia", "Hyundai", UNK, NO_CODE, NO_COUNTRY),
    // The next ones after the vehicle registers of Finland and New Zealand.
    w("MPB", "Ford Thailand", "Ford", UNK, NO_CODE, NO_COUNTRY),
    w("KNC", "Kia Corporation", "Kia", STD, NO_CODE, NO_COUNTRY),
    w("NLJ", "Hyundai Assan", "Hyundai", STD, NO_CODE, NO_COUNTRY),
    w("3MF", "BMW M (Mexico)", "BMW", STD, NO_CODE, NO_COUNTRY),
    w("VYS", "Renault (Ampere)", "Renault", NO_YEAR, NO_CODE, NO_COUNTRY),
    w("ML3", "Mitsubishi Motors (Thailand)", "Mitsubishi", UNK, NO_CODE, NO_COUNTRY),

    // --- USA: General Motors --------------------------------------------
    w("1GA", "General Motors (Chevrolet Van)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("1GE", "General Motors USA", "Chevrolet|GMC|Buick|Cadillac|Pontiac|Oldsmobile|Saturn", STD, NO_CODE, NO_COUNTRY),
    w("1GG", "General Motors (Isuzu)", "Isuzu", STD, NO_CODE, NO_COUNTRY),
    w("1GH", "General Motors (Oldsmobile)", "Oldsmobile|Holden", STD, NO_CODE, NO_COUNTRY),
    w("1GJ", "General Motors (GMC Van)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("1G0", "General Motors USA", "Chevrolet|GMC|Buick|Cadillac|Pontiac|Oldsmobile|Saturn|Opel", STD, NO_CODE, NO_COUNTRY),
    w("1G5", "General Motors (GMC, Pontiac)", "GMC|Pontiac", STD, NO_CODE, NO_COUNTRY),
    w("1G7", "General Motors (Pontiac)", "Pontiac", STD, NO_CODE, NO_COUNTRY),
    w("1G1", "General Motors (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("1GC", "General Motors (Chevrolet Truck)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("1GN", "General Motors (Chevrolet SUV)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("1GB", "General Motors (Chevrolet Nutzfahrzeug)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("1G2", "General Motors (Pontiac)", "Pontiac", STD, NO_CODE, NO_COUNTRY),
    w("1GM", "General Motors (Pontiac MPV)", "Pontiac", STD, NO_CODE, NO_COUNTRY),
    w("1G3", "General Motors (Oldsmobile)", "Oldsmobile", STD, NO_CODE, NO_COUNTRY),
    w("1G4", "General Motors (Buick)", "Buick", STD, NO_CODE, NO_COUNTRY),
    w("1G6", "General Motors (Cadillac)", "Cadillac", STD, NO_CODE, NO_COUNTRY),
    w("1GY", "General Motors (Cadillac SUV)", "Cadillac", STD, NO_CODE, NO_COUNTRY),
    w("1G8", "General Motors (Saturn)", "Saturn", STD, NO_CODE, NO_COUNTRY),
    w("1GT", "General Motors (GMC Truck)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("1GK", "General Motors (GMC SUV)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("1GD", "General Motors (GMC Nutzfahrzeug)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("4KB", "General Motors (Chevrolet Lkw)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("4KL", "General Motors (Isuzu Lkw)", "Isuzu", STD, NO_CODE, NO_COUNTRY),
    w("54D", "Isuzu Lkw (USA)", "Isuzu|Chevrolet|GMC", STD, NO_CODE, NO_COUNTRY),
    w("1HA", "Navistar (Chevrolet Fahrgestell)", "Chevrolet|International", STD, NO_CODE, NO_COUNTRY),
    w("2GA", "General Motors of Canada (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("2GB", "General Motors of Canada (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("2GC", "General Motors of Canada (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("2GD", "General Motors of Canada (GMC)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("2GE", "General Motors of Canada (Cadillac)", "Cadillac", STD, NO_CODE, NO_COUNTRY),
    w("2GH", "General Motors of Canada (GMC)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("2GJ", "General Motors of Canada (GMC)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("2GT", "General Motors of Canada (GMC)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("2G0", "General Motors of Canada (GMC)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("2G3", "General Motors of Canada (Oldsmobile)", "Oldsmobile", STD, NO_CODE, NO_COUNTRY),
    w("2G5", "General Motors of Canada (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("2G6", "General Motors of Canada (Cadillac)", "Cadillac", STD, NO_CODE, NO_COUNTRY),
    w("2G7", "General Motors of Canada (Pontiac)", "Pontiac", STD, NO_CODE, NO_COUNTRY),
    w("2G8", "General Motors of Canada (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("2G1", "General Motors of Canada (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("2G2", "General Motors of Canada (Pontiac)", "Pontiac", STD, NO_CODE, NO_COUNTRY),
    w("2G4", "General Motors of Canada (Buick)", "Buick", STD, NO_CODE, NO_COUNTRY),
    w("2GN", "General Motors of Canada (Chevrolet SUV)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("2GK", "General Motors of Canada (GMC SUV)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("2CN", "CAMI Automotive (Chevrolet)", "Chevrolet|Geo", STD, NO_CODE, NO_COUNTRY),
    w("2C1", "CAMI Automotive (Chevrolet)", "Chevrolet|Geo", STD, NO_CODE, NO_COUNTRY),
    w("2CK", "CAMI Automotive (Pontiac)", "Pontiac|GMC", STD, NO_CODE, NO_COUNTRY),
    w("2CT", "CAMI Automotive (GMC)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("3GB", "General Motors de México (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("3GC", "General Motors de México (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("3GD", "General Motors de México (GMC, Saab)", "GMC|Saab", STD, NO_CODE, NO_COUNTRY),
    w("3GG", "General Motors de México (Cadillac)", "Cadillac", STD, NO_CODE, NO_COUNTRY),
    w("3GK", "General Motors de México (GMC)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("3GM", "General Motors de México (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("3GP", "Honda Prologue, gebaut von General Motors de México", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("3GT", "General Motors de México (GMC)", "GMC", STD, NO_CODE, NO_COUNTRY),
    w("3GY", "General Motors de México (Cadillac)", "Cadillac", STD, NO_CODE, NO_COUNTRY),
    w("3G3", "General Motors de México (Oldsmobile)", "Oldsmobile", STD, NO_CODE, NO_COUNTRY),
    w("3G4", "General Motors de México (Buick)", "Buick", STD, NO_CODE, NO_COUNTRY),
    w("3G5", "General Motors de México (Buick)", "Buick", STD, NO_CODE, NO_COUNTRY),
    w("3G1", "General Motors de México (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("3GN", "General Motors de México (Chevrolet SUV)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("3G2", "General Motors de México (Pontiac)", "Pontiac", STD, NO_CODE, NO_COUNTRY),
    w("3G7", "General Motors de México (Pontiac SUV)", "Pontiac", STD, NO_CODE, NO_COUNTRY),
    w("3GS", "General Motors de México (Saturn SUV)", "Saturn", STD, NO_CODE, NO_COUNTRY),
    w("5GA", "General Motors (Buick SUV)", "Buick", STD, NO_CODE, NO_COUNTRY),
    w("5GR", "General Motors (Hummer H2)", "Hummer", STD, NO_CODE, NO_COUNTRY),
    w("5GT", "General Motors (Hummer H3)", "Hummer", STD, NO_CODE, NO_COUNTRY),
    w("5GN", "General Motors (Hummer H3T)", "Hummer", STD, NO_CODE, NO_COUNTRY),
    w("5GZ", "General Motors (Saturn SUV)", "Saturn", STD, NO_CODE, NO_COUNTRY),
    w("5Y2", "NUMMI (Pontiac Vibe)", "Pontiac", STD, NO_CODE, NO_COUNTRY),
    w("1Y1", "NUMMI (Chevrolet)", "Chevrolet|Geo", STD, NO_CODE, NO_COUNTRY),
    w("137", "AM General (Hummer H1)", "Hummer", STD, NO_CODE, NO_COUNTRY),
    w("6G1", "General Motors-Holden", "Holden|Chevrolet|Vauxhall", STD, NO_CODE, NO_COUNTRY),
    w("KL3", "GM Korea (Holden)", "Holden", STD, NO_CODE, NO_COUNTRY),
    w("MMU", "General Motors Thailand", "Holden|Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("MMM", "General Motors Thailand", "Holden|Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("6G2", "General Motors-Holden (Pontiac)", "Pontiac", STD, NO_CODE, NO_COUNTRY),
    w("6G3", "General Motors-Holden (Chevrolet)", "Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("KL2", "GM Daewoo (Pontiac)", "Pontiac", STD, NO_CODE, NO_COUNTRY),

    // --- USA: Ford --------------------------------------------------------
    w("1FB", "Ford Motor Company", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("1FC", "Ford Motor Company", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("1FL", "Ford Motor Company", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("1F1", "Ford Motor Company", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("1F7", "Ford Motor Company", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("1F6", "Ford (Fahrgestell für Wohnmobile)", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("1FA", "Ford Motor Company (Pkw)", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("1FM", "Ford Motor Company (SUV, MPV)", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("1FT", "Ford Motor Company (Truck)", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("1FD", "Ford Motor Company (Nutzfahrzeug)", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("1FU", "Freightliner", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("1FV", "Freightliner", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("3AL", "Freightliner Trucks (México)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("4UZ", "Freightliner Custom Chassis", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("1ZV", "AutoAlliance International (Ford)", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("2FA", "Ford Motor Company of Canada", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("2FB", "Ford Motor Company of Canada", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("2FC", "Ford Motor Company of Canada", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("2FD", "Ford Motor Company of Canada", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("2FM", "Ford Motor Company of Canada", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("2FT", "Ford Motor Company of Canada", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("3FA", "Ford de México", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("3FB", "Ford de México", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("3FC", "Ford de México", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("3FD", "Ford de México", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("3FE", "Ford de México", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("3FM", "Ford de México", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("3FT", "Ford de México", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("3FN", "Blue Diamond Truck (Ford)", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("3FR", "Blue Diamond Truck (Ford)", "Ford", STD, NO_CODE, NO_COUNTRY),
    w("1LJ", "Ford Motor Company (Lincoln)", "Lincoln", STD, NO_CODE, NO_COUNTRY),
    w("1LN", "Ford Motor Company (Lincoln)", "Lincoln", STD, NO_CODE, NO_COUNTRY),
    w("1L1", "Ford Motor Company (Lincoln)", "Lincoln", STD, NO_CODE, NO_COUNTRY),
    w("5LD", "Ford Motor Company (Lincoln SUV)", "Lincoln", STD, NO_CODE, NO_COUNTRY),
    w("5LM", "Ford Motor Company (Lincoln SUV)", "Lincoln", STD, NO_CODE, NO_COUNTRY),
    w("5LT", "Ford Motor Company (Lincoln SUV)", "Lincoln", STD, NO_CODE, NO_COUNTRY),
    w("5L1", "Ford Motor Company (Lincoln SUV)", "Lincoln", STD, NO_CODE, NO_COUNTRY),
    w("2LM", "Ford Motor Company of Canada (Lincoln)", "Lincoln", STD, NO_CODE, NO_COUNTRY),
    w("2LN", "Ford Motor Company of Canada (Lincoln)", "Lincoln", STD, NO_CODE, NO_COUNTRY),
    w("3LN", "Ford de México (Lincoln)", "Lincoln", STD, NO_CODE, NO_COUNTRY),
    w("1ME", "Ford Motor Company (Mercury)", "Mercury", STD, NO_CODE, NO_COUNTRY),
    w("2ME", "Ford Motor Company of Canada (Mercury)", "Mercury", STD, NO_CODE, NO_COUNTRY),
    w("4M2", "Ford Motor Company (Mercury SUV)", "Mercury", STD, NO_CODE, NO_COUNTRY),
    w("1ZW", "AutoAlliance International (Mercury)", "Mercury", STD, NO_CODE, NO_COUNTRY),
    w("2MH", "Ford Motor Company of Canada (Mercury)", "Mercury", STD, NO_CODE, NO_COUNTRY),
    w("2MR", "Ford Motor Company of Canada (Mercury MPV)", "Mercury", STD, NO_CODE, NO_COUNTRY),
    w("3ME", "Ford de México (Mercury)", "Mercury", STD, NO_CODE, NO_COUNTRY),
    w("9BF", "Ford do Brasil", "Ford", STD, NO_CODE, NO_COUNTRY),

    // --- USA: Chrysler, Dodge, Jeep, Plymouth, Ram ----------------------
    w("1C3", "Chrysler (Pkw)", "Chrysler|Dodge", STD, NO_CODE, NO_COUNTRY),
    w("1C4", "Chrysler (MPV, SUV)", "Jeep|Chrysler|Dodge", STD, NO_CODE, NO_COUNTRY),
    w("1C6", "Chrysler (Ram Truck)", "Ram|Dodge|Jeep", STD, NO_CODE, NO_COUNTRY),
    w("1C8", "Chrysler (MPV)", "Chrysler|Dodge", STD, NO_CODE, NO_COUNTRY),
    w("1A4", "Chrysler (MPV)", "Chrysler", STD, NO_CODE, NO_COUNTRY),
    w("1A8", "Chrysler (SUV)", "Chrysler", STD, NO_CODE, NO_COUNTRY),
    w("4C3", "Chrysler, gebaut von Mitsubishi", "Chrysler", STD, NO_CODE, NO_COUNTRY),
    w("1B3", "Dodge (Pkw)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("1B4", "Dodge (MPV)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("1B7", "Dodge (Truck)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("1B6", "Chrysler (Dodge Fahrgestell)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("1B8", "Chrysler (Dodge SUV)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("4B3", "Chrysler (Dodge), gebaut von Mitsubishi", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("1D3", "Dodge (Ram Truck)", "Dodge|Ram", STD, NO_CODE, NO_COUNTRY),
    w("1D4", "Dodge (SUV)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("1D7", "Dodge (Ram Truck)", "Dodge|Ram", STD, NO_CODE, NO_COUNTRY),
    w("1D8", "Dodge (SUV)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("1J4", "Jeep (SUV)", "Jeep", STD, NO_CODE, NO_COUNTRY),
    w("1J8", "Jeep (SUV)", "Jeep", STD, NO_CODE, NO_COUNTRY),
    w("2J4", "Chrysler Canada (Jeep)", "Jeep", STD, NO_CODE, NO_COUNTRY),
    w("1P3", "Plymouth (Pkw)", "Plymouth", STD, NO_CODE, NO_COUNTRY),
    w("1P4", "Plymouth (MPV)", "Plymouth", STD, NO_CODE, NO_COUNTRY),
    w("2B3", "Chrysler Canada (Dodge)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("2B4", "Chrysler Canada (Dodge MPV)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("2B5", "Chrysler Canada (Dodge Van)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("2B6", "Chrysler Canada (Dodge Van)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("2B7", "Chrysler Canada (Dodge Van)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("2B8", "Chrysler Canada (Dodge Van)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("2D7", "Chrysler Canada (Dodge Van)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("2D4", "Chrysler Canada (Dodge MPV)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("2D8", "Chrysler Canada (Dodge MPV)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("2V4", "Chrysler Canada (Volkswagen Routan)", "Volkswagen", STD, NO_CODE, NO_COUNTRY),
    w("2V8", "Chrysler Canada (Volkswagen Routan)", "Volkswagen", STD, NO_CODE, NO_COUNTRY),
    w("2C3", "Chrysler Canada (Pkw)", "Chrysler|Dodge|Lancia", STD, NO_CODE, NO_COUNTRY),
    w("2C4", "Chrysler Canada (MPV)", "Chrysler|Dodge|Volkswagen|Lancia", STD, NO_CODE, NO_COUNTRY),
    w("2P4", "Chrysler Canada (Plymouth MPV)", "Plymouth", STD, NO_CODE, NO_COUNTRY),
    w("2A4", "Chrysler Canada (MPV)", "Chrysler", STD, NO_CODE, NO_COUNTRY),
    w("2A8", "Chrysler Canada (MPV)", "Chrysler", STD, NO_CODE, NO_COUNTRY),
    w("2C8", "Chrysler Canada (MPV)", "Chrysler", STD, NO_CODE, NO_COUNTRY),
    w("3C4", "Chrysler de México (MPV)", "Chrysler|Dodge|Jeep|Fiat", STD, NO_CODE, NO_COUNTRY),
    w("3A4", "Chrysler de México (MPV)", "Chrysler", STD, NO_CODE, NO_COUNTRY),
    w("3A8", "Chrysler de México (MPV)", "Chrysler", STD, NO_CODE, NO_COUNTRY),
    w("3C8", "Chrysler de México (MPV)", "Chrysler", STD, NO_CODE, NO_COUNTRY),
    w("3C6", "Chrysler de México (Ram)", "Ram|Dodge", STD, NO_CODE, NO_COUNTRY),
    w("3C7", "Chrysler de México (Ram Fahrgestell)", "Ram|Dodge", STD, NO_CODE, NO_COUNTRY),
    w("3D7", "Chrysler de México (Ram)", "Dodge|Ram", STD, NO_CODE, NO_COUNTRY),
    w("3B6", "Chrysler de México (Dodge Truck)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("3B7", "Chrysler de México (Dodge Truck)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("3D3", "Chrysler de México (Dodge Truck)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("3D4", "Chrysler de México (Dodge SUV)", "Dodge", STD, NO_CODE, NO_COUNTRY),
    w("3D6", "Chrysler de México (Ram Fahrgestell)", "Dodge|Ram", STD, NO_CODE, NO_COUNTRY),

    // --- USA, Canada, Mexico: other makers ------------------------------
    w("1HG", "Honda of America", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("19X", "Honda Manufacturing of Indiana", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("19U", "Honda of America (Acura)", "Acura", STD, NO_CODE, NO_COUNTRY),
    w("2HG", "Honda of Canada", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("2HK", "Honda of Canada (SUV)", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("2HJ", "Honda of Canada (Pick-up)", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("2HN", "Honda of Canada (Acura SUV)", "Acura", STD, NO_CODE, NO_COUNTRY),
    w("2HH", "Honda of Canada (Acura)", "Acura", STD, NO_CODE, NO_COUNTRY),
    w("2HU", "Honda of Canada (Acura)", "Acura", STD, NO_CODE, NO_COUNTRY),
    w("3HG", "Honda de México", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("3CZ", "Honda de México (SUV)", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("3DH", "Honda de México", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("3HD", "Honda de México (Acura)", "Honda|Acura", STD, NO_CODE, NO_COUNTRY),
    w("5FN", "Honda Manufacturing of Alabama", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("5FP", "Honda Manufacturing of Alabama (Pick-up)", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("5J6", "Honda of America (SUV)", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("5J7", "Honda of America (SUV)", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("5KB", "Honda of America", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("4S6", "Honda Passport, gebaut von Isuzu", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("5J8", "Honda of America (Acura SUV)", "Acura", STD, NO_CODE, NO_COUNTRY),
    w("19V", "Honda Manufacturing of Indiana (Acura)", "Acura", STD, NO_CODE, NO_COUNTRY),
    w("5FR", "Honda Manufacturing of Alabama (Acura SUV)", "Acura", STD, NO_CODE, NO_COUNTRY),
    w("5FS", "Honda Manufacturing of Alabama (Acura)", "Acura", STD, NO_CODE, NO_COUNTRY),
    w("5KC", "Honda of America (Acura)", "Acura", STD, NO_CODE, NO_COUNTRY),
    w("4W5", "Acura ZDX, gebaut von General Motors", "Acura", STD, NO_CODE, NO_COUNTRY),
    w("7FA", "Honda Manufacturing of Indiana (SUV)", "Honda", STD, NO_CODE, NO_COUNTRY),
    w("4T1", "Toyota Motor Manufacturing Kentucky", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("4T3", "Toyota Motor Manufacturing (SUV)", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("4T4", "Toyota Motor Manufacturing", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("5TD", "Toyota Motor Manufacturing Indiana", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("5TF", "Toyota Motor Manufacturing Texas", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("5TB", "Toyota Motor Manufacturing (Truck)", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("4TA", "NUMMI (Toyota Truck)", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("5TE", "NUMMI (Toyota Tacoma)", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("7SV", "Toyota Motor Manufacturing Texas (SUV)", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("5YF", "Toyota Motor Manufacturing Mississippi", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("1NX", "NUMMI (Toyota)", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("2T1", "Toyota Motor Manufacturing Canada", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("2T2", "Toyota Motor Manufacturing Canada (Lexus)", "Lexus", STD, NO_CODE, NO_COUNTRY),
    w("2T3", "Toyota Motor Manufacturing Canada (SUV)", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("3TM", "Toyota Motor Manufacturing de Baja California", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("3TY", "Toyota Motor Manufacturing de Guanajuato", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("3MY", "Mazda de México (Toyota, Scion)", "Toyota|Scion", STD, NO_CODE, NO_COUNTRY),
    w("58A", "Toyota Motor Manufacturing Kentucky (Lexus)", "Lexus", STD, NO_CODE, NO_COUNTRY),
    w("7MU", "Mazda Toyota Manufacturing (Toyota)", "Toyota", STD, NO_CODE, NO_COUNTRY),
    w("7MM", "Mazda Toyota Manufacturing (Mazda)", "Mazda", STD, NO_CODE, NO_COUNTRY),
    w("1YV", "Mazda (AutoAlliance)", "Mazda", STD, NO_CODE, NO_COUNTRY),
    w("4F2", "Mazda (gebaut von Ford, SUV)", "Mazda", STD, NO_CODE, NO_COUNTRY),
    w("4F4", "Mazda (gebaut von Ford, Truck)", "Mazda", STD, NO_CODE, NO_COUNTRY),
    w("3MZ", "Mazda de México", "Mazda", STD, NO_CODE, NO_COUNTRY),
    w("3MD", "Mazda de México", "Mazda", STD, NO_CODE, NO_COUNTRY),
    w("3MV", "Mazda de México (SUV)", "Mazda", STD, NO_CODE, NO_COUNTRY),
    w("1N4", "Nissan North America (Pkw)", "Nissan", STD, NO_CODE, NO_COUNTRY),
    w("1N6", "Nissan North America (Truck)", "Nissan", STD, NO_CODE, NO_COUNTRY),
    w("5BZ", "Nissan North America (Van)", "Nissan", STD, NO_CODE, NO_COUNTRY),
    w("4N2", "Nissan Quest, gebaut von Ford", "Nissan", STD, NO_CODE, NO_COUNTRY),
    w("5N1", "Nissan North America (SUV)", "Nissan|Infiniti", STD, NO_CODE, NO_COUNTRY),
    w("5N3", "Nissan North America (Infiniti SUV)", "Infiniti", STD, NO_CODE, NO_COUNTRY),
    w("3N1", "Nissan Mexicana", "Nissan", STD, NO_CODE, NO_COUNTRY),
    w("3N6", "Nissan Mexicana (Truck, Van)", "Nissan|Chevrolet", STD, NO_CODE, NO_COUNTRY),
    w("3N8", "Nissan Mexicana (SUV)", "Nissan", STD, NO_CODE, NO_COUNTRY),
    w("3PC", "Nissan Mexicana (Infiniti)", "Infiniti", STD, NO_CODE, NO_COUNTRY),
    w("4A3", "Mitsubishi Motors North America", "Mitsubishi", STD, NO_CODE, NO_COUNTRY),
    w("4A4", "Mitsubishi Motors North America (SUV)", "Mitsubishi", STD, NO_CODE, NO_COUNTRY),
    w("1Z7", "Mitsubishi Raider, gebaut von Chrysler", "Mitsubishi", STD, NO_CODE, NO_COUNTRY),
    w("4S3", "Subaru of Indiana", "Subaru", STD, NO_CODE, NO_COUNTRY),
    w("4S4", "Subaru of Indiana (SUV)", "Subaru", STD, NO_CODE, NO_COUNTRY),
    w("4S2", "Subaru-Isuzu Automotive (Isuzu)", "Isuzu", STD, NO_CODE, NO_COUNTRY),
    w("4NU", "Isuzu Ascender, gebaut von General Motors", "Isuzu", STD, NO_CODE, NO_COUNTRY),
    w("2S3", "CAMI Automotive (Suzuki)", "Suzuki", STD, NO_CODE, NO_COUNTRY),
    w("2S2", "CAMI Automotive (Suzuki Pkw)", "Suzuki", STD, NO_CODE, NO_COUNTRY),
    w("5Z6", "Suzuki Equator, gebaut von Nissan", "Suzuki", STD, NO_CODE, NO_COUNTRY),
    w("5NP", "Hyundai Motor Manufacturing Alabama", "Hyundai", STD, NO_CODE, NO_COUNTRY),
    w("5NM", "Hyundai Motor Manufacturing Alabama (SUV)", "Hyundai", STD, NO_CODE, NO_COUNTRY),
    w("5NT", "Hyundai Motor Manufacturing Alabama (Pick-up)", "Hyundai", STD, NO_CODE, NO_COUNTRY),
    w("7YA", "Hyundai Motor Group Metaplant America", "Hyundai|Kia", STD, NO_CODE, NO_COUNTRY),
    w("5XX", "Kia Motors Manufacturing Georgia", "Kia", STD, NO_CODE, NO_COUNTRY),
    w("5XY", "Kia Motors Manufacturing Georgia (SUV)", "Kia|Hyundai", STD, NO_CODE, NO_COUNTRY),
    w("3KP", "Kia Motors México", "Kia|Hyundai", STD, NO_CODE, NO_COUNTRY),
    w("3KM", "Kia México (SUV)", "Hyundai|Kia", STD, NO_CODE, NO_COUNTRY),
    w("5YJ", "Tesla", "Tesla", STD, TESLA, NO_COUNTRY),
    w("7SA", "Tesla", "Tesla", STD, TESLA, NO_COUNTRY),
    w("7G2", "Tesla (Cybertruck, Semi)", "Tesla", STD, TESLA, NO_COUNTRY),
    w("7PD", "Rivian Automotive", "Rivian", STD, NO_CODE, NO_COUNTRY),
    w("7FC", "Rivian Automotive (Pick-up)", "Rivian", STD, NO_CODE, NO_COUNTRY),
    w("50E", "Lucid Motors", "Lucid", STD, NO_CODE, NO_COUNTRY),
    w("7UU", "Lucid Motors (SUV)", "Lucid", STD, NO_CODE, NO_COUNTRY),
    w("1M8", "Motor Coach Industries", "MCI", STD, NO_CODE, NO_COUNTRY),
    // Heavy trucks: complete and incomplete vehicles.
    w("3AK", "Freightliner Trucks (México)", "Freightliner", STD, NO_CODE, NO_COUNTRY),
    w("4V4", "Volvo Trucks North America", "Volvo Trucks", STD, NO_CODE, NO_COUNTRY),
    w("4V5", "Volvo Trucks North America", "Volvo Trucks", STD, NO_CODE, NO_COUNTRY),
    w("1XK", "Kenworth", "Kenworth", STD, NO_CODE, NO_COUNTRY),
    w("1NK", "Kenworth", "Kenworth", STD, NO_CODE, NO_COUNTRY),
    w("2XK", "Kenworth (Kanada)", "Kenworth", STD, NO_CODE, NO_COUNTRY),
    w("2NK", "Kenworth (Kanada)", "Kenworth", STD, NO_CODE, NO_COUNTRY),
    w("1XP", "Peterbilt", "Peterbilt", STD, NO_CODE, NO_COUNTRY),
    w("1NP", "Peterbilt", "Peterbilt", STD, NO_CODE, NO_COUNTRY),
    w("2NP", "Peterbilt (Kanada)", "Peterbilt", STD, NO_CODE, NO_COUNTRY),
    w("1HT", "Navistar (International)", "International", STD, NO_CODE, NO_COUNTRY),
    w("1HS", "Navistar (International)", "International", STD, NO_CODE, NO_COUNTRY),
    w("3HS", "Navistar (International, México)", "International", STD, NO_CODE, NO_COUNTRY),
    w("1M1", "Mack Trucks", "Mack", STD, NO_CODE, NO_COUNTRY),
    w("1M2", "Mack Trucks", "Mack", STD, NO_CODE, NO_COUNTRY),

    // --- South America, Africa, Australia: other makers -----------------
    w("8A1", "Renault Argentina", "Renault", STD, NO_CODE, NO_COUNTRY),
    // 54 cars of the register of Pudahuel, Chile, all of them Renault.
    w("9FB", "Renault Colombia (SOFASA)", "Renault", STD, NO_CODE, NO_COUNTRY),
    w("6MM", "Mitsubishi Motors Australia", "Mitsubishi", UNK, NO_CODE, NO_COUNTRY),
];

// ISO 3780 sorts the second character in this order; ranges like "AA-AH"
// are meant along it.
const RANGE_ORDER: &str = "ABCDEFGHJKLMNPRSTUVWXYZ1234567890";

fn range_index(c: u8) -> i32 {
    if c == 0 {
        return -1;
    }
    RANGE_ORDER
        .bytes()
        .position(|x| x == c)
        .map_or(-1, |p| p as i32)
}

struct CountryRange {
    first: u8,
    from: u8,
    to: u8,
    name: Text,
}

const fn cr(first: char, from: char, to: char, de: &'static str, en: &'static str) -> CountryRange {
    CountryRange {
        first: first as u8,
        from: from as u8,
        to: to as u8,
        name: Text::new(de, en),
    }
}

#[rustfmt::skip]
static COUNTRIES: &[CountryRange] = &[
    cr('A', 'A', 'H', "Südafrika", "South Africa"),
    cr('A', 'J', 'N', "Elfenbeinküste", "Ivory Coast"),
    cr('C', 'L', 'R', "Tunesien", "Tunisia"),
    cr('D', 'A', 'E', "Ägypten", "Egypt"),
    cr('D', 'F', 'K', "Marokko", "Morocco"),
    cr('F', 'F', 'K', "Nigeria", "Nigeria"),
    cr('H', 'A', '0', "China", "China"),
    cr('J', 'A', '0', "Japan", "Japan"),
    cr('K', 'A', 'E', "Sri Lanka", "Sri Lanka"),
    cr('K', 'F', 'K', "Israel", "Israel"),
    cr('K', 'L', 'R', "Südkorea", "South Korea"),
    cr('K', 'S', '0', "Kasachstan", "Kazakhstan"),
    cr('L', 'A', '0', "China", "China"),
    cr('M', 'A', 'E', "Indien", "India"),
    cr('M', 'F', 'K', "Indonesien", "Indonesia"),
    cr('M', 'L', 'R', "Thailand", "Thailand"),
    cr('N', 'A', 'E', "Iran", "Iran"),
    cr('N', 'F', 'K', "Pakistan", "Pakistan"),
    cr('N', 'L', 'R', "Türkei", "Turkey"),
    cr('P', 'A', 'E', "Philippinen", "Philippines"),
    cr('P', 'F', 'K', "Singapur", "Singapore"),
    cr('P', 'L', 'R', "Malaysia", "Malaysia"),
    cr('R', 'A', 'E', "Vereinigte Arabische Emirate", "United Arab Emirates"),
    cr('R', 'F', 'K', "Taiwan", "Taiwan"),
    cr('R', 'L', 'R', "Vietnam", "Vietnam"),
    cr('R', 'S', '0', "Saudi-Arabien", "Saudi Arabia"),
    cr('S', 'A', 'M', "Vereinigtes Königreich", "United Kingdom"),
    cr('S', 'N', 'T', "Deutschland (ehemals DDR)", "Germany (former East Germany)"),
    cr('S', 'U', 'Z', "Polen", "Poland"),
    cr('S', '1', '4', "Lettland", "Latvia"),
    cr('T', 'A', 'H', "Schweiz", "Switzerland"),
    cr('T', 'J', 'P', "Tschechien", "Czech Republic"),
    cr('T', 'R', 'V', "Ungarn", "Hungary"),
    cr('T', 'W', '1', "Portugal", "Portugal"),
    cr('U', 'H', 'M', "Dänemark", "Denmark"),
    cr('U', 'N', 'T', "Irland", "Ireland"),
    cr('U', 'U', 'X', "Rumänien", "Romania"),
    cr('U', '5', '7', "Slowakei", "Slovakia"),
    cr('V', 'A', 'E', "Österreich", "Austria"),
    cr('V', 'F', 'R', "Frankreich", "France"),
    cr('V', 'S', 'W', "Spanien", "Spain"),
    cr('V', 'X', '2', "Frankreich oder Serbien", "France or Serbia"),
    cr('V', '3', '5', "Kroatien", "Croatia"),
    cr('V', '6', '0', "Estland", "Estonia"),
    cr('W', 'A', '0', "Deutschland", "Germany"),
    cr('X', 'A', 'E', "Bulgarien", "Bulgaria"),
    cr('X', 'F', 'K', "Griechenland", "Greece"),
    cr('X', 'L', 'R', "Niederlande", "Netherlands"),
    cr('X', 'S', 'W', "Russland", "Russia"),
    cr('X', 'X', '2', "Luxemburg", "Luxembourg"),
    cr('X', '3', '0', "Russland", "Russia"),
    cr('Y', 'A', 'E', "Belgien", "Belgium"),
    cr('Y', 'F', 'K', "Finnland", "Finland"),
    cr('Y', 'S', 'W', "Schweden", "Sweden"),
    cr('Y', 'X', '2', "Norwegen", "Norway"),
    cr('Y', '3', '5', "Belarus", "Belarus"),
    cr('Y', '6', '0', "Ukraine", "Ukraine"),
    cr('Z', 'A', 'R', "Italien", "Italy"),
    cr('Z', 'X', '2', "Slowenien", "Slovenia"),
    cr('Z', '3', '5', "Litauen", "Lithuania"),
    cr('Z', '6', '0', "Russland", "Russia"),
    cr('1', 'A', '0', "USA", "USA"),
    cr('2', 'A', '0', "Kanada", "Canada"),
    cr('3', 'A', 'W', "Mexiko", "Mexico"),
    cr('3', 'X', '7', "Costa Rica", "Costa Rica"),
    cr('4', 'A', '0', "USA", "USA"),
    cr('5', 'A', '0', "USA", "USA"),
    cr('6', 'A', 'W', "Australien", "Australia"),
    cr('7', 'A', 'E', "Neuseeland", "New Zealand"),
    cr('7', 'F', '0', "USA", "USA"),
    cr('8', 'A', 'E', "Argentinien", "Argentina"),
    cr('8', 'F', 'K', "Chile", "Chile"),
    cr('8', 'L', 'R', "Ecuador", "Ecuador"),
    cr('8', 'S', 'W', "Peru", "Peru"),
    cr('8', 'X', '2', "Venezuela", "Venezuela"),
    cr('9', 'A', 'E', "Brasilien", "Brazil"),
    cr('9', 'F', 'J', "Kolumbien", "Colombia"),
    cr('9', 'S', 'V', "Uruguay", "Uruguay"),
    cr('9', '3', '9', "Brasilien", "Brazil"),
];

// Values of the characters for the check digit (49 CFR 565.15).
fn transliterate(c: u8) -> i32 {
    match c {
        b'0'..=b'9' => i32::from(c - b'0'),
        b'A' | b'J' => 1,
        b'B' | b'K' | b'S' => 2,
        b'C' | b'L' | b'T' => 3,
        b'D' | b'M' | b'U' => 4,
        b'E' | b'N' | b'V' => 5,
        b'F' | b'W' => 6,
        b'G' | b'P' | b'X' => 7,
        b'H' | b'Y' => 8,
        b'R' | b'Z' => 9,
        _ => -1, // I, O, Q and everything else
    }
}

const WEIGHTS: [i32; 17] = [8, 7, 6, 5, 4, 3, 2, 10, 0, 9, 8, 7, 6, 5, 4, 3, 2];

/// The calendar year of the system clock (UTC).
/// The current year from the system clock (UTC).
pub fn system_year() -> i32 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2)) as i32
}

fn split_brands(list: &str) -> Vec<String> {
    list.split('|')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

/// Bytes `start..start + len` of `text` as a string (shorter at the end).
fn substr(text: &str, start: usize, len: usize) -> String {
    let b = text.as_bytes();
    if start >= b.len() {
        return String::new();
    }
    let end = start.saturating_add(len).min(b.len());
    String::from_utf8_lossy(&b[start..end]).into_owned()
}

// The codes that only the Wikibooks WMI list backs (data/wmi/wmi.csv,
// CC BY-SA 4.0), written by tools/gen_wmi.py.
#[rustfmt::skip]
static WMI_CC_BY_SA: &[WmiEntry] = &include!("generated/wmi_cc_by_sa.rs");

/// The whole WMI table, both parts, for statistics and tests.
pub fn wmi_table() -> Vec<&'static WmiEntry> {
    WMI.iter().chain(WMI_CC_BY_SA).collect()
}

/// Looks up the WMI table: three characters first, then the two character
/// prefix entries. `None` if unknown.
pub fn find_wmi(vin_or_wmi: &str) -> Option<&'static WmiEntry> {
    let text = vin_or_wmi.as_bytes();
    if text.len() < 2 {
        return None;
    }
    let mut key = [0u8; 3];
    for (k, t) in key.iter_mut().zip(text) {
        *k = t.to_ascii_uppercase();
    }
    let mut prefix = None;
    for e in WMI.iter().chain(WMI_CC_BY_SA) {
        let wmi = e.wmi.as_bytes();
        if wmi.len() == 3 && key[2] != 0 && wmi == key {
            return Some(e);
        }
        if wmi.len() == 2 && wmi == &key[..2] {
            prefix = Some(e);
        }
    }
    prefix
}

/// Country from the first two characters (ISO 3780 ranges).
pub fn vin_country(vin: &str) -> String {
    let b = vin.as_bytes();
    if b.len() < 2 {
        return String::new();
    }
    let first = b[0].to_ascii_uppercase();
    let second = range_index(b[1].to_ascii_uppercase());
    if second < 0 {
        return String::new();
    }
    for r in COUNTRIES {
        if r.first != first {
            continue;
        }
        if second >= range_index(r.from) && second <= range_index(r.to) {
            return r.name.get().to_string();
        }
    }
    l("nicht zugeordnet", "not assigned").to_string()
}

/// Continent from the first character.
pub fn vin_region(vin: &str) -> String {
    let b = vin.as_bytes();
    if b.is_empty() {
        return String::new();
    }
    let c = b[0].to_ascii_uppercase();
    let text = match c {
        b'A'..=b'H' => l("Afrika", "Africa"),
        b'J'..=b'R' => l("Asien", "Asia"),
        b'S'..=b'Z' => l("Europa", "Europe"),
        b'1'..=b'5' => l("Nordamerika", "North America"),
        b'6' => l("Ozeanien", "Oceania"),
        b'7' => {
            // 7A to 7E is New Zealand, the rest of the range went to the USA.
            let s = b.get(1).map_or(0, u8::to_ascii_uppercase);
            if (b'A'..=b'E').contains(&s) {
                l("Ozeanien", "Oceania")
            } else {
                l("Nordamerika", "North America")
            }
        }
        b'8' | b'9' => l("Südamerika", "South America"),
        _ => l("unbekannt", "unknown"),
    };
    text.to_string()
}

/// Model year for a position 10 code: 1980-2009 or the same year 30 later.
/// Returns 0 for characters that are no year code (0, I, O, Q, U, Z).
pub fn vin_base_year(code: char) -> i32 {
    const CODES: &str = "ABCDEFGHJKLMNPRSTVWXY123456789";
    if code == '\0' {
        return 0;
    }
    CODES.find(code).map_or(0, |p| 1980 + p as i32)
}

/// Calculated check digit after the North American rule ('0'-'9' or 'X'),
/// '\0' if the text is not 17 valid characters.
pub fn vin_check_digit(vin: &str) -> char {
    let b = vin.as_bytes();
    if b.len() != 17 {
        return '\0';
    }
    let mut sum = 0;
    for (c, weight) in b.iter().zip(WEIGHTS) {
        let v = transliterate(c.to_ascii_uppercase());
        if v < 0 {
            return '\0';
        }
        sum += v * weight;
    }
    let rest = sum % 11;
    if rest == 10 {
        'X'
    } else {
        char::from(b'0' + rest as u8)
    }
}

/// Maker codes that stand for motorcycles only.
const MOTORCYCLE_MAKERS: &[&str] = &[
    "1HD", "5HD", "1HF", "JH2", "MLH", "RLH", "VTT", "JS1", "JYA", "LPR", "MH3", "RKR", "JKA",
    "JKB", "ML5", "MH4", "VBK", "MD2", "ZDM", "ML0", "SMT", "WB1", "WB3", "WB4", "ZKH", "ME3",
    "X8J", "ZD4", "ZGU", "KM4",
];

/// Maker codes of heavy trucks, buses and chassis.
const HEAVY_MAKERS: &[&str] = &[
    "1FU", "1FV", "3AK", "3AL", "4UZ", "4V4", "4V5", "1XK", "1NK", "2XK", "2NK", "1XP", "1NP",
    "2NP", "1HT", "1HS", "3HS", "1M1", "1M2", "1F6", "3FN", "3FR", "4KB", "4KL", "54D", "JAL",
    "1HA", "W1X", "W2X", "W1H", "WD6", "1MB", "2FU", "2FV", "2FW", "2FZ", "480", "49H", "3F6",
    "2WK", "2WL", "2WM", "5CJ", "5CK", "5KJ", "5KK", "3BH", "3BJ",
];

/// Codes of makers of which the catalog knows few models: the registers of
/// Spain and the NHTSA complaints name others under them (Silence S01, Livan
/// X3 Pro, buses of Yutong, the MV-1). Of Buick only the Century is there for
/// 1982 to 1990. Of the plants of Khazar and Saipa in Iran and of the one in
/// Ukraine behind Y9C no source names all the models. Of Polaris there is only
/// the Slingshot, but the codes are on quads and motorcycles.
#[rustfmt::skip]
const FEW_MODELS_KNOWN: &[&str] =
    &["UCY", "LLV", "LZY", "57W", "1G4", "2G4", "5GA", "NVA", "NAS", "Y9C", "4XA", "5VP", "3NS", "3BP"];

/// Does this maker code stand for motorcycles only?
pub(crate) fn is_motorcycle_maker(wmi: &str) -> bool {
    MOTORCYCLE_MAKERS.contains(&wmi)
}

/// Whether the only model the catalog has for a year may be taken for the
/// car. Not so for motorcycles and trucks: their makers built many more
/// models than the catalog holds.
pub(crate) fn only_model_counts(wmi: &str) -> bool {
    !is_motorcycle_maker(wmi) && !HEAVY_MAKERS.contains(&wmi) && !FEW_MODELS_KNOWN.contains(&wmi)
}

/// Codes with a 9 at position 3 belong to many small makers, positions 12 to
/// 14 say which (vPIC lists these as VF9795 and LA9LC0).
const SMALL_MAKERS: &[(&str, &str)] = &[("VF9", "795"), ("LA9", "LC0")];

/// Subaru's electric cars from Toyota's plant share the WMI JTM with Toyota;
/// positions 4 to 8 tell them apart (NHTSA vPIC, 2026-12-22): Solterra,
/// Uncharted and Trailseeker.
const SUBARU_JTM: &[&str] = &["ABABA", "BDAFC", "BEAGC", "AAAAE", "BGAHC"];

/// Brands that share a WMI in North America, told apart by position 4 or by 4
/// and 5: (WMI, brand, what the position reads). From the makes owners name in
/// the NHTSA complaints (at least 18 reports, 98.5 % of them the same make);
/// each row checked with vPIC DecodeVinValues on 2026-12-22 (both public
/// domain). What is not listed stays open.
#[rustfmt::skip]
static BRAND_BY_POSITION_4: &[(&str, &str, &str)] = &[
    ("1C3", "Chrysler", "AN B CC E L X"),
    ("1C3", "Dodge", "CD"),
    ("1C4", "Chrysler", "GH GP GT"),
    ("1C4", "Dodge", "RD SD"),
    ("1C4", "Jeep", "A B H J N P RJ SJ"),
    ("1C6", "Jeep", "H J"),
    ("1C6", "Ram", "RR S"),
    ("2C3", "Chrysler", "A CA CC CK HC HD HE J K L"),
    ("2C3", "Dodge", "CD"),
    ("2C4", "Chrysler", "G RC"),
    ("2C4", "Dodge", "RD"),
    ("2C4", "Volkswagen", "RV"),
    ("3C3", "Chrysler", "A E J"),
    ("3C3", "Fiat", "C"),
    ("3C4", "Chrysler", "F"),
    ("3C4", "Dodge", "PD"),
    ("3C4", "Fiat", "PF"),
    ("3C4", "Jeep", "N R"),
    ("3KM", "Hyundai", "J"),
    ("3KP", "Hyundai", "C"),
    ("3N6", "Chevrolet", "3"),
    ("3N6", "Nissan", "C"),
    ("5N1", "Infiniti", "AL CL DL"),
    ("5N1", "Nissan", "AA AN AR AT AZ B CR DR E"),
    ("5NM", "Genesis", "M"),
    ("5XY", "Hyundai", "Z"),
    ("7YA", "Hyundai", "K M"),
    ("JC1", "Fiat", "N"),
    ("JF1", "Scion|Toyota", "ZN"),
    ("JN1", "Infiniti", "AJ AV BV BY CV DV EV F"),
    ("JN8", "Infiniti", "CS"),
    ("KL1", "Chevrolet", "T"),
    ("KMH", "Genesis", "G3 G5"),
    ("KMH", "Hyundai|Genesis", "GN"),
    ("KNM", "Nissan", "AT"),
    ("LRB", "Buick", "A F"),
    ("TMA", "Kia", "EH"),
    ("U5Y", "Hyundai", "ZT ZU"),
    ("W06", "Cadillac", "V"),
    ("W08", "Saturn", "A"),
    ("ZAC", "Dodge", "ND P"),
    ("ZAC", "Jeep", "C NJ"),
    ("ZFB", "Fiat", "C"),
    ("ZFB", "Ram", "E"),
];

/// Fords built outside North America carry the model year at position 11 when
/// positions 5 and 6 are XX or, with the Falcon and its relatives, 4 to 6 are
/// AAA. Not so the Transit Connect III (SK); the Transit Courier II (NB, NC)
/// does it without XX. Counted in the open vehicle registers of New Zealand,
/// Finland and Ukraine.
fn ford_year_at_11(vin: &str) -> bool {
    let at =
        |from: usize, codes: &[&str]| vin.get(from..from + 2).is_some_and(|c| codes.contains(&c));
    match vin.get(..3) {
        Some("WF0") => (at(4, &["XX"]) && !at(6, &["SK"])) || at(4, &["NB", "NC"]),
        Some(
            "MPB" | "MAJ" | "6FP" | "MNA" | "MNB" | "MNC" | "7A5" | "JC0" | "JC6" | "AFA" | "SFA"
            | "VS6" | "X9F" | "Z6F",
        ) => at(4, &["XX"]) || vin.get(3..6) == Some("AAA"),
        _ => false,
    }
}

/// What position 10 says, where the maker code alone does not settle it.
#[derive(Clone, Copy, PartialEq)]
enum Year {
    /// Always the model year, within these years.
    In(i32, i32),
    /// Always the model year. The maker code stands for cars for North America
    /// as well, so that the check digit and position 7 do count.
    Always,
    /// Only a letter is the model year, a digit is not.
    Letter,
    /// The model year if the model was built then, otherwise something else.
    IfBuilt(i32, i32),
    /// Mostly the model year, but not always.
    Guess(i32, i32),
    /// No model year.
    Never,
}
use Year::{Always, Guess, IfBuilt, In, Letter, Never};

/// One rule per maker for the model year, the first line that fits counts.
/// The beginnings are written as in `data/vin/models.csv`. A check digit that
/// fits says nothing here: one in eleven does by chance. Counted in the open
/// vehicle registers of Finland (Traficom) and New Zealand (NZTA Waka Kotahi),
/// both CC BY 4.0, and in the NHTSA complaints.
#[rustfmt::skip]
const YEAR_RULES: &[(&str, Year)] = &[
    // Opel, Mercedes-Benz, BMW, Mini.
    ("W0L0000", In(1980, 1999)),
    ("W0L", In(1980, 2018)),
    ("VSX", In(1980, 1999)),
    ("VXEYC", Never),
    ("W0V VXK VXE", In(2017, 2099)),
    ("W1K W1L W1N W1V", In(2018, 2099)),
    ("HES", In(2020, 2099)),
    ("WMW", In(2001, 2099)),
    ("WBY", In(2013, 2099)),
    // The EQ models of smart have the steering at position 10.
    ("W1A", Never),
    // Hyundai and Kia.
    ("TMA", In(2008, 2099)),
    ("U5Y U6Y", In(2006, 2099)),
    // The plant in Mexico opened in 2016.
    ("3KP", In(2016, 2099)),
    // Plants in North America keep a digit at position 7 in cars for other
    // markets after 2010. The NHTSA complaints have one of 40,845 cars with
    // these codes from before 2001 (Volkswagen: none of 2,598 from before
    // 1998), so a letter at position 10 is the later year.
    (
        "19X 1HGC[PRSTVY] 1HGRW 2HGF[ABCEG] 2HKR[MSW] 2HKYF 3CZR 5FNY 5FPYK 5J6 5KB",
        In(2001, 2099),
    ),
    ("3VV", In(2001, 2099)),
    ("3VW???9M 3VW???1C", In(1998, 2099)),
    ("3VW???16", In(2010, 2099)),
    // Pickups and Corsas from Mexico, counted in Pudahuel, Chile.
    ("3N6?D2", In(1993, 2022)),
    ("3N6?D3", In(2014, 2099)),
    ("3G1S", In(1994, 2099)),
    // Bogdan in Ukraine: 42,000 cars in the register, none before 2000.
    ("Y6L", In(2000, 2099)),
    // Indian motorcycles since the brand belongs to Polaris.
    ("56K", In(2013, 2099)),
    // Honda. The HR-V from Mexico for Europe has a 0 as check digit. Until
    // about 1998 cars for Europe have a 0 at position 10. Numbers from Japan
    // reach back to 1990 because those for the USA already had the year: L to
    // V then stand for two years and the model decides.
    ("3HGRU???0", In(2015, 2099)),
    ("JHM", In(1990, 2099)),
    ("JHL", In(1997, 2099)),
    ("SHH", In(1997, 2099)),
    ("SHS", In(2000, 2099)),
    ("3HG MRH", In(1998, 2099)),
    ("NLA", In(2005, 2099)),
    ("LUC LVH", In(2004, 2099)),
    ("LHG", In(2002, 2099)),
    // Chevrolet from Korea, Cadillac BLS.
    ("KL1 KL3 MMU MMM", In(2003, 2099)),
    ("YSC", In(2005, 2012)),
    // Jeep Renegade for Europe: always a 0 at position 7.
    ("1C4BU", In(2014, 2099)),
    ("ZAC ZFB", Guess(2010, 2099)),
    // The factories of Stellantis that started late: Compass, Ypsilon.
    ("VYE", In(2020, 2099)),
    ("VYC", Guess(2020, 2099)),
    // Mazda.
    ("JM1 JM3", Always),
    ("3MZ 3MV JM6", Letter),
    ("JM7", In(1995, 2099)),
    ("JMZ", IfBuilt(2001, 2009)),
    ("JM0", IfBuilt(2001, 2099)),
    ("3MD JM4 YCM MM0 MP2", Never),
    // Toyota and Lexus: a 0 outside North America, letters of its own in vans.
    ("YAR", Never),
    ("JT", Always),
    // Fiat, Alfa Romeo, Lancia: none behind a type number of three digits.
    ("ZFA250???[RSTVWXY]", In(2024, 2099)),
    ("ZFA### ZAR### ZLA### ZFANF6 JC0NF", Never),
    ("ZARNA ZFACF1", Guess(2010, 2099)),
    ("ZFA ZAR ZLA ZAS ZAA VXF", In(2010, 2099)),
    // Mitsubishi. The Eclipse Cross plug-in for Europe nearly always has an M.
    ("JMB??GL3", Never),
    ("JMB JMF XMC XMD", In(1995, 2099)),
    ("MMA MMB MMC", In(1995, 2099)),
    ("JA3 JA4", Always),
    // Subaru: none in the old series, but the electric cars use their letters
    // again. None in the cars Daihatsu, Suzuki and Toyota built.
    ("JF1AABAA JF1ADDFC JF1AGDHC JF1BABAE JF1BBBBE JF1BCBBE", In(2022, 2099)),
    ("JF1A JF1B[CFJ] JF1K JF2A JF2K JF1CX JF2CX", Never),
    ("JDAM3[01]0F TSMNH JTDK[CJ]3C3", Never),
    ("JF1 JF2", In(1995, 2099)),
    // Porsche: the Cayenne was the first with this code.
    ("WP1", In(2002, 2099)),
    // Isuzu trucks outside North America; those for the USA have a digit at
    // position 5.
    ("JAAN JAL@@", Never),
    // Tesla from China, Germany and England.
    ("LRW XP7 SFZ", In(2008, 2099)),
    // Suzuki for North America, elsewhere a 0.
    ("JS2 JS3", Always),
    // Rover and MG: other letters until 1998.
    ("SAR", In(1998, 2005)),
    ("SAX", Never),
    // Jaguar with the old layout has none, Land Rover had letters of its own
    // until 1995.
    ("SAJJ SAJDD SAJDK SALLH", Never),
    ("SALLD??[PRST]", In(2006, 2016)),
    ("SALLD", In(1996, 2007)),
    ("SALLJ SALLP", In(1996, 2002)),
    ("SALL", In(1996, 2017)),
    ("SALP", In(1995, 2002)),
    // The Volvo plant in South Carolina started in 2018. Its cars for Europe
    // have a digit at position 7.
    ("7JR 7JD", In(2018, 2099)),
];

/// Cars that carry a 0 at position 9 where a check digit is mandatory, because
/// they were built for Europe.
const NO_CHECK_DIGIT: &str = "3HGRU???0 LUC?????0 1C4BU 3MZ??????# 3MV??????# 3MD";

/// Does a VIN start with one of these patterns?
fn is_one_of(vin: &str, patterns: &str) -> bool {
    patterns
        .split(' ')
        .any(|p| crate::vin_models::starts_with(vin, p).is_some())
}

fn no_model_year() -> String {
    l(
        "Stelle 10 enthält kein Baujahr. In Europa ist das erlaubt, das Baujahr steht \
         dann nur im Fahrzeugschein.",
        "Position 10 holds no model year. That is allowed in Europe, the year is \
         then only in the registration papers.",
    )
    .to_string()
}

/// Looks the model up and takes its brand where the maker code stands for
/// several, or for another one: a Fiat Freemont has the code of Dodge.
fn name_brand(info: &mut VinInfo) -> crate::vin_models::Found {
    let found = crate::vin_models::find(info);
    if found.years_off > crate::vin_models::TOLERANCE {
        return found;
    }
    if let [first, rest @ ..] = found.models.as_slice() {
        if rest.iter().any(|g| g.brand != first.brand) {
            // The same car under two names: a Toyota Verso-S, a Subaru Trezia.
            info.brand.clear();
            info.brand_candidates.clear();
            for g in &found.models {
                if !info.brand_candidates.iter().any(|b| b == g.brand) {
                    info.brand_candidates.push(g.brand.to_string());
                }
            }
        } else if first.brand != info.brand {
            info.brand = first.brand.to_string();
            info.brand_candidates = vec![info.brand.clone()];
        }
    }
    found
}

/// A frame number whose code the table has.
fn decode_frame(code: String, serial: String) -> VinInfo {
    let series = frames::series(&code);
    let mut brands: Vec<String> = Vec::new();
    for brand in series.iter().flat_map(|s| s.brand.split('|')) {
        if !brands.iter().any(|b| b == brand) {
            brands.push(brand.to_string());
        }
    }
    let names: Vec<String> = series.iter().map(frames::Series::name).collect();
    VinInfo {
        valid: true,
        frame: true,
        vin: format!("{code}-{serial}"),
        manufacturer: brands.join(" / "),
        brand: if brands.len() == 1 {
            brands[0].clone()
        } else {
            String::new()
        },
        brand_candidates: brands,
        country: vin_country("JA"),
        region: vin_region("JA"),
        notes: vec![
            l(
                "Rahmennummer eines Autos für Japan. Der Teil vor dem Strich nennt das Modell: %1. \
                 Ein Baujahr steht nicht darin.",
                "Frame number of a car built for Japan. The part before the dash names the model: %1. \
                 It holds no model year.",
            )
            .replace("%1", &names.join(", ")),
        ],
        model_code: code,
        serial,
        ..VinInfo::default()
    }
}

/// Decodes a VIN. `current_year` limits the model year guess (a car cannot be
/// newer than next year's model); 0 takes the system clock.
pub fn decode_vin(input: &str, current_year: i32) -> VinInfo {
    let mut info = VinInfo::default();
    let current_year = if current_year <= 0 {
        system_year()
    } else {
        current_year
    };

    // Normalise: upper case, drop the separators people type or copy along.
    let mut bad_chars = false;
    let mut ioq = false;
    let mut normalised = String::new();
    for raw in input.chars() {
        let c = raw.to_ascii_uppercase();
        if matches!(c, ' ' | '-' | '.' | '\t' | '*' | '\r' | '\n') {
            continue;
        }
        if matches!(c, 'I' | 'O' | 'Q') {
            ioq = true;
        } else if !c.is_ascii_alphanumeric() {
            bad_chars = true;
        }
        normalised.push(c);
    }
    info.vin = normalised;
    // A Porsche with the letter O instead of the zero, as in many papers.
    if info.vin.starts_with("WPO") {
        info.vin.replace_range(2..3, "0");
        ioq = info.vin.contains(['I', 'O', 'Q']);
    }
    let v = info.vin.clone();
    let vb = v.as_bytes();

    if v.len() != 17
        && let Some((code, serial)) = frames::split(input)
    {
        return decode_frame(code, serial);
    }
    if v.is_empty() {
        info.problems
            .push(l("Keine Fahrgestellnummer angegeben.", "No VIN given.").to_string());
        return info;
    }
    if v.len() != 17 {
        let text = if v.len() < 17 {
            l(
                "Zu kurz: eine Fahrgestellnummer hat 17 Zeichen. Autos vor 1981 hatten oft kürzere Nummern, \
                 die sich nicht nach dieser Norm deuten lassen.",
                "Too short: a VIN has 17 characters. Cars built before 1981 often had shorter numbers \
                 that cannot be decoded after this standard.",
            )
        } else {
            l(
                "Zu lang: eine Fahrgestellnummer hat 17 Zeichen.",
                "Too long: a VIN has 17 characters.",
            )
        };
        info.problems.push(text.to_string());
    }
    if ioq {
        info.problems.push(
            l(
                "Enthält I, O oder Q. Diese Buchstaben kommen in Fahrgestellnummern nicht vor, \
                 gemeint ist wohl 1 oder 0.",
                "Contains I, O or Q. These letters never appear in a VIN, \
                 probably 1 or 0 is meant.",
            )
            .to_string(),
        );
    }
    if bad_chars {
        info.problems.push(
            l(
                "Enthält Zeichen, die keine Buchstaben oder Ziffern sind.",
                "Contains characters that are neither letters nor digits.",
            )
            .to_string(),
        );
    }
    info.valid = v.len() == 17 && !ioq && !bad_chars;

    // Manufacturer and origin work with the first three characters alone.
    if v.len() >= 3 {
        info.wmi = substr(&v, 0, 3);
    }
    info.country = vin_country(&v);
    info.region = vin_region(&v);
    let first = vb[0];
    let second = vb.get(1).copied().unwrap_or(0);
    let chinese = first == b'L' || first == b'H';
    info.north_america = (b'1'..=b'5').contains(&first)
        || (first == b'7' && range_index(second) >= range_index(b'F'));

    let another_small_maker = v.len() == 17
        && SMALL_MAKERS
            .iter()
            .any(|(wmi, code)| v.starts_with(wmi) && substr(&v, 11, 3) != *code);
    let wmi = if v.len() >= 2 && !another_small_maker {
        find_wmi(&v)
    } else {
        None
    };
    if let Some(wmi) = wmi {
        info.manufacturer = wmi.manufacturer.to_string();
        info.brand_candidates = split_brands(wmi.brands);
        if info.brand_candidates.len() == 1 {
            info.brand = info.brand_candidates[0].clone();
        }
        if !wmi.country.de.is_empty() {
            info.country = wmi.country.get().to_string();
        }
    } else if v.len() >= 3 {
        info.notes.push(
            l(
                "Der Hersteller ist in der Tabelle nicht verzeichnet.",
                "The manufacturer is not in the table.",
            )
            .to_string(),
        );
    }

    if v.len() != 17 {
        return info;
    }

    let ford_europe = ford_year_at_11(&v);
    // Ford's plant in Turkey: in the Transit and the trucks neither position
    // 10 nor 11 is the year reliably. Only the Transit Connect for North
    // America (E or S and a digit at 5 and 6) follows the US layout.
    let ford_otosan = info.wmi == "NM0" && !(matches!(vb[4], b'E' | b'S') && is_digit(vb[5]));
    let year_rule = YEAR_RULES
        .iter()
        .find(|(starts, _)| is_one_of(&v, starts))
        .map(|&(_, rule)| rule);
    // Here the check digit decides nothing: the number is a European one, or
    // the maker code alone settles the year.
    // "ZZZ" fills the places that only a number for North America uses.
    let european = &vb[3..6] == b"ZZZ"
        || ford_europe
        || ford_otosan
        || year_rule.is_some_and(|r| r != Always)
        || wmi.is_some_and(|w| w.year_rule == NO_YEAR)
        || wmi.is_some_and(|w| w.code_rule == MB) && vb[3..6].iter().all(|&c| is_digit(c));

    // Check digit. Mandatory in North America and China, optional elsewhere.
    info.check_digit = char::from(vb[8]);
    info.expected_check_digit = vin_check_digit(&v);
    info.check_digit_ok =
        info.expected_check_digit != '\0' && info.check_digit == info.expected_check_digit;
    info.check_digit_applies = (info.north_america || chinese) && !is_one_of(&v, NO_CHECK_DIGIT);
    if info.check_digit_applies && !info.check_digit_ok && info.valid {
        info.problems.push(
            l(
                "Die Prüfziffer an Stelle 9 stimmt nicht. Wahrscheinlich ist ein Zeichen \
                 falsch abgeschrieben.",
                "The check digit at position 9 does not match. Probably a character \
                 was copied wrongly.",
            )
            .to_string(),
        );
    } else if !info.check_digit_applies && info.valid && !(european && info.check_digit_ok) {
        if info.check_digit_ok {
            info.notes.push(
                l(
                    "Die Prüfziffer an Stelle 9 stimmt. Das spricht für ein Fahrzeug, das für \
                     Nordamerika gebaut wurde.",
                    "The check digit at position 9 matches. That suggests a vehicle built \
                     for North America.",
                )
                .to_string(),
            );
        } else {
            info.notes.push(
                l(
                    "Die Prüfziffer passt nicht, ist bei Fahrzeugen für Europa aber nicht \
                     vorgeschrieben. Das ist kein Fehler.",
                    "The check digit does not match, but it is not required for vehicles \
                     built for Europe. That is not an error.",
                )
                .to_string(),
            );
        }
    }
    // A matching check digit outside North America mostly means a car built
    // to US rules, including the position 7 rule below. But one in eleven
    // European numbers matches by chance.
    let us_rules = info.north_america || (!chinese && info.check_digit_ok && !european);

    info.plant = char::from(vb[if ford_europe { 6 } else { 10 }]);
    info.serial = substr(&v, 11, usize::MAX);

    if info.wmi == "JTM" && SUBARU_JTM.contains(&substr(&v, 3, 5).as_str()) {
        info.manufacturer = "Subaru, gebaut von Toyota".to_string();
        info.brand = "Subaru".to_string();
        info.brand_candidates = vec![info.brand.clone()];
    }

    // Kia builds Hyundais in Slovakia and Hyundai builds the Venga.
    if us_rules || matches!(info.wmi.as_str(), "TMA" | "U5Y" | "ZAC") {
        let hit = BRAND_BY_POSITION_4.iter().find(|(w, _, reads)| {
            info.wmi == *w && reads.split(' ').any(|r| v[3..].starts_with(r))
        });
        if let Some((_, brands, _)) = hit {
            info.brand_candidates = split_brands(brands);
            info.brand = match info.brand_candidates.as_slice() {
                [one] => one.clone(),
                _ => String::new(),
            };
        }
    }

    // Maker specific model codes.
    if let Some(wmi) = wmi {
        match wmi.code_rule {
            VinModelCodeRule::Vag78 | VinModelCodeRule::Porsche78 => {
                if substr(&v, 6, 2) != "ZZ" {
                    info.model_code = substr(&v, 6, 2);
                }
            }
            VinModelCodeRule::Tesla4 => info.model_code = substr(&v, 3, 1),
            VinModelCodeRule::LandRover4 => {
                if vb[3] != b'L' {
                    info.model_code = substr(&v, 3, 1);
                }
            }
            VinModelCodeRule::Mercedes456 => {
                // European layout: three digits of the model series. North
                // American VINs use letter codes there, which we leave alone.
                if is_digit(vb[3]) && is_digit(vb[4]) && is_digit(vb[5]) {
                    info.model_code = substr(&v, 3, 3);
                }
            }
            VinModelCodeRule::None => {}
        }
        if !info.model_code.is_empty() {
            info.model_code_rule = wmi.code_rule;
        }
    }

    // Model year from position 10.
    info.year_code = char::from(vb[if ford_europe { 10 } else { 9 }]);
    let mut rule = match wmi {
        Some(w) => w.year_rule,
        None if info.north_america || chinese => STD,
        None => UNK,
    };
    let position_7 = us_rules
        // The US rule for position 7 (a letter from model year 2010) covers
        // cars and light trucks only (49 CFR 565.15). Motorcycles and heavy
        // vehicles keep a digit or a letter there in both cycles.
        && !is_motorcycle_maker(&info.wmi)
        // Piaggio builds small vans under the code of its scooters.
        && info.wmi != "ZAP"
        && !HEAVY_MAKERS.contains(&info.wmi.as_str())
        && !matches!(year_rule, Some(In(..) | Guess(..)))
        // A digit there with a maker code that is not known: mostly trailers
        // and motorhomes (2,019 of 2,277 in the NHTSA complaints are from the
        // second cycle). Both years stay open.
        && !(info.north_america
            && is_digit(vb[6])
            && wmi.is_none_or(|w| w.year_rule == UNK));
    match year_rule {
        Some(Always | In(..) | IfBuilt(..) | Letter) => rule = STD,
        Some(Guess(..)) => rule = UNK,
        Some(Never) => rule = NO_YEAR,
        None => {}
    }
    let sure = rule == STD || info.north_america || chinese || ford_europe;
    if us_rules || chinese || ford_europe {
        rule = if year_rule == Some(Never) {
            NO_YEAR
        } else {
            STD
        };
    }
    if wmi.is_some_and(|w| w.code_rule == MB) && !info.model_code.is_empty() && !us_rules {
        // Mercedes-Benz writes no model year into European VINs.
        rule = NO_YEAR;
    }

    let max_year = current_year + 1;
    let (from, to) = match year_rule {
        Some(In(from, to) | IfBuilt(from, to) | Guess(from, to)) => (from, to.min(max_year)),
        _ => (0, max_year),
    };
    let possible = |year: &i32| (from..=to).contains(year);
    // Until about 2009 Peugeot and Citroën wrote a fixed digit per model there.
    let letters_only = year_rule == Some(Letter) || matches!(info.wmi.as_str(), "VF3" | "VF7");
    let base = match vin_base_year(info.year_code) {
        _ if letters_only && is_digit(vb[9]) || ford_otosan => 0,
        // A letter for years that have not come yet is not read as an old one.
        base if !possible(&base) && !possible(&(base + 30)) => 0,
        base => base,
    };
    if rule == NO_YEAR {
        name_brand(&mut info);
        info.notes.push(
            l(
                "Dieser Hersteller schreibt bei Fahrzeugen für Europa kein Baujahr in die \
                 Fahrgestellnummer. Es steht im Fahrzeugschein.",
                "This manufacturer writes no model year into VINs for Europe. It is in \
                 the registration papers.",
            )
            .to_string(),
        );
        return info;
    }
    if base == 0 {
        name_brand(&mut info);
        info.notes.push(no_model_year());
        return info;
    }

    if position_7 {
        // US rule since model year 2010: a letter at position 7 marks the
        // second cycle (2010-2039), a digit the first one (1980-2009). Some
        // makers wrote letters there before 2010 too, and Tesla (founded
        // 2003) wrote a digit into the Roadster of 2010.
        let tesla = wmi.is_some_and(|w| w.code_rule == TESLA);
        let second_cycle = (!is_digit(vb[6]) && base + 30 <= max_year) || (tesla && base < 2008);
        info.model_years
            .push(if second_cycle { base + 30 } else { base });
        // Outside North America the check digit may match by chance.
        if !info.north_america {
            info.model_years
                .extend((!second_cycle && base + 30 <= max_year).then_some(base + 30));
            info.model_years.extend(second_cycle.then_some(base));
        }
    } else {
        info.model_years
            .extend([base + 30, base].into_iter().filter(possible));
    }
    // The table of the models knows when they were built.
    let mut found = name_brand(&mut info);
    // Plants in Mexico keep a digit at position 7 in cars for other markets
    // after 2010 (194 in the register of Pudahuel, Chile). A year the model was
    // not built in, but 30 years later it was, is one of those. Not so for the
    // plants in the USA: there it is an old model the table does not have.
    let first_cycle = position_7 && info.model_years == [base] && base + 30 <= max_year;
    if first_cycle && info.wmi.starts_with('3') && !found.fits() {
        info.model_years = vec![base + 30];
        let later = name_brand(&mut info);
        if later.fits() {
            found = later;
        } else {
            info.model_years = vec![base];
        }
    }
    let settled = info.model_years.len() > 1 && found.year > 0;
    if settled {
        info.model_years = vec![found.year];
    } else if match year_rule {
        Some(IfBuilt(..)) => found.years_off > 1,
        Some(In(..)) => found.years_off > crate::vin_models::TOLERANCE,
        _ => rule == UNK && found.years_off > crate::vin_models::TOLERANCE,
    } {
        info.model_years.clear();
        info.notes.push(no_model_year());
        return info;
    }
    // A check digit that fits by chance proves nothing about such a maker.
    info.model_year_certain = rule == STD && info.model_years.len() == 1 && (sure || !settled);
    if rule == UNK {
        info.notes.push(
            l(
                "Ob dieser Hersteller an Stelle 10 das Baujahr schreibt, ist nicht sicher. \
                 Das Baujahr ist daher nur eine Vermutung.",
                "It is not certain that this manufacturer puts the model year at \
                 position 10. The year is therefore only a guess.",
            )
            .to_string(),
        );
    }
    info.model_year = info.model_years[0];
    info
}

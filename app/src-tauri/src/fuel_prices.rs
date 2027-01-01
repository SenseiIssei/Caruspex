// What fuel costs on average in the country the user picked, for the trip
// computer. The website of the project has one small file with every country
// (docs/site/fuel_prices.py, once a day from official sources); the country is
// looked up here and never sent. Without a country nothing is asked.
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::time::Duration;

use serde::{Deserialize, Serialize};

const URL: &str = "https://senseiissei.github.io/Caruspex/fuel-prices.json";
/// The file has about 4 KB.
const MOST: u64 = 64 * 1024;
const FORMAT: u32 = 1;

#[derive(Deserialize)]
struct File {
    format: u32,
    sources: HashMap<String, Source>,
    prices: HashMap<String, Row>,
    /// What a euro is worth in each currency.
    rates: BTreeMap<String, f64>,
}

#[derive(Deserialize)]
struct Source {
    name: String,
}

#[derive(Deserialize)]
struct Row {
    currency: String,
    /// A day, or only a month where the office has no more.
    date: String,
    source: String,
    petrol: Option<f64>,
    diesel: Option<f64>,
}

/// Prices of a litre in the currency of the country.
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct FuelPrice {
    currency: String,
    date: String,
    source: String,
    petrol: Option<f64>,
    diesel: Option<f64>,
    /// Exchange rates of the European Central Bank, for one euro.
    rates: BTreeMap<String, f64>,
}

fn is_currency(text: &str) -> bool {
    text.len() == 3 && text.bytes().all(|b| b.is_ascii_uppercase())
}

fn is_date(text: &str) -> bool {
    matches!(text.len(), 7 | 10)
        && text.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
}

/// The row of one country. None when the file has none that makes sense.
fn row_of(text: &str, country: &str) -> Option<FuelPrice> {
    let mut file: File = serde_json::from_str(text).ok()?;
    if file.format != FORMAT {
        return None;
    }
    let row = file.prices.remove(country)?;
    let source = file.sources.remove(&row.source)?.name;
    let usable = |price: Option<f64>| price.filter(|p| *p > 0.0 && *p < 100_000.0);
    file.rates
        .retain(|code, rate| is_currency(code) && *rate > 0.0 && rate.is_finite());
    let found = FuelPrice {
        petrol: usable(row.petrol),
        diesel: usable(row.diesel),
        currency: row.currency,
        date: row.date,
        source,
        rates: file.rates,
    };
    let fine = (found.petrol.is_some() || found.diesel.is_some())
        && is_currency(&found.currency)
        && is_date(&found.date)
        && found.source.chars().count() <= 120;
    fine.then_some(found)
}

/// Asks the website. None without internet and without a price.
#[tauri::command]
pub(crate) async fn fuel_price(country: String) -> Option<FuelPrice> {
    tauri::async_runtime::spawn_blocking(move || {
        let (reader, _) = crate::update::request(URL, Duration::from_secs(15)).ok()?;
        let mut text = String::new();
        reader.take(MOST).read_to_string(&mut text).ok()?;
        row_of(&text, &country)
    })
    .await
    .ok()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"{"format":1,"made":"2027-01-01","rates":{"EUR":1.0,"CAD":1.5278,"x":2.0,"USD":-1.0},
        "sources":{"eu":{"name":"European Commission, Weekly Oil Bulletin","licence":"CC BY 4.0","url":"x"}},
        "prices":{"DE":{"currency":"EUR","date":"2026-12-28","source":"eu","petrol":1.919,"diesel":2.086},
                  "CA":{"currency":"CAD","date":"2026-11","source":"eu","petrol":1.55}}}"#;

    #[test]
    fn finds_the_row_of_the_country() {
        let germany = row_of(FILE, "DE").unwrap();
        assert_eq!((germany.petrol, germany.diesel), (Some(1.919), Some(2.086)));
        assert_eq!(germany.source, "European Commission, Weekly Oil Bulletin");
        // Only what is a currency and a rate.
        assert_eq!(
            germany.rates.into_iter().collect::<Vec<_>>(),
            [("CAD".to_string(), 1.5278), ("EUR".to_string(), 1.0)]
        );
        let canada = row_of(FILE, "CA").unwrap();
        assert_eq!((canada.date.as_str(), canada.diesel), ("2026-11", None));
        assert_eq!(row_of(FILE, "JP"), None);
    }

    #[test]
    fn takes_nothing_that_makes_no_sense() {
        for (from, to) in [
            ("\"format\":1", "\"format\":2"),
            ("1.919,\"diesel\":2.086", "0,\"diesel\":-1"),
            ("\"EUR\",\"date", "\"Euro\",\"date"),
            ("2026-12-28", "28.12.2026"),
            (
                "\"source\":\"eu\",\"petrol\":1.919",
                "\"source\":\"xx\",\"petrol\":1.919",
            ),
        ] {
            assert!(FILE.contains(from), "{from}");
            assert_eq!(row_of(&FILE.replace(from, to), "DE"), None, "{to}");
        }
        assert_eq!(row_of("<html>", "DE"), None);
    }
}

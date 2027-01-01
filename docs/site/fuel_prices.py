"""What fuel costs on average in each country, for the trip computer of the app.

build.py asks here when FUEL_PRICES is set (pages.yml does, once a day) and
puts the answer on the website as fuel-prices.json. The app fetches that one
file, the same for everybody, and picks the country on the device. So no
office sees who uses Caruspex, and nobody but the device knows the country.

Only official figures with a free licence, see SOURCES. A source that does not
answer, or answers with something else than a price, keeps what the website
said before, with its old date. After OLDEST days a price is dropped.

    py -I docs/site/fuel_prices.py          prints the file
    py -I docs/site/fuel_prices.py --test   checks the reading of the answers
"""

from __future__ import annotations

import datetime
import html
import io
import json
import re
import sys
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
import zipfile

NAME = "fuel-prices.json"
PUBLISHED = f"https://senseiissei.github.io/Caruspex/{NAME}"
FORMAT = 1
OLDEST = 120
GALLON = 3.785411784
# In euros a litre; anything else is a mistake in the source or in here.
PLAUSIBLE = (0.3, 5.0)
LARGEST = 5_000_000

BULLETIN = "https://energy.ec.europa.eu/data-and-analysis/weekly-oil-bulletin_en"
RATES = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml"
UK = "https://www.gov.uk/api/content/government/statistics/weekly-road-fuel-prices"
US = "https://api.bls.gov/publicAPI/v1/timeseries/data/"
# Regular petrol and diesel, average of the cities, by the gallon.
US_SERIES = ("APU000074714", "APU000074717")
CANADA = "https://www150.statcan.gc.ca/t1/wds/rest/getDataFromCubePidCoordAndLatestNPeriods"
NORWAY = "https://data.ssb.no/api/v0/en/table/09654"

# The name is what the app shows below the price.
SOURCES = {
    "eu": ("European Commission, Weekly Oil Bulletin", "CC BY 4.0", BULLETIN),
    "uk": ("UK Department for Energy Security and Net Zero", "OGL 3.0", "https://www.gov.uk/government/statistics/weekly-road-fuel-prices"),
    "us": ("U.S. Bureau of Labor Statistics, average prices", "public domain", "https://data.bls.gov/timeseries/APU000074714"),
    "ca": ("Statistics Canada, table 18-10-0001", "Statistics Canada Open Licence", "https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=1810000101"),
    "no": ("Statistics Norway, table 09654", "CC BY 4.0", "https://www.ssb.no/en/statbank/table/09654"),
}

EU = {
    "Austria": "AT", "Belgium": "BE", "Bulgaria": "BG", "Croatia": "HR", "Cyprus": "CY", "Czechia": "CZ", "Denmark": "DK",
    "Estonia": "EE", "Finland": "FI", "France": "FR", "Germany": "DE", "Greece": "GR", "Hungary": "HU", "Ireland": "IE",
    "Italy": "IT", "Latvia": "LV", "Lithuania": "LT", "Luxembourg": "LU", "Malta": "MT", "Netherlands": "NL", "Poland": "PL",
    "Portugal": "PT", "Romania": "RO", "Slovakia": "SK", "Slovenia": "SI", "Spain": "ES", "Sweden": "SE",
}
# The bulletin gives every price in euros. These pay with something else.
CURRENCIES = {"CZ": "CZK", "DK": "DKK", "HU": "HUF", "PL": "PLN", "RO": "RON", "SE": "SEK"}
# The list of the app (app/src/state/fuelRegion.ts) is the same.
COUNTRIES = sorted([*EU.values(), "GB", "US", "CA", "NO"])

Row = dict[str, object]


def fetch(url: str, body: object = None) -> bytes:
    headers = {"User-Agent": "caruspex-site"}
    data = None
    if body is not None:
        data = json.dumps(body).encode()
        headers["Content-Type"] = "application/json"
    with urllib.request.urlopen(urllib.request.Request(url, data, headers), timeout=40) as answer:
        found = answer.read(LARGEST + 1)
    if len(found) > LARGEST:
        raise ValueError("the answer is too large")
    return found


def day_of(date: str) -> datetime.date:
    """Some offices only have the month: 2026-11."""
    return datetime.date.fromisoformat(date + "-01" if re.fullmatch(r"\d{4}-\d\d", date) else date)


def row(source: str, currency: str, date: str, petrol: float | None, diesel: float | None) -> Row:
    day_of(date)
    found: Row = {"currency": currency, "date": date, "source": source}
    for name, price in (("petrol", petrol), ("diesel", diesel)):
        if price is not None:
            # As many digits as the smallest coin needs: 1.919, but 639.2.
            found[name] = round(price, 1 if price >= 100 else 2 if price >= 10 else 3)
    return found


def read_rates(text: bytes) -> dict[str, float]:
    """What a euro is worth, by currency."""
    found = {"EUR": 1.0}
    for cube in ET.fromstring(text).iter("{http://www.ecb.int/vocabulary/2002-08-01/eurofxref}Cube"):
        if cube.get("currency"):
            found[cube.get("currency", "")] = float(cube.get("rate", ""))
    return found


def bulletin_link(page: str) -> str:
    for link in re.findall(r'href="([^"]*/document/download/[^"]*)"', page):
        name = urllib.parse.unquote(html.unescape(link)).lower()
        if "prices with taxes" in name and name.endswith(".xlsx"):
            return urllib.parse.urljoin(BULLETIN, html.unescape(link))
    raise ValueError("the bulletin has no table with taxes")


def read_cells(book: bytes) -> dict[str, str]:
    """The first sheet of an Excel file."""
    ns = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
    with zipfile.ZipFile(io.BytesIO(book)) as z:
        for name in ("xl/sharedStrings.xml", "xl/worksheets/sheet1.xml"):
            if z.getinfo(name).file_size > LARGEST:
                raise ValueError("the table is too large")
        words = ["".join(t.text or "" for t in s.iter(f"{ns}t")) for s in ET.fromstring(z.read("xl/sharedStrings.xml"))]
        found = {}
        for cell in ET.fromstring(z.read("xl/worksheets/sheet1.xml")).iter(f"{ns}c"):
            value = cell.findtext(f"{ns}v")
            if value is not None:
                found[cell.get("r", "")] = words[int(value)] if cell.get("t") == "s" else value
    return found


def read_bulletin(cells: dict[str, str], rates: dict[str, float]) -> dict[str, Row]:
    unit = (cells.get("B2"), cells.get("C2"))
    if cells.get("A1") != "in EUR" or unit != ("1000 l", "1000 l") or "95" not in cells.get("B1", "") or "automo" not in cells.get("C1", "").lower():
        raise ValueError("the table of the bulletin looks different")
    date = cells["A2"]
    if re.fullmatch(r"\d{5}(\.0)?", date):  # a date of Excel
        date = (datetime.date(1899, 12, 30) + datetime.timedelta(days=int(float(date)))).isoformat()
    found = {}
    for n in range(3, 60):
        country = EU.get(cells.get(f"A{n}", "").strip())
        if not country:
            continue
        currency = CURRENCIES.get(country, "EUR")
        prices = [float(cells[f"{c}{n}"]) / 1000 * rates[currency] if cells.get(f"{c}{n}") else None for c in "BC"]
        found[country] = row("eu", currency, date[:10], *prices)
    return found


def read_uk(table: str) -> dict[str, Row]:
    lines = table.lstrip("\ufeff").strip().splitlines()
    head = lines[0].split(",")
    if "petrol" not in head[1] or "pence/litre" not in head[1] or "diesel" not in head[2] or "pence/litre" not in head[2]:
        raise ValueError("the table looks different")
    day, petrol, diesel = lines[-1].split(",")[:3]
    date = "-".join(reversed(day.split("/")))
    return {"GB": row("uk", "GBP", date, float(petrol) / 100, float(diesel) / 100)}


def read_us(petrol: dict, diesel: dict) -> dict[str, Row]:
    months = []
    for answer, name in zip((petrol, diesel), US_SERIES):
        series = answer["Results"]["series"][0]
        if series["seriesID"] != name:
            raise ValueError("another series came")
        # A month nobody could ask in has "-".
        months.append({f"{d['year']}-{d['period'][1:]}": float(d["value"]) / GALLON for d in series["data"] if re.fullmatch(r"\d+\.\d+", d["value"])})
    newest = max(months[0])
    return {"US": row("us", "USD", newest, months[0][newest], months[1].get(newest))}


def read_canada(answer: list) -> dict[str, Row]:
    # There is no diesel price for the whole country.
    point = answer[0]["object"]["vectorDataPoint"][0]
    return {"CA": row("ca", "CAD", point["refPer"][:7], point["value"] / 100, None)}


def read_norway(answer: dict) -> dict[str, Row]:
    kinds = answer["dimension"]["PetroleumProd"]["category"]["index"]
    month = next(iter(answer["dimension"]["Tid"]["category"]["index"]))
    prices = [answer["value"][kinds[k]] for k in ("031", "035")]
    return {"NO": row("no", "NOK", month.replace("M", "-"), *prices)}


def load_uk() -> dict[str, Row]:
    page = json.loads(fetch(UK))
    for a in page["details"]["attachments"]:
        if "CSV" in a.get("title", "") and "2018" in a["title"] and a["url"].startswith("https://assets.publishing.service.gov.uk/"):
            return read_uk(fetch(a["url"]).decode("utf-8"))
    raise ValueError("the table is missing")


def ways(rates: dict[str, float]) -> dict[str, object]:
    return {
        "eu": lambda: read_bulletin(read_cells(fetch(bulletin_link(fetch(BULLETIN).decode("utf-8")))), rates),
        "uk": load_uk,
        "us": lambda: read_us(*(json.loads(fetch(US + name)) for name in US_SERIES)),
        "ca": lambda: read_canada(json.loads(fetch(CANADA, [{"productId": 18100001, "coordinate": "20.2.0.0.0.0.0.0.0.0", "latestN": 1}]))),
        "no": lambda: read_norway(json.loads(fetch(NORWAY, {
            "query": [{"code": "Tid", "selection": {"filter": "top", "values": ["1"]}}],
            "response": {"format": "json-stat2"},
        }))),
    }


def good(country: str, found: object, rates: dict[str, float], today: datetime.date) -> bool:
    """Whether a row, new or from the website, is one the app may have."""
    if country not in COUNTRIES or not isinstance(found, dict) or found.get("source") not in SOURCES:
        return False
    prices = [found[k] for k in ("petrol", "diesel") if k in found]
    rate = rates.get(str(found.get("currency")))
    try:
        age = (today - day_of(str(found.get("date")))).days
        return bool(prices) and bool(rate) and -7 <= age <= OLDEST and all(PLAUSIBLE[0] <= p / rate <= PLAUSIBLE[1] for p in prices)
    except (TypeError, ValueError):
        return False


def load() -> dict:
    """The file, with the old price where no new one came."""
    today = datetime.datetime.now(datetime.timezone.utc).date()
    errors = (OSError, ValueError, KeyError, TypeError, IndexError, AttributeError, StopIteration, ET.ParseError, zipfile.BadZipFile)
    try:
        rates = read_rates(fetch(RATES))
    except errors as error:
        # Without them there is nothing to measure a price by. The file before
        # has the rates of its day, which are good enough for that.
        print(f"::warning::No exchange rates: {error}", file=sys.stderr)
        rates = {}
    try:
        before = json.loads(fetch(PUBLISHED))
        rates = rates or {k: float(v) for k, v in before["rates"].items()}
        old = dict(before["prices"])
    except errors as error:
        print(f"::warning::No fuel prices from before: {error}", file=sys.stderr)
        old = {}
    prices = {c: r for c, r in old.items() if good(c, r, rates, today)}
    for name, way in ways(rates).items():
        try:
            found = way()  # type: ignore[operator]
            bad = [c for c, r in found.items() if not good(c, r, rates, today)]
            if bad:
                print(f"::warning::Fuel prices of {name} that cannot be right: {', '.join(bad)}", file=sys.stderr)
            prices.update({c: r for c, r in found.items() if c not in bad})
        except errors as error:
            print(f"::warning::No new fuel prices of {name}: {error}", file=sys.stderr)
    used = {c for c in (*CURRENCIES.values(), "EUR", "GBP", "USD", "CAD", "NOK")}
    return {
        "format": FORMAT,
        "made": today.isoformat(),
        "sources": {k: {"name": n, "licence": li, "url": u} for k, (n, li, u) in SOURCES.items()},
        "rates": {k: v for k, v in sorted(rates.items()) if k in used},
        "prices": dict(sorted(prices.items())),
    }


def text(found: dict) -> str:
    return json.dumps(found, ensure_ascii=False, separators=(",", ":")) + "\n"


def test() -> None:
    rates = read_rates(
        b'<e:E xmlns:e="x" xmlns="http://www.ecb.int/vocabulary/2002-08-01/eurofxref"><Cube><Cube time="2026-12-31">'
        b'<Cube currency="PLN" rate="4.5"/><Cube currency="USD" rate="1.1"/><Cube currency="GBP" rate="0.85"/></Cube></Cube></e:E>'
    )
    assert rates == {"EUR": 1.0, "PLN": 4.5, "USD": 1.1, "GBP": 0.85}
    cells = {"A1": "in EUR", "B1": "Euro-super 95  (I)", "C1": "Gas oil automobile", "A2": "2026-12-28", "B2": "1000 l", "C2": "1000 l",
             "A3": "Germany", "B3": "1919", "C3": "2086", "A4": "Poland", "B4": "1300", "C4": "1500", "A5": "CE/EC/EG", "B5": "1"}
    eu = read_bulletin(cells, rates)
    assert eu == {
        "DE": {"currency": "EUR", "date": "2026-12-28", "source": "eu", "petrol": 1.919, "diesel": 2.086},
        "PL": {"currency": "PLN", "date": "2026-12-28", "source": "eu", "petrol": 5.85, "diesel": 6.75},
    }
    assert read_bulletin({**cells, "A2": "46384"}, rates)["DE"]["date"] == "2026-12-28"
    for other in ({"A1": "in USD"}, {"B2": "t"}, {"B1": "Gas oil"}):
        try:
            read_bulletin({**cells, **other}, rates)
        except ValueError:
            continue
        raise AssertionError(other)
    link = '<a href="/document/download/1_en?filename=Prices%20without%20taxes.xlsx"><a href="/document/download/2_en?filename=Weekly%20prices%20with%20Taxes%20-%201.xlsx">'
    assert bulletin_link(link).startswith("https://energy.ec.europa.eu/document/download/2_en")
    uk = "\ufeffDate,ULSP petrol in pence/litre,ULSD diesel in pence/litre,x\n14/12/2026,150.6,184.74,1\n21/12/2026,148.3,181.7,1\n"
    assert read_uk(uk)["GB"] == {"currency": "GBP", "date": "2026-12-21", "source": "uk", "petrol": 1.483, "diesel": 1.817}
    us = [{"Results": {"series": [{"seriesID": name, "data": [{"year": "2026", "period": "M12", "value": "-"},
          {"year": "2026", "period": "M11", "value": v}, {"year": "2026", "period": "M10", "value": "9.9"}]}]}} for name, v in zip(US_SERIES, ("3.948", "6.253"))]
    assert read_us(*us)["US"] == {"currency": "USD", "date": "2026-11", "source": "us", "petrol": 1.043, "diesel": 1.652}
    assert read_canada([{"object": {"vectorDataPoint": [{"refPer": "2026-11-01", "value": 155.0}]}}])["CA"]["petrol"] == 1.55
    no = {"dimension": {"PetroleumProd": {"category": {"index": {"031": 0, "035": 1}}}, "Tid": {"category": {"index": {"2026M11": 0}}}}, "value": [21.5, 22.25]}
    assert read_norway(no)["NO"] == {"currency": "NOK", "date": "2026-11", "source": "no", "petrol": 21.5, "diesel": 22.25}
    day = datetime.date(2027, 1, 1)
    assert good("DE", eu["DE"], rates, day) and good("PL", eu["PL"], rates, day)
    for bad in ({"petrol": 19.19}, {"petrol": "1.9"}, {"date": "2026-08-01"}, {"date": "x"}, {"currency": "XXX"}, {"source": "me"}):
        assert not good("DE", {**eu["DE"], **bad}, rates, day), bad
    assert not good("XX", eu["DE"], rates, day) and not good("DE", None, rates, day)
    print("fuel prices: fine")


if __name__ == "__main__":
    if "--test" in sys.argv[1:]:
        test()
    else:
        sys.stdout.write(text(load()))

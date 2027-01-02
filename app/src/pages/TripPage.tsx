// Trip computer (TripPage.cpp): consumption live and on average, distance,
// cost, CO2 and a gentle score for the driving style, also for cars without
// a trip computer of their own. The computing is analysis::TripComputer in
// the backend, fed from the live loop; the page starts and stops it, polls
// the summary twice a second and hands finished trips to the garage.
import { useEffect, useMemo, useRef, useState } from "react";
import { call } from "../api";
import type { FuelType, TripConfig, TripSummary } from "../api";
import { ScoreRing } from "../components/ScoreRing";
import { StatTile } from "../components/Tiles";
import { toast } from "../components/Toast";
import { Button, Card, NumberInput, Page, PageHeader, Select, Value } from "../components/ui";
import { locale, localeDate, localeNumber, t, translator } from "../i18n";
import { useBackendEvent, useInterval } from "../lib/hooks";
import { TripLog } from "../lib/tripLog";
import { demoClockOn } from "../lib/demoClockFlag";
import {
  amount,
  consumptionNumber,
  consumptionUnit,
  currencySign,
  MAX_PRICE,
  moneyNumber,
  priceFromShown,
  priceText,
  priceToShown,
  priceUnit,
  pumpPriceText,
  quantity,
  shownUnit,
  toShown,
  useUnits,
} from "../lib/units";
import { carValue, useActiveCar } from "../state/carAccess";
import { FUEL_ECONOMY_TIME_WINDOW_KEY, kmPerLToLitresPer100Km } from "../state/derivedValues";
import { openTripPrice, tankPrice, type TripPrice } from "../state/fuelPrice";
import { averagePrice, chooseFuelCountry, countryHere, FUEL_COUNTRIES, pumpPrice, refreshFuelPrice, useFuelRegion } from "../state/fuelRegion";
import { addTrip } from "../state/garage";
import { activeEngine, loadPrice, saveEngine, savePrice, useEngineSetup, type EngineSetup } from "../state/tripSetup";
import { liveRunning, startLive, stopLive, useLiveRun } from "../state/liveRun";
import { useSession } from "../state/session";
import { LifetimeCard } from "./LifetimeCard";
import "./TripPage.css";

const tr = translator("caruspex::TripPage");
const tu = translator("caruspex::Usability");
const tn = translator("caruspex::Units");

// What the trip computer can use. The worker skips what the car lacks.
const TRIP_PIDS = [0x0d, 0x5e, 0x10, 0x0c, 0x0b, 0x0f, 0x04, 0x2f];

// Through the list all pages share, also for the calculated value: asked for
// by itself it ended the manufacturer values of the other pages, and the next
// page that started or stopped ended it in turn.
export const startTripValues = (): Promise<void> => startLive("trip", TRIP_PIDS, { custom: [FUEL_ECONOMY_TIME_WINDOW_KEY] });

// The own country first, the others by name.
function countryOptions() {
  const here = countryHere();
  const names = new Intl.DisplayNames([locale()], { type: "region" });
  const named = FUEL_COUNTRIES.map((value) => ({ value, name: names.of(value) ?? value }));
  named.sort((a, b) => Number(b.value === here) - Number(a.value === here) || a.name.localeCompare(b.name, locale()));
  return [{ value: "", label: tr("Preis selbst eintragen") }, ...named.map(({ value, name }) => ({ value, label: tr("Durchschnitt: %1", name) }))];
}

// Where the price of the country comes from, or why there is none.
function regionNote({ country, price, loading }: ReturnType<typeof useFuelRegion>, known: boolean, used: boolean, currency: string): string {
  if (!country)
    return tr("Wählst du ein Land, holt Caruspex den Durchschnittspreis von seiner Website, höchstens einmal am Tag. Das gewählte Land wird nicht mitgeschickt.");
  if (used && price) {
    const [year, month, day] = price.date.split("-").map(Number);
    const date = new Date(year!, month! - 1, day ?? 1);
    const shown = localeDate(date, day ? { dateStyle: "medium" } : { year: "numeric", month: "long" });
    const note = tr("Ungefährer Preis, Durchschnitt des Landes, Stand %1. Quelle: %2.", shown, price.source);
    return price.currency === currency ? note : `${note} ${tr("Umgerechnet mit dem Kurs der Europäischen Zentralbank.")}`;
  }
  if (loading) return tr("Der Preis wird geholt.");
  if (known) return tr("Für die Währung %1 gibt es keinen Wechselkurs. Es zählt der eingetragene Preis.", currency);
  return tr("Für dieses Land gibt es gerade keinen Durchschnittspreis. Es zählt der eingetragene.");
}

function configOf(engine: EngineSetup, price: number): TripConfig {
  return {
    fuel: engine.fuel,
    displacementLitres: engine.displacement,
    volumetricEfficiency: 0.85,
    fuelPricePerLitre: price,
    maxGapSeconds: 5,
    liveWindowSeconds: 5,
  };
}

const num = (v: number, decimals: number) => localeNumber(v, decimals);

type StartLabel = "start" | "pause" | "continue";

export default function TripPage() {
  const connected = useSession((s) => s.connected);
  const { currency } = useUnits();
  const carId = useSession((s) => s.carId || s.vin);
  // Fuel and displacement belong to the connected car (state/tripSetup.ts);
  // the price comes from its fuel log. Without one it is the average of the
  // country picked here, or the price typed here, one value for the app.
  const engine = useEngineSetup();
  const car = useActiveCar();
  const [typedPrice, setTypedPrice] = useState<number>(loadPrice);
  const logged = tankPrice(car);
  const region = useFuelRegion();
  const pump = pumpPrice(engine.fuel);
  const average = averagePrice(engine.fuel);
  // As at the pump there, and behind it as this app counts, where that differs.
  const pumpText = pump !== undefined && region.price ? pumpPriceText(pump, region.price.currency, region.country) : "";
  const price = logged?.perLitre ?? average ?? typedPrice;
  useEffect(() => void refreshFuelPrice(), []);
  // Thirty names and their order, and the page draws twice a second.
  const countries = useMemo(countryOptions, [locale()]);
  // Changes without a car in the garage are kept in the fallback, which no
  // store announces; this counts them so the page reads it again.
  const [fallbackVersion, setFallbackVersion] = useState(0);
  const [label, setLabel] = useState<StartLabel>("start");
  const [locked, setLocked] = useState(false);
  const [summary, setSummary] = useState<TripSummary | null>(null);
  const [eco, setEco] = useState<{ score: number; caption: string; text: string } | null>(null);
  const [timeWindowKmPerL, setTimeWindowKmPerL] = useState<number | null>(null);

  const supported = useRef(new Set<number>());
  const wasConnected = useRef(false);
  const logOf = logged ? carId : "";
  const tripPrice: TripPrice = { perLitre: price, logOf };
  const setupRef = useRef({ engine, price: tripPrice });
  setupRef.current = { engine, price: tripPrice };

  // The price the computer counts with.
  const counted = useRef(tripPrice);
  const rebuildComputer = () => {
    engineOfOtherCar.current = false;
    counted.current = setupRef.current.price;
    return call("trip_reset", { config: configOf(setupRef.current.engine, setupRef.current.price.perLitre) });
  };

  const tripSwitch = useRef(0);
  const engineOfOtherCar = useRef(false);
  const logRef = useRef<TripLog | null>(null);
  const log = (logRef.current ??= new TripLog({
    summary: () => call("trip_summary"),
    reset: rebuildComputer,
    store: addTrip,
    now: async () => (demoClockOn() ? new Date((await call("demo_clock_state")).calendar_unix_secs * 1000) : new Date()),
  }));
  // The car the trip belongs to; kept over the disconnect that ends it.
  if (carId) log.vin = carId;

  useBackendEvent("connected", ({ again }) => {
    log.vin = "";
    if (!again) void log.drop();
  });
  // Whether the link was lost, and what the trip did then; read by the
  // effect below, which comes after it.
  const lostWhile = useRef<{ running: boolean } | null>(null);
  useBackendEvent("closed", ({ lost }) => {
    lostWhile.current = lost ? { running: label === "pause" } : null;
    if (!lost) setTimeWindowKmPerL(null);
  });
  useBackendEvent("live_values", ({ rows }) => {
    for (const row of rows) {
      if (row.pid !== FUEL_ECONOMY_TIME_WINDOW_KEY) continue;
      if (!row.reason && Number.isFinite(row.value) && row.value > 0) {
        setTimeWindowKmPerL(row.value);
      } else {
        setTimeWindowKmPerL(null);
      }
    }
  });
  // Kept over a lost link, after which the trip goes on.
  const offered = useSession((s) => s.supportedPids);
  useEffect(() => {
    if (offered.length > 0) supported.current = new Set(offered);
  }, [offered]);

  useEffect(() => {
    void rebuildComputer();
    // Only once: the backend keeps the computer between pages.
  }, []);

  const show = (s: TripSummary) => {
    setSummary(s);
    if (s.distanceKm > 0.3) {
      setEco({ score: s.eco.total, caption: tr("%1 starke Beschleunigungen", s.eco.harshAccelerations), text: s.eco.explanation });
    }
  };

  const refresh = async () => {
    const asked = tripSwitch.current;
    const s = await call("trip_summary");
    // An answer from before another car was chosen shows nothing of it.
    if (asked === tripSwitch.current) show(s);
  };

  // Also when a scan has ended the measurement: the trip can go on after it.
  const pause = async () => {
    setLabel("continue");
    show(await call("trip_stop"));
  };
  const running = useLiveRun("trip", () => void pause());

  // A trip worth keeping has ended (reset or disconnect): into the garage.
  const handOverTrip = async (goesOn: boolean) => {
    saved(await log.finish(goesOn));
  };
  const saved = (stored: boolean) => {
    if (stored) toast(t("caruspex::MainWindow", "Fahrt in der Garage gespeichert."), "success");
  };

  // Another car during a connection: the backend ended the trip. What it
  // counted goes to the previous car, and the page starts anew.
  useBackendEvent("car_switched", ({ car, previous, trip }) => {
    if (!trip) return;
    tripSwitch.current++;
    saved(log.switchedCar(previous, car, trip));
    engineOfOtherCar.current = true;
    lostWhile.current = null;
    setLocked(false);
    setLabel("start");
    setSummary(null);
    setEco(null);
    setTimeWindowKmPerL(null);
    void stopLive("trip");
  });

  // setConnected: a disconnect ends the trip and stops the computer. A lost
  // connection may come back by itself, then the trip goes on (below).
  useEffect(() => {
    if (!connected && wasConnected.current) {
      const lost = lostWhile.current;
      if (lost) void log.breakOff(lost.running).then(saved);
      else void handOverTrip(false);
      setLocked(false);
      setLabel("start");
    }
    wasConnected.current = connected;
  }, [connected]);

  // The VIN after a break: the same car drives on, without a hand on the
  // screen.
  useEffect(() => {
    if (!carId) return;
    void log.takeUp(carId).then(async (before) => {
      if (!before) return;
      setLocked(true);
      if (before === "running") await run();
      else setLabel("continue");
    });
  }, [carId]);

  // With the demo clock the page refreshes five times a second, so a jump or
  // a fast forward shows soon. Clock events come only in clock debugging mode.
  useInterval(() => void refresh(), running ? (demoClockOn() ? 200 : 500) : null);
  useBackendEvent("demo_clock", () => {
    if (running) void refresh();
  });

  const run = async () => {
    // Pass TRIP_PIDS through the worker's resolver, which keeps overridden
    // PIDs (e.g. a Mode 22 [012F] chain) and skips unsupported native PIDs.
    await call("trip_start");
    await startTripValues();
    setLabel("pause");
    setLocked(true);
  };

  const toggle = async () => {
    if (!running) {
      // The new trip uses the engine and price of the car chosen now.
      if (engineOfOtherCar.current) await rebuildComputer();
      await log.begin();
      await run();
    } else {
      await stopLive("trip");
      await pause();
    }
  };

  const resetTrip = async () => {
    await handOverTrip(liveRunning("trip"));
    setLocked(false);
    if (!liveRunning("trip")) setLabel("start");
    setSummary(null);
    setEco(null);
    setTimeWindowKmPerL(null);
  };

  const rebuildIfIdle = () => {
    // Not under a trip that is paused or waits for the car: its kilometres
    // would be gone.
    if (!liveRunning("trip") && !log.open) void rebuildComputer();
  };
  const changeEngine = (patch: Partial<EngineSetup>) => {
    saveEngine(carId, patch);
    setFallbackVersion((v) => v + 1);
    setupRef.current = { ...setupRef.current, engine: activeEngine() };
    rebuildIfIdle();
  };
  const changePrice = (next: number) => {
    setTypedPrice(next);
    savePrice(next);
  };
  useEffect(() => {
    if (!liveRunning("trip") && !log.open) return rebuildIfIdle();
    const change = openTripPrice(counted.current, tripPrice, carId);
    if (!change) return;
    counted.current = tripPrice;
    void call("trip_price", { perLitre: price, ...change });
  }, [price, logOf, carId]);
  // Another car, or a change in the garage: the computer follows, unless a
  // trip is open.
  const engineKey = `${engine.fuel}|${engine.displacement}|${fallbackVersion}`;
  const shownEngine = useRef(engineKey);
  useEffect(() => {
    if (shownEngine.current === engineKey) return;
    shownEngine.current = engineKey;
    rebuildIfIdle();
  }, [engineKey]);

  const priceLabel = shownUnit("l") === "gal" ? tn("Preis je Gallone") : tu("Preis je Liter");
  const priceNote = logged?.mixed
    ? tr("Preis aus dem Tankbuch, der Rest im Tank ist eingerechnet.")
    : carValue("TankCapacity", car)
      ? tr("Preis der letzten Tankfüllung aus dem Tankbuch.")
      : tr("Preis der letzten Tankfüllung aus dem Tankbuch. Mit der Tankgröße in der Garage rechnet Caruspex auch den Rest im Tank ein.");
  const note = logged ? priceNote : regionNote(region, pump !== undefined, average !== undefined, currency);

  const s = summary;
  const standing = s !== null && s.liveLitresPer100Km <= 0 && s.liveLitresPerHour > 0;
  const liveText = s === null ? "--" : standing ? amount(s.liveLitresPerHour, "l/h", 1) : consumptionNumber(s.liveLitresPer100Km);
  const startText = label === "pause" ? tr("Fahrt anhalten") : label === "continue" ? tr("Weiterfahren") : tr("Fahrt starten");

  return (
    <Page className="trip-page">
      <PageHeader
        eyebrow={tr("Messen")}
        title={tr("Bordcomputer")}
        subtitle={tr(
          "Verbrauch, Kosten und Fahrstil, auch bei Autos, die selbst keinen Bordcomputer haben. Am genauesten mit dem Kraftstoffdurchfluss, sonst aus der Luftmasse gerechnet.",
        )}
      />

      <Card className="trip-hero">
        <div className="trip-hero-row">
          <div className="trip-live">
            <div className="eyebrow">{standing ? tr("Verbrauch im Stand") : tr("Verbrauch jetzt")}</div>
            <div className="trip-value-row">
              <span className="trip-value num ltr"><Value text={liveText} /></span>
              <span className="trip-unit ltr">{standing ? shownUnit("l/h") : consumptionUnit()}</span>
            </div>
            {s?.fuelNote ? <div className="hint trip-note">{s.fuelNote}</div> : null}
            <div className="row wrap-row trip-controls">
              <Button variant="primary" icon={label === "pause" ? "pause" : "play"} disabled={!connected} onClick={() => void toggle()}>
                {startText}
              </Button>
              <Button icon="refresh" onClick={() => void resetTrip()}>
                {tr("Zurücksetzen")}
              </Button>
            </div>
            <div className="row wrap-row trip-setup">
              <Select<FuelType>
                aria-label={t("caruspex::Lifetime", "Kraftstoff")}
                value={engine.fuel}
                disabled={locked}
                options={[
                  { value: 1, label: tr("Benzin") },
                  { value: 2, label: tr("Diesel") },
                ]}
                onChange={(fuel) => changeEngine({ fuel })}
              />
              {logged ? null : (
                <Select
                  aria-label={tr("Spritpreis")}
                  value={region.country}
                  options={countries}
                  onChange={chooseFuelCountry}
                />
              )}
              {logged ? (
                <span className="trip-price">
                  {priceLabel} <b className="num">{priceText(price)}</b>
                </span>
              ) : average !== undefined ? (
                <span className="trip-price">
                  {tr("Spritpreis")} <b className="num">{pumpText}</b>
                  {region.price?.currency !== currency || (region.country === "US") !== (shownUnit("l") === "gal") ? <span className="num"> ({priceText(average)})</span> : null}
                </span>
              ) : (
                <NumberInput
                  label={priceLabel}
                  value={priceToShown(typedPrice)}
                  min={0}
                  max={MAX_PRICE}
                  step={0.01}
                  decimals={3}
                  suffix={priceUnit()}
                  onChange={(shown) => changePrice(priceFromShown(shown))}
                />
              )}
              <span title={tr("Nur nötig, wenn das Auto weder Durchfluss noch Luftmasse meldet.")}>
                <NumberInput
                  label={tu("Hubraum")}
                  value={engine.displacement}
                  min={0}
                  max={8}
                  step={0.1}
                  decimals={1}
                  disabled={locked}
                  suffix={tr(" l Hubraum").trim()}
                  onChange={(displacement) => changeEngine({ displacement })}
                />
              </span>
            </div>
            <div className="hint trip-price-note">{note}</div>
          </div>
          <div className="trip-eco">
            <ScoreRing
              size={190}
              score={eco ? eco.score : -1}
              caption={tr("Fahrstil")}
              subcaption={eco ? eco.caption : tr("noch keine Fahrt")}
            />
            {eco?.text ? <div className="hint trip-eco-text">{eco.text}</div> : null}
          </div>
        </div>
      </Card>

      <div className="trip-tiles">
        <StatTile icon="route" caption={tr("Strecke")} value={s ? amount(s.distanceKm, "km", s.distanceKm < 10 ? 2 : 1) : undefined} unit={s ? shownUnit("km") : undefined} />
        <StatTile
          icon="fuel"
          caption={tr("Verbrauch im Schnitt")}
          value={s ? consumptionNumber(s.averageLitresPer100Km) : undefined}
          unit={s ? consumptionUnit() : undefined}
        />
        <StatTile
          icon="fuel"
          caption={t("caruspex::LivePage", "Verbrauch im Zeitfenster")}
          value={(() => {
            const l100 = kmPerLToLitresPer100Km(timeWindowKmPerL);
            return l100 !== null ? consumptionNumber(l100) : undefined;
          })()}
          unit={kmPerLToLitresPer100Km(timeWindowKmPerL) !== null ? consumptionUnit() : undefined}
        />
        <StatTile icon="fuel" caption={tr("Kraftstoff verbraucht")} value={s ? num(toShown(s.fuelLitres, "l"), 2) : undefined} unit={s ? shownUnit("l") : undefined} />
        <StatTile icon="file" caption={tr("Kosten")} value={s ? (price > 0 ? moneyNumber(s.cost) : "--") : undefined} unit={s ? currencySign() : undefined} />
        <StatTile
          icon="leaf"
          caption={tr("CO₂")}
          value={s ? (s.co2GramsPerKm > 0 ? amount(s.co2GramsPerKm, "g/km") : "--") : undefined}
          unit={s ? shownUnit("g/km") : undefined}
          note={s ? tr("%1 kg gesamt", num(s.co2Kg, 2)) : undefined}
        />
        <StatTile icon="gauge" caption={tr("Tempo im Schnitt")} value={s ? amount(s.averageSpeedKmh, "km/h") : undefined} unit={s ? shownUnit("km/h") : undefined} />
        <StatTile icon="zap" caption={tr("Höchsttempo")} value={s ? amount(s.maxSpeedKmh, "km/h") : undefined} unit={s ? shownUnit("km/h") : undefined} />
        <StatTile
          icon="clock"
          caption={tr("Leerlauf")}
          value={s ? num(s.idleShare * 100, 0) : undefined}
          unit={s ? "%" : undefined}
          state={s ? (s.idleShare > 0.25 ? "var(--warn)" : "var(--good)") : undefined}
          note={s && s.idleLitresPerHour > 0 ? tr("%1 im Stand", quantity(s.idleLitresPerHour, "l/h", 2)) : undefined}
        />
      </div>

      <LifetimeCard />
    </Page>
  );
}

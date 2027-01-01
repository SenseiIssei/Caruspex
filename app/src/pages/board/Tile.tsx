// One value on a board: a number, a round gauge, a bar or the last minute as
// a line. It draws only when what it shows changes.
import { memo, useEffect, useState } from "react";
import type { LiveRow } from "../../api";
import { Gauge } from "../../components/Gauge";
import { KklSource } from "../../components/KklSource";
import { localeNumber, translator } from "../../i18n";
import { usePageActive } from "../../lib/hooks";
import { outside, type Limit } from "../../lib/limits";
import { NO_NUMBER, notANumber } from "../../lib/ownText";
import { shownRange, shownText, shownUnit, tooMuch, toShown, useUnits } from "../../lib/units";
import { HISTORY_SECONDS, History, refName, type BoardTile } from "../../state/boards";
import { useActiveCar } from "../../state/carAccess";
import { FUEL_BELOW_EMPTY_PERCENT_KEY, isDerivedKey } from "../../state/derivedValues";
import { COMBINED_FUEL_REF, FUEL_LEVEL_PID, evalCombinedFuelState } from "./fuelTile";
import { useLimits } from "../../state/liveLimits";
import { useLive } from "../../state/liveView";
import { live, liveFrames } from "../../state/session";
import type { BoardValue } from "./values";

const tr = translator("caruspex::BoardPage");

// As many places as the value needs to be told apart, and no more: a last
// digit that never stands still helps nobody.
export function placesOf(value: number, range?: readonly [number, number], unit?: string): number {
  const span = range ? range[1] - range[0] : Math.abs(value) * 4;
  // A count, as the number of stored codes: "2", not "2.0".
  if (unit === "" && span > 5 && Number.isInteger(value)) return 0;
  return span <= 5 ? 2 : span <= 30 ? 1 : 0;
}

// What is on the tile, as one string: the same picture is not drawn again.
// The range is the one shown, the limit in the unit of the car.
function pictureOf(row: LiveRow | undefined, range: BoardValue["range"], limit: Limit | undefined, needsNumber: boolean): string {
  // A built-in calculated value is blank without what it is worked out from.
  if (!row || (isDerivedKey(row.pid) && row.text && !row.text.trim())) return "";
  if (row.text) return `t${needsNumber && notANumber(row) ? NO_NUMBER : shownText(row.text, row.unit)}`;
  if (!needsNumber && tooMuch(row.value, row.unit)) return "m";
  const value = toShown(row.value, row.unit, row.name);
  const places = placesOf(value, range, row.unit);
  const warn = row.warn || (limit !== undefined && outside(row.value, limit) !== null);
  return `${warn ? "w" : "n"}${places}${value.toFixed(places)}`;
}

const W = 300;
const H = 60;

// The lines of a page by live key. They outlive the tiles, which are built
// anew for editing and for another board.
export type Histories = Map<number, History>;

function Line({ liveKey, range, histories }: { liveKey: number; range?: readonly [number, number]; histories: Histories }) {
  const active = usePageActive();
  let history = histories.get(liveKey);
  if (!history) histories.set(liveKey, (history = new History()));
  const [, draw] = useState(0);
  useEffect(() => {
    if (!active) return;
    const take = () => {
      const row = live.get(liveKey);
      if (row && !row.text && history.add(row.time, row.value)) draw((n) => n + 1);
    };
    take();
    return liveFrames.subscribe([liveKey], take);
  }, [active, liveKey, history]);

  const { times, values } = history;
  let d = "";
  if (times.length > 1) {
    const now = times[times.length - 1]!;
    let lo = Math.min(...values);
    let hi = Math.max(...values);
    // A quiet value is a quiet line: at least a twentieth of its scale.
    const least = range ? (range[1] - range[0]) / 20 : Math.max(Math.abs(hi) / 20, 0.01);
    if (hi - lo < least) {
      const mid = (lo + hi) / 2;
      lo = mid - least / 2;
      hi = mid + least / 2;
    }
    times.forEach((t, i) => {
      const x = W - ((now - t) / HISTORY_SECONDS) * W;
      const y = H - 3 - ((values[i]! - lo) / (hi - lo)) * (H - 6);
      d += `${i ? "L" : "M"}${x.toFixed(1)} ${y.toFixed(1)}`;
    });
  }
  return (
    <div className="board-line" aria-hidden>
      <svg viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="none">
        {d ? <path className="area" d={`${d}L${W} ${H}L${(W - ((times[times.length - 1]! - times[0]!) / HISTORY_SECONDS) * W).toFixed(1)} ${H}Z`} /> : null}
        <path className="line" d={d} />
      </svg>
      <div className="board-ends">
        <span>{tr("vor %1 s", HISTORY_SECONDS)}</span>
        <span>{tr("jetzt")}</span>
      </div>
    </div>
  );
}

type TileProps = { tile: BoardTile; value?: BoardValue; missing?: string; histories: Histories; waiting?: string };

function ValueTile({ tile, value, missing, histories, waiting }: TileProps) {
  useUnits();
  const limit = useLimits()[value?.key ?? -1];
  const range = value?.range && shownRange(value.range[0], value.range[1], value.unit, value.name);
  const picture = useLive([value?.key ?? -1], (row) => pictureOf(row, range, limit, tile.form !== "number"))[0]!;
  const name = value?.name ?? refName(tile.value);
  if (!value || missing) {
    return (
      <>
        <div className="board-name">{name}</div>
        <div className="board-missing">{missing ?? tr("Nicht verfügbar")}</div>
      </>
    );
  }
  // What to say while the value has not come yet, instead of two dashes.
  if (waiting && (picture === "" || picture.trim() === "t")) {
    return (
      <>
        <div className="board-name">{name}</div>
        <div className="board-missing">{waiting}</div>
      </>
    );
  }
  const text = picture.startsWith("t") ? picture.slice(1) : null;
  const much = picture === "m";
  const read = picture !== "" && !much && text === null;
  const places = read ? Number(picture[1]) : 0;
  const number = read ? Number(picture.slice(2)) : null;
  const unit = shownUnit(value.unit, value.name);
  const warn = value.warn?.map((v) => toShown(v, value.unit, value.name));
  const figures = much ? tooMuch(0, value.unit) ?? "--" : number === null ? "--" : localeNumber(number, places);
  const form = tile.form === "round" || tile.form === "bar" ? (range ? tile.form : "number") : tile.form;

  if (form === "round" && text === null) {
    return (
      <>
        <div className={read && picture[0] === "w" ? "board-name warn" : "board-name"} aria-hidden>
          {name}
        </div>
        <KklSource pid={value.key} />
        <Gauge title={name} unit={unit} min={range![0]} max={range![1]} value={number} decimals={places} warnFrom={warn?.[0]} warnTo={warn?.[1]} size={200} />
      </>
    );
  }
  return (
    <>
      <div className="board-name">{name}</div>
      <KklSource pid={value.key} />
      <div className={`board-number num${text !== null ? " text" : figures.length > 6 ? " long" : ""}${read && picture[0] === "w" ? " warn" : ""}`}>
        <span>{text ?? figures}</span>
        {text === null ? <small className="ltr">{unit}</small> : null}
      </div>
      {form === "bar" && range ? (
        <div aria-hidden>
          <div className={`board-bar${read && picture[0] === "w" ? " warn" : ""}`}>
            <i style={{ width: `${number === null ? 0 : Math.max(0, Math.min(100, ((number - range[0]) / (range[1] - range[0])) * 100))}%` }} />
          </div>
          <div className="board-ends num">
            <span>{localeNumber(range[0], placesOf(range[0], range, value.unit))}</span>
            <span>{localeNumber(range[1], placesOf(range[1], range, value.unit))}</span>
          </div>
        </div>
      ) : null}
      {form === "history" && text === null ? <Line liveKey={value.key} range={value.range} histories={histories} /> : null}
    </>
  );
}

const wholeFuelRow = (row: LiveRow | undefined): LiveRow | undefined => row;

// The optional fuel tile reads the limits of the active car straight from the
// Garage. Other tiles keep drawing only when their picture changes.
function FuelTile(props: TileProps) {
  useUnits();
  const { value, missing } = props;
  const car = useActiveCar();
  const rows = useLive([FUEL_LEVEL_PID, FUEL_BELOW_EMPTY_PERCENT_KEY], wholeFuelRow);
  const state = evalCombinedFuelState(rows[0], rows[1], car);
  if (!value || missing || state.kind === "normal") return <ValueTile {...props} />;

  const range = value.range && shownRange(value.range[0], value.range[1], value.unit, value.name);
  const shown = toShown(state.kind === "above-stops" ? state.top : state.row.value, "%", value.name);
  const text = localeNumber(shown, placesOf(shown, range, "%"));
  const display = state.kind === "above-stops" ? "> " + text : state.kind === "below-reliable" ? text + " ?" : text;
  const css = state.kind === "below-empty" ? " below-empty" : state.kind === "below-reliable" ? " below-trusted" : "";
  return (
    <>
      <div className="board-name">{value.name}</div>
      <div className={"board-number num" + css}>
        <span>{display}</span>
        <small className="ltr">{shownUnit("%", value.name)}</small>
      </div>
    </>
  );
}

export const Tile = memo(function Tile(props: TileProps) {
  return props.tile.value === COMBINED_FUEL_REF ? <FuelTile {...props} /> : <ValueTile {...props} />;
});

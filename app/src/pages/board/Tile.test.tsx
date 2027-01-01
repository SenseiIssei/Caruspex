// Written by David Lang for issue 421. Tile display states: numeric, text on number tile, text on numeric-only
// tiles (#), missing (-), never read (--) and invalid (#).
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { CalibrationCurveConfig, LiveRow } from "../../api";
import { language, setLanguage } from "../../i18n";
import { unitsStore } from "../../lib/units";
import type { BoardTile } from "../../state/boards";
import { live } from "../../state/session";

vi.mock("../../lib/store", async (original) => ({
  ...(await original<typeof import("../../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));
vi.mock("../../state/liveView", () => ({
  useLive: <T,>(keys: readonly number[], pick: (row: LiveRow | undefined) => T): readonly T[] =>
    keys.map((k) => pick(live.get(k))),
}));

import { placesOf, Tile, type Histories } from "./Tile";
import type { BoardValue } from "./values";

const KEY = 0x20_0100;

const VALUE: BoardValue = {
  ref: "own:test",
  key: KEY,
  name: "Mode",
  unit: "%",
  group: "Own values",
  range: [0, 100],
};

function row(patch: Partial<LiveRow>): LiveRow {
  return {
    pid: KEY,
    name: "Mode",
    unit: "%",
    text: "",
    value: 0,
    warn: false,
    time: 1,
    displayMin: 0,
    displayMax: 100,
    ...patch,
  };
}

function renderTile(form: BoardTile["form"], liveRow?: LiveRow): string {
  live.clear();
  if (liveRow) live.set(KEY, liveRow);
  const histories: Histories = new Map();
  const tile: BoardTile = { value: VALUE.ref, form, size: "small" };
  return renderToStaticMarkup(<Tile tile={tile} value={VALUE} histories={histories} />);
}

afterEach(() => {
  live.clear();
});

describe("Tile", () => {
  it("shows text on a number tile and # on numeric-only tiles", () => {
    const textRow = row({ text: "Idle", value: 0 });

    const numHtml = renderTile("number", textRow);
    expect(numHtml).toContain("<span>Idle</span>");
    expect(numHtml).not.toContain("<span>#</span>");

    for (const form of ["round", "bar", "history"] as const) {
      const html = renderTile(form, textRow);
      expect(html, form).toContain("<span>#</span>");
      expect(html, form).not.toContain("<span>Idle</span>");
    }
  });

  it("shows -- before the first reading, - for no data and # for invalid data", () => {
    expect(renderTile("number")).toContain("<span>--</span>");
    const missingRow = row({ text: "-", reason: "No value.", value: 0 });
    const missingHtml = renderTile("number", missingRow);
    expect(missingHtml).toContain("<span>-</span>");
    expect(missingHtml).not.toContain("<span>#</span>");

    const invalidRow = row({ text: "#", reason: "Division by zero.", value: 0 });
    for (const form of ["number", "round", "bar", "history"] as const) {
      const html = renderTile(form, invalidRow);
      expect(html, form).toContain("<span>#</span>");
      expect(html, form).not.toContain("<span>--</span>");
    }
  });

  // The backend sends an empty text as a no-break space.
  it("never renders empty text '' as 0", () => {
    const emptyText = row({ text: "\u00a0", value: 0 });
    const numHtml = renderTile("number", emptyText);
    expect(numHtml).toContain("<span>\u00a0</span>");
    expect(numHtml).not.toContain("<span>0</span>");
    expect(numHtml).not.toContain("<span>--</span>");

    const barHtml = renderTile("bar", emptyText);
    expect(barHtml).toContain("<span>#</span>");

    expect(renderTile("number", row({ pid: 0x60000000, text: "\u00a0", value: 0 }))).toContain("<span>--</span>");
  });

  it("makes a long number smaller, so that a mileage fits", () => {
    expect(renderTile("number", row({ value: 48213 }))).not.toContain(" long");
    expect(renderTile("number", row({ value: 148213 }))).toContain("board-number num long");
  });

  it("shows a count without decimals and a measured value with them", () => {
    expect(placesOf(2, [0, 20], "")).toBe(0);
    expect(placesOf(2, [0, 20], "V")).toBe(1);
    expect(placesOf(14.7, [10, 20], "")).toBe(1);
    // Lambda has no unit either.
    expect(placesOf(1, [0, 2], "")).toBe(2);
  });
});

it("shows a count without decimals and a ratio with them", () => {
  expect(placesOf(2, [0, 20], "")).toBe(0);
  expect(placesOf(1, [0, 2], "")).toBe(2);
  expect(placesOf(0.94, [0, 2], "")).toBe(2);
  expect(placesOf(12.5, [0, 20], "")).toBe(1);
  expect(placesOf(12, [8, 20], "V")).toBe(1);
});
import {
  FUEL_BELOW_EMPTY_PERCENT_KEY,
} from "../../state/derivedValues";
import { COMBINED_FUEL_REF, FUEL_LEVEL_PID, findFuelTrustedRange, trustedRangeOf } from "./fuelTile";

describe("Combined fuel tile (#542)", () => {
  const fuelVal: BoardValue = {
    ref: COMBINED_FUEL_REF,
    key: FUEL_LEVEL_PID,
    pid: FUEL_LEVEL_PID,
    name: "Fuel level with below empty",
    unit: "%",
    group: "Calculated values",
    range: [0, 100],
  };

  it("shows normal fuel above empty, red below 0, yellow+? below trusted range, and > top above trusted range", () => {
    const histories: Histories = new Map();
    const tile: BoardTile = { value: COMBINED_FUEL_REF, form: "number", size: "small" };

    // Normal in-range
    live.clear();
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 50, unit: "%" }));
    let html = renderToStaticMarkup(<Tile tile={tile} value={fuelVal} histories={histories} trustedRange={{ range: [5, 95] }} />);
    expect(html).toContain("<span>50</span>");
    expect(html).not.toContain("below-empty");
    expect(html).not.toContain("below-trusted");

    // Above trusted range -> "> 95"
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 98, unit: "%", trustedTop: 95 }));
    html = renderToStaticMarkup(<Tile tile={tile} value={fuelVal} histories={histories} trustedRange={{ range: [5, 95] }} />);
    expect(html).toContain("&gt; 95");
    expect(html).not.toContain("below-trusted");

    // Below trusted range (not below empty) -> yellow + "?"
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 3, unit: "%" }));
    html = renderToStaticMarkup(<Tile tile={tile} value={fuelVal} histories={histories} trustedRange={{ range: [5, 95] }} />);
    expect(html).toContain("below-trusted");
    expect(html).toContain("3 ?");

    // Below empty (< 0) wins over yellow below-trusted -> red
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 0, unit: "%" }));
    live.set(FUEL_BELOW_EMPTY_PERCENT_KEY, row({ pid: FUEL_BELOW_EMPTY_PERCENT_KEY, value: -3, unit: "%" }));
    html = renderToStaticMarkup(<Tile tile={tile} value={fuelVal} histories={histories} trustedRange={{ range: [5, 95] }} />);
    expect(html).toContain("below-empty");
    expect(html).not.toContain("below-trusted");
    expect(html).toContain("-3");
  });

  it("keeps the trusted range in the sensor's x units and compares the value before the curve", () => {
    const cfg = {
      name: "fuel_level",
      x: { pack: "", request: "2216C1", name: "Sender", unit: "V" },
      trustedRange: [0.5, 4.5] as [number, number],
      collectors: { integratedRate: true, measuredSteps: true, referencePoints: true },
      outputUnit: "%",
      monotonic: "increasing",
      collect: false,
      rawCapture: false,
    };
    expect(trustedRangeOf(cfg)).toEqual({ range: [0.5, 4.5] });
    expect(trustedRangeOf({ ...cfg, trustedRange: null })).toBeNull();

    const histories: Histories = new Map();
    const tile: BoardTile = { value: COMBINED_FUEL_REF, form: "number", size: "small" };
    const trusted = trustedRangeOf({ ...cfg, trustedRange: [0.5, 4.5] });
    // Shown value is the calibrated 30 %, the value before the curve is 0.3 V: below 0.5 V.
    live.clear();
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 30, unit: "%", uncalibrated: 0.3 }));
    let html = renderToStaticMarkup(<Tile tile={tile} value={fuelVal} histories={histories} trustedRange={trusted} />);
    expect(html).toContain("below-trusted");
    expect(html).toContain("30 ?");

    // Before the curve 4.8 V, above 4.5 V: the worker sends 4.5 V through the curve, 95 %.
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 99, unit: "%", uncalibrated: 4.8, trustedTop: 95 }));
    html = renderToStaticMarkup(<Tile tile={tile} value={fuelVal} histories={histories} trustedRange={trusted} />);
    expect(html).toContain('<span>&gt; 95</span><small class="ltr">%</small>');

    // No trusted range: everything is trusted.
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 30, unit: "%", uncalibrated: 0.3 }));
    html = renderToStaticMarkup(<Tile tile={tile} value={fuelVal} histories={histories} trustedRange={null} />);
    expect(html).not.toContain("below-trusted");
  });

  it("shows the top of a voltage sensor as the worker put it through the reading's curve", () => {
    const cfg: CalibrationCurveConfig = {
      name: "fuel_level",
      x: { pack: "", request: "2216C1", name: "Sender", unit: "V" },
      trustedRange: [0.5, 4.5],
      collectors: { integratedRate: true, measuredSteps: true, referencePoints: true },
      outputUnit: "%",
      monotonic: "increasing",
      collect: false,
      rawCapture: false,
    };
    const histories: Histories = new Map();
    const tile: BoardTile = { value: COMBINED_FUEL_REF, form: "number", size: "small" };
    const trusted = findFuelTrustedRange([cfg], { request: "2216C1", name: "Sender", unit: "V", source: "", enabled: true });
    const render = () => renderToStaticMarkup(<Tile tile={tile} value={fuelVal} histories={histories} trustedRange={trusted} />);

    live.clear();
    // 4.5 V is between 3 V = 50 % and 5 V = 100 %: 87.5 %.
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 100, unit: "%", uncalibrated: 4.8, trustedTop: 87.5 }));
    let html = render();
    expect(html).toContain('<span>&gt; 88</span><small class="ltr">%</small>');
    expect(html).not.toContain("V</small>");

    // The worker could not put the top through the path (for example a missing
    // curve): invalid, never the sensor's 4.5 V.
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 100, unit: "%", uncalibrated: 4.8 }));
    html = render();
    expect(html).toContain("<span>#</span>");
    expect(html).not.toContain("&gt;");
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 100, unit: "%", uncalibrated: 4.8, trustedTop: Number.NaN }));
    expect(render()).toContain("<span>#</span>");

    // Comparison stays in x units: 3 V is inside 0.5 to 4.5 V although 90 % is not.
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 90, unit: "%", uncalibrated: 3 }));
    expect(render()).toContain("<span>90</span>");
  });

  it("converts the top to gallons as the displayed litre reading is converted", async () => {
    const before = { units: unitsStore.get(), language: language() };
    try {
      unitsStore.set({ system: "us", currency: "USD" });
      await setLanguage("en");
      const histories: Histories = new Map();
      const tile: BoardTile = { value: COMBINED_FUEL_REF, form: "number", size: "small" };
      const litreVal: BoardValue = { ...fuelVal, unit: "l", range: [0, 150] };
      const cfg: CalibrationCurveConfig = {
        name: "fuel_level",
        x: { pack: "", request: "012F", name: "Fuel", unit: "l" },
        trustedRange: [0, 75.70823568],
        collectors: { integratedRate: true, measuredSteps: true, referencePoints: true },
        outputUnit: "l",
        monotonic: "increasing",
        collect: false,
        rawCapture: false,
      };
      live.clear();

      // No curve: 75.708 litres are 20 US gallons.
      live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 80, unit: "l", trustedTop: 75.70823568 }));
      let html = renderToStaticMarkup(
        <Tile tile={tile} value={litreVal} histories={histories} trustedRange={findFuelTrustedRange([cfg])} />,
      );
      expect(html).toContain('<span>&gt; 20</span><small class="ltr">gal</small>');

      // A voltage curve to litres, then to gallons.
      const voltage = { ...cfg, x: { ...cfg.x, unit: "V" }, trustedRange: [0.5, 4.5] as [number, number] };
      live.set(
        FUEL_LEVEL_PID,
        row({ pid: FUEL_LEVEL_PID, value: 130, unit: "l", uncalibrated: 4.8, trustedTop: 30 * 3.785411784 }),
      );
      html = renderToStaticMarkup(
        <Tile tile={tile} value={litreVal} histories={histories} trustedRange={findFuelTrustedRange([voltage])} />,
      );
      expect(html).toContain('<span>&gt; 30</span><small class="ltr">gal</small>');

      unitsStore.set({ system: "metric", currency: "EUR" });
      html = renderToStaticMarkup(
        <Tile tile={tile} value={litreVal} histories={histories} trustedRange={findFuelTrustedRange([voltage])} />,
      );
      expect(html).toContain('<span>&gt; 114</span><small class="ltr">l</small>');
    } finally {
      unitsStore.set(before.units);
      await setLanguage(before.language);
    }
  });

});

import {
  DISTANCE_RESERVE_REMAINING_BELOW_EMPTY_KEY,
  DISTANCE_TO_EMPTY_KEY,
  FUEL_BELOW_EMPTY_KEY,
} from "../../state/derivedValues";
import { DTE_RESERVE_REF } from "./fuelTile";

describe("Optional distance to empty with reserve tile (#542)", () => {
  const dteVal: BoardValue = {
    ref: "pid:" + DISTANCE_TO_EMPTY_KEY,
    key: DISTANCE_TO_EMPTY_KEY,
    name: "Range",
    unit: "km",
    group: "Calculated values",
  };
  const reserveVal: BoardValue = { ...dteVal, ref: DTE_RESERVE_REF, name: "Distance to empty with reserve" };

  it("turns red with the reserve distance below empty, and stays blank when the reserve is unknown", () => {
    const histories: Histories = new Map();
    const tile: BoardTile = { value: DTE_RESERVE_REF, form: "number", size: "small" };
    const render = () => renderToStaticMarkup(<Tile tile={tile} value={reserveVal} histories={histories} />);

    live.clear();
    live.set(DISTANCE_TO_EMPTY_KEY, row({ pid: DISTANCE_TO_EMPTY_KEY, value: 120, unit: "km" }));
    live.set(FUEL_BELOW_EMPTY_KEY, row({ pid: FUEL_BELOW_EMPTY_KEY, value: 0, unit: "l" }));
    let html = render();
    expect(html).toContain("120");
    expect(html).not.toContain("below-empty");

    live.set(FUEL_BELOW_EMPTY_KEY, row({ pid: FUEL_BELOW_EMPTY_KEY, value: -1.5, unit: "l" }));
    live.set(DISTANCE_RESERVE_REMAINING_BELOW_EMPTY_KEY, row({ pid: DISTANCE_RESERVE_REMAINING_BELOW_EMPTY_KEY, value: 25, unit: "km" }));
    html = render();
    expect(html).toContain("below-empty");
    expect(html).toContain("<span>25</span>");
    expect(html).toContain("board-below-note");

    live.delete(DISTANCE_RESERVE_REMAINING_BELOW_EMPTY_KEY);
    html = render();
    expect(html).toContain("below-empty");
    expect(html).toContain("<span></span>");
    expect(html).not.toContain("120");
    expect(html).toContain("board-below-note");
  });

  it("leaves the normal distance to empty tile and the normal fuel level tile as they are", () => {
    const histories: Histories = new Map();
    const dte: BoardTile = { value: dteVal.ref, form: "number", size: "small" };
    const fuelVal: BoardValue = { ref: "pid:47", key: FUEL_LEVEL_PID, pid: FUEL_LEVEL_PID, name: "Fuel level", unit: "%", group: "Engine", range: [0, 100] };
    const fuel: BoardTile = { value: fuelVal.ref, form: "number", size: "small" };

    live.clear();
    live.set(DISTANCE_TO_EMPTY_KEY, row({ pid: DISTANCE_TO_EMPTY_KEY, value: 120, unit: "km" }));
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 0, unit: "%" }));
    const render = () => [
      renderToStaticMarkup(<Tile tile={dte} value={dteVal} histories={histories} />),
      renderToStaticMarkup(<Tile tile={fuel} value={fuelVal} histories={histories} />),
    ];
    const before = render();

    live.set(FUEL_BELOW_EMPTY_KEY, row({ pid: FUEL_BELOW_EMPTY_KEY, value: -1.5, unit: "l" }));
    live.set(FUEL_BELOW_EMPTY_PERCENT_KEY, row({ pid: FUEL_BELOW_EMPTY_PERCENT_KEY, value: -2, unit: "%" }));
    live.set(DISTANCE_RESERVE_REMAINING_BELOW_EMPTY_KEY, row({ pid: DISTANCE_RESERVE_REMAINING_BELOW_EMPTY_KEY, value: 25, unit: "km" }));
    const after = render();
    expect(after).toEqual(before);
    expect(after[0]).toContain("120");
    expect(after[0]).not.toContain("below-empty");
    expect(after[1]).not.toContain("below-empty");
    expect(after[1]).not.toContain("board-below-note");
  });
});

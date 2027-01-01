// Written by David Lang for issue 421. Tile display states: numeric, text on number tile, text on numeric-only
// tiles (#), missing (-), never read (--) and invalid (#).
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { LiveRow } from "../../api";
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
import { FUEL_BELOW_EMPTY_PERCENT_KEY } from "../../state/derivedValues";
import { COMBINED_FUEL_REF, FUEL_LEVEL_PID } from "./fuelTile";

describe("Optional fuel tile with below empty (#542)", () => {
  const fuelVal: BoardValue = {
    ref: COMBINED_FUEL_REF,
    key: FUEL_LEVEL_PID,
    pid: FUEL_LEVEL_PID,
    name: "Fuel level with below empty",
    unit: "%",
    group: "Calculated values",
    range: [0, 100],
  };
  const tile: BoardTile = { value: COMBINED_FUEL_REF, form: "number", size: "small" };
  const histories: Histories = new Map();
  const render = (value: BoardValue = fuelVal) =>
    renderToStaticMarkup(<Tile tile={tile} value={value} histories={histories} />);
  const points = { fuelGaugeStopsAtShown: 90, fuelReliableFromShown: 10 };

  it("shows the normal level, > N above gauge-stops-at, yellow ? below reliable-from, and red below empty", () => {
    live.clear();
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 50, unit: "%", ...points }));
    let html = render();
    expect(html).toContain("<span>50</span>");
    expect(html).not.toContain("below-empty");
    expect(html).not.toContain("below-trusted");

    // Above the forwarded "gauge stops at" point: "> N", N being that point.
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 96, unit: "%", ...points }));
    html = render();
    expect(html).toContain('<span>&gt; 90</span><small class="ltr">%</small>');

    // Below the forwarded "reliable from" point: yellow with "?".
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 6, unit: "%", ...points }));
    html = render();
    expect(html).toContain("below-trusted");
    expect(html).toContain("6 ?");

    // Below empty wins over yellow.
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 0, unit: "%", ...points }));
    live.set(FUEL_BELOW_EMPTY_PERCENT_KEY, row({ pid: FUEL_BELOW_EMPTY_PERCENT_KEY, value: -3, unit: "%" }));
    html = render();
    expect(html).toContain("below-empty");
    expect(html).not.toContain("below-trusted");
    expect(html).toContain("-3");
  });

  it("compares the shown level with the points as the worker forwarded them through the curve", () => {
    // A voltage sender: 0.5 V = 0 %, 4.5 V = 87.5 %. The worker forwards the
    // points, so the tile sees 87.5 and compares the shown 95 % with it.
    live.clear();
    live.set(
      FUEL_LEVEL_PID,
      row({ pid: FUEL_LEVEL_PID, value: 95, unit: "%", fuelGaugeStopsAtShown: 87.5, fuelReliableFromShown: 0 }),
    );
    expect(render()).toContain('<span>&gt; 88</span><small class="ltr">%</small>');

    // Only "reliable from" is set: no "> N" state, yellow below it.
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 95, unit: "%", fuelReliableFromShown: 10 }));
    expect(render()).toContain("<span>95</span>");
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 4, unit: "%", fuelReliableFromShown: 10 }));
    expect(render()).toContain("4 ?");
  });

  it("shows the normal level and red below empty when there are no forwarded points", () => {
    live.clear();
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 2, unit: "%" }));
    let html = render();
    expect(html).toContain("<span>2</span>");
    expect(html).not.toContain("below-trusted");
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 100, unit: "%" }));
    html = render();
    expect(html).toContain("<span>100</span>");
    expect(html).not.toContain("&gt;");

    live.set(FUEL_BELOW_EMPTY_PERCENT_KEY, row({ pid: FUEL_BELOW_EMPTY_PERCENT_KEY, value: -2, unit: "%" }));
    html = render();
    expect(html).toContain("below-empty");
    expect(html).toContain("-2");
  });

  it("keeps showing the below-empty count when the fuel level read fails", () => {
    live.clear();
    live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value: 0, unit: "%", text: "unavailable", ...points }));
    live.set(FUEL_BELOW_EMPTY_PERCENT_KEY, row({ pid: FUEL_BELOW_EMPTY_PERCENT_KEY, value: -4, unit: "%" }));
    const html = render();
    expect(html).toContain("below-empty");
    expect(html).toContain("-4");
  });

  it("converts the forwarded point to gallons as the displayed litre level is converted", async () => {
    const before = { units: unitsStore.get(), language: language() };
    try {
      unitsStore.set({ system: "us", currency: "USD" });
      await setLanguage("en");
      const litreVal: BoardValue = { ...fuelVal, unit: "l", range: [0, 150] };
      live.clear();
      live.set(
        FUEL_LEVEL_PID,
        row({ pid: FUEL_LEVEL_PID, value: 80, unit: "l", fuelGaugeStopsAtShown: 75.70823568 }),
      );
      expect(render(litreVal)).toContain('<span>&gt; 20</span><small class="ltr">gal</small>');
      unitsStore.set({ system: "metric", currency: "EUR" });
      expect(render(litreVal)).toContain('<span>&gt; 76</span><small class="ltr">l</small>');
    } finally {
      unitsStore.set(before.units);
      await setLanguage(before.language);
    }
  });
});

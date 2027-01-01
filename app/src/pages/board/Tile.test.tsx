// Written by David Lang for issue 421. Tile display states: numeric, text on number tile, text on numeric-only
// tiles (#), missing (-), never read (--) and invalid (#).
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { GarageCar, LiveRow } from "../../api";
import { FUEL_BELOW_EMPTY_PERCENT_KEY } from "../../state/derivedValues";
import { garageStore } from "../../state/garage";
import { session } from "../../state/session";
import { COMBINED_FUEL_REF, FUEL_LEVEL_PID } from "./fuelTile";
import type { BoardTile } from "../../state/boards";
import { live } from "../../state/session";

vi.mock("../../lib/store", async (original) => ({
  ...(await original<typeof import("../../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));
// The same reads as the app, without the subscription that a static rendering cannot make.
vi.mock("../../state/carAccess", async (original) => {
  const actual = await original<typeof import("../../state/carAccess")>();
  return { ...actual, useActiveCar: actual.activeCar };
});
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
  const VIN = "WVWZZZ1JZ2W000001";
  const OTHER = "WVWZZZ1JZ2W000002";
  const car = (vin: string, stops?: number, reliable?: number): GarageCar => ({
    vin,
    name: "",
    description: "",
    bodyStyle: 0,
    note: "",
    firstSeen: "2026-12-01T10:00:00",
    lastSeen: "2026-12-01T10:00:00",
    checks: [],
    trips: [],
    fuel: [],
    services: [],
    ...(stops !== undefined ? { "fuel_gauge_stops_at_percent:012F": stops } : {}),
    ...(reliable !== undefined ? { "fuel_reliable_from_percent:012F": reliable } : {}),
  });
  const limits = (stops?: number, reliable?: number) => garageStore.set({ cars: [car(VIN, stops, reliable), car(OTHER, 60, 40)], loaded: true });
  const render = () => renderToStaticMarkup(<Tile tile={tile} value={fuelVal} histories={histories} />);
  const level = (value: number, patch: Partial<LiveRow> = {}) => live.set(FUEL_LEVEL_PID, row({ pid: FUEL_LEVEL_PID, value, unit: "%", ...patch }));
  const below = (value: number) => live.set(FUEL_BELOW_EMPTY_PERCENT_KEY, row({ pid: FUEL_BELOW_EMPTY_PERCENT_KEY, value, unit: "%" }));
  const normal = (value: string) => {
    const html = render();
    expect(html).toContain("<span>" + value + "</span>");
    expect(html).not.toContain("below-trusted");
    expect(html).not.toContain("below-empty");
    expect(html).not.toContain("&gt;");
  };

  beforeEach(() => {
    saved = { cars: garageStore.get().cars, loaded: garageStore.get().loaded, carId: session.get().carId, vin: session.get().vin };
    live.clear();
    session.set({ carId: VIN, vin: VIN });
    limits();
  });
  let saved: { cars: GarageCar[]; loaded: boolean; carId: string; vin: string };
  afterEach(() => {
    garageStore.set({ cars: saved.cars, loaded: saved.loaded });
    session.set({ carId: saved.carId, vin: saved.vin });
  });

  it("shows both states from the Garage of the active car", () => {
    limits(90, 10);
    level(50);
    normal("50");
    level(96);
    expect(render()).toContain('<span>&gt; 90</span><small class="ltr">%</small>');
    level(90);
    expect(render()).toContain('<span>&gt; 90</span><small class="ltr">%</small>');
    level(89);
    normal("89");
    level(10);
    normal("10");
    level(6);
    expect(render()).toContain("below-trusted");
    expect(render()).toContain("6 ?");

    // Another car of the Garage has its own limits.
    session.set({ carId: OTHER, vin: OTHER });
    level(65);
    expect(render()).toContain('<span>&gt; 60</span><small class="ltr">%</small>');
    level(30);
    expect(render()).toContain("30 ?");
  });

  it("uses only \"the gauge stops at\" when only that is set", () => {
    limits(90, undefined);
    level(96);
    expect(render()).toContain('<span>&gt; 90</span><small class="ltr">%</small>');
    level(4);
    normal("4");
  });

  it("uses only \"reliable from\" when only that is set", () => {
    limits(undefined, 10);
    level(4);
    expect(render()).toContain("below-trusted");
    expect(render()).toContain("4 ?");
    level(99);
    normal("99");
  });

  it("shows the normal level and red below empty when neither is set", () => {
    level(2);
    normal("2");
    level(100);
    normal("100");
    below(-2);
    expect(render()).toContain("below-empty");
    expect(render()).toContain("<span>-2</span>");
  });

  it("takes 0 as a value, and leaves out the state of an invalid value", () => {
    limits(0, 0);
    level(0);
    expect(render()).toContain('<span>&gt; 0</span><small class="ltr">%</small>');
    limits(90, 0);
    level(0);
    normal("0");

    for (const bad of [-1, 100, Number.NaN, Number.POSITIVE_INFINITY, "10" as unknown as number]) {
      limits(bad, 20);
      level(96);
      normal("96");
      level(6);
      expect(render()).toContain("6 ?");
      limits(90, bad);
      level(6);
      normal("6");
      level(96);
      expect(render()).toContain('<span>&gt; 90</span>');
    }
  });

  it("puts red below empty before the other states, also when the fuel level read fails", () => {
    limits(90, 10);
    level(6);
    below(-3);
    expect(render()).toContain("below-empty");
    expect(render()).not.toContain("below-trusted");
    expect(render()).toContain("<span>-3</span>");
    level(0, { text: "unavailable" });
    expect(render()).toContain("<span>-3</span>");

    live.delete(FUEL_BELOW_EMPTY_PERCENT_KEY);
    expect(render()).not.toContain("below-empty");
    expect(render()).not.toContain("below-trusted");
    live.delete(FUEL_LEVEL_PID);
    expect(render()).toContain("<span>--</span>");
  });

  it("follows a changed value in the Garage and leaves the normal fuel tile as it is", () => {
    limits(87.5);
    level(95);
    expect(render()).toContain('<span>&gt; 88</span><small class="ltr">%</small>');
    limits(97.5);
    normal("95");
    limits(90, 10);
    const normalTile: BoardTile = { value: "pid:47", form: "number", size: "small" };
    const html = renderToStaticMarkup(<Tile tile={normalTile} value={{ ...fuelVal, ref: "pid:47" }} histories={histories} />);
    expect(html).toContain("<span>95</span>");
    limits();
    normal("95");
  });
});

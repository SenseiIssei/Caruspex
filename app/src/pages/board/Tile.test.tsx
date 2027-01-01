// Written by David Lang for issue 421. Tile display states: numeric, text on number tile, text on numeric-only
// tiles (#), missing (-), never read (--) and invalid (#).
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { LiveRow } from "../../api";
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

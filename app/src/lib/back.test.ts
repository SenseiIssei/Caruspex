// The history entries behind the back gesture. A small stand-in for the
// browser's history: go() answers later with a popstate, like the real one.
import { beforeEach, describe, expect, it, vi } from "vitest";

type State = { depth: number } | null;
let entries: State[];
let at: number;
let pop: (e: { state: State }) => void;

const move = (by: number) => {
  at += by;
  pop({ state: entries[at]! });
};
// Turns of the event loop, not milliseconds: a busy machine is late.
const settle = async () => {
  for (let i = 0; i < 6; i++) await new Promise((r) => setTimeout(r, 0));
};

let back: typeof import("./back");
let nav: typeof import("../shell/nav");

beforeEach(async () => {
  entries = [null];
  at = 0;
  vi.resetModules();
  vi.stubGlobal("history", {
    get state() {
      return entries[at];
    },
    pushState(state: State) {
      entries = [...entries.slice(0, ++at), state];
    },
    go: (by: number) => setTimeout(() => move(by), 0),
  });
  vi.stubGlobal("window", { addEventListener: (_: string, fn: typeof pop) => (pop = fn) });
  back = await import("./back");
  nav = await import("../shell/nav");
});

describe("going back", () => {
  it("closes the newest thing first and ends at the start of the history", async () => {
    const closed: string[] = [];
    const open = (name: string) => {
      const forget = back.addBackLayer(() => {
        closed.push(name);
        forget();
      });
    };
    open("menu");
    await settle();
    open("dialog");
    await settle();
    expect(at).toBe(2);
    move(-1);
    await settle();
    expect(closed).toEqual(["dialog"]);
    move(-1);
    await settle();
    expect(closed).toEqual(["dialog", "menu"]);
    expect(at).toBe(0);
  });

  it("gives the entry back when something closes by its own button", async () => {
    const close = vi.fn();
    const forget = back.addBackLayer(close);
    await settle();
    forget();
    await settle();
    expect(at).toBe(0);
    expect(close).not.toHaveBeenCalled();
  });

  it("keeps an entry for a dialog that stays open", async () => {
    back.addBackLayer(() => undefined);
    await settle();
    move(-1);
    await settle();
    expect(at).toBe(1);
  });

  it("moves nothing when one dialog follows another", async () => {
    const forget = back.addBackLayer(() => undefined);
    await settle();
    forget();
    back.addBackLayer(() => undefined);
    await settle();
    expect(at).toBe(1);
  });

  it("walks back through the pages to the start page", async () => {
    const page = () => nav.navStore.get().page;
    nav.navigate("faults");
    nav.navigate("live");
    await settle();
    expect(at).toBe(2);
    move(-1);
    await settle();
    expect(page()).toBe("faults");
    move(-1);
    await settle();
    expect(page()).toBe("start");
    expect(at).toBe(0);
  });

  it("has nothing left to go back to on the start page", async () => {
    nav.navigate("faults");
    nav.navigate("live");
    await settle();
    nav.navigate("start");
    await settle();
    expect(at).toBe(0);
  });

  it("does not grow when two pages take turns, nor without end", async () => {
    for (let i = 0; i < 10; i++) nav.navigate(i % 2 ? "live" : "faults");
    await settle();
    expect(at).toBeLessThanOrEqual(2);
    const pages = ["faults", "live", "health"] as const;
    for (let i = 0; i < 100; i++) nav.navigate(pages[i % 3]!);
    await settle();
    expect(at).toBeLessThanOrEqual(20);
  });
});

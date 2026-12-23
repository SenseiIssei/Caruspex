// Filling the screen: what it switches on goes off again, Escape belongs to
// a dialog first, and the screen stays on after the window was hidden.
import { afterEach, describe, expect, it, vi } from "vitest";

const target = () => {
  const handlers = new Map<string, Set<(e: unknown) => void>>();
  return {
    addEventListener: (type: string, fn: (e: unknown) => void) => void (handlers.get(type) ?? handlers.set(type, new Set()).get(type)!).add(fn),
    removeEventListener: (type: string, fn: (e: unknown) => void) => void handlers.get(type)?.delete(fn),
    fire: (type: string, e: unknown = {}) => [...(handlers.get(type) ?? [])].forEach((fn) => fn(e)),
    left: () => [...handlers.values()].reduce((n, set) => n + set.size, 0),
  };
};

async function setup(wakeLock: { request: () => Promise<unknown> }) {
  const classes = new Set<string>();
  const page = { dialog: null as object | null };
  const doc = {
    ...target(),
    visibilityState: "visible",
    documentElement: { classList: { add: (c: string) => classes.add(c), remove: (c: string) => classes.delete(c) } },
    querySelector: () => page.dialog,
  };
  const win = target();
  vi.stubGlobal("document", doc);
  vi.stubGlobal("window", win);
  vi.stubGlobal("navigator", { userAgent: "", maxTouchPoints: 0, wakeLock });
  const { fillScreen } = await import("./fullScreen");
  return { fillScreen, classes, page, doc, win };
}
const settled = () => new Promise((done) => setTimeout(done, 0));

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

describe("one page alone on the screen", () => {
  it("puts everything back at the end", async () => {
    const release = vi.fn();
    const { fillScreen, classes, doc, win } = await setup({ request: async () => ({ release }) });
    const end = fillScreen(() => undefined);
    await settled();
    expect(classes.has("full-screen")).toBe(true);
    end();
    expect(classes.size).toBe(0);
    expect(release).toHaveBeenCalledTimes(1);
    expect(win.left() + doc.left()).toBe(0);
  });

  it("leaves on Escape, but not while a dialog is open", async () => {
    const leave = vi.fn();
    const { fillScreen, page, win } = await setup({ request: async () => ({ release: () => undefined }) });
    const end = fillScreen(leave);
    page.dialog = {};
    win.fire("keydown", { key: "Escape" });
    expect(leave).not.toHaveBeenCalled();
    page.dialog = null;
    win.fire("keydown", { key: "a" });
    win.fire("keydown", { key: "Escape" });
    expect(leave).toHaveBeenCalledTimes(1);
    end();
  });

  it("keeps the screen on again after the window was hidden", async () => {
    const request = vi.fn(async () => ({ release: () => undefined }));
    const { fillScreen, doc } = await setup({ request });
    const end = fillScreen(() => undefined);
    doc.visibilityState = "hidden";
    doc.fire("visibilitychange");
    expect(request).toHaveBeenCalledTimes(1);
    doc.visibilityState = "visible";
    doc.fire("visibilitychange");
    expect(request).toHaveBeenCalledTimes(2);
    end();
  });

  it("gives a lock back that comes after the end", async () => {
    const release = vi.fn();
    let grant: (lock: unknown) => void = () => undefined;
    const { fillScreen } = await setup({ request: () => new Promise((done) => (grant = done)) });
    fillScreen(() => undefined)();
    grant({ release });
    await settled();
    expect(release).toHaveBeenCalledTimes(1);
  });
});

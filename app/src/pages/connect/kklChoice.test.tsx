// A KKL cable has no ELM327 to search for: the connection page offers it as a
// choice of its own and connects all pages over it.
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

const calls = vi.hoisted(() => [] as string[]);
const now = vi.hoisted(() => ({ mode: "cable" }));

// Rendering to text has no live store.
vi.mock("../../lib/store", async (original) => ({
  ...(await original<typeof import("../../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));
vi.mock("../../api", async (original) => ({
  ...(await original<object>()),
  call: (name: string) => {
    calls.push(name);
    return Promise.resolve(null);
  },
}));
vi.mock("../../shell/nav", async (original) => ({ ...(await original<object>()), navigate: (page: string) => calls.push(`page:${page}`) }));
vi.mock("./useAdapterChoice", async (original) => {
  const real = await original<typeof import("./useAdapterChoice")>();
  return { ...real, useAdapterChoice: (latest: never) => ({ ...real.useAdapterChoice(latest), ...now }) };
});

import { setProMode, settingsStore } from "../../state/session";
import ConnectPage from "../ConnectPage";
import type { ConnectLatest, Mode, StartConnect } from "./shared";
import { useConnection } from "./useConnection";

const page = (mode: string) => {
  now.mode = mode;
  return renderToStaticMarkup(<ConnectPage />);
};

beforeEach(() => {
  calls.length = 0;
  setProMode(false);
});

it("stands next to the other adapters, also for beginners", () => {
  const html = page("cable");
  expect(html).toContain("KKL-Kabel</button>");
  expect(html.indexOf("KKL-Kabel</button>")).toBeLessThan(html.indexOf("Lkw, Bus und weitere"));
});

it("says what the cable is and lets one choose its port", () => {
  const html = page("kkl");
  expect(html).toContain("USB-Kabel ohne ELM327");
  expect(html).toContain("Messwerte und Fehler des Motors auf allen Seiten");
  expect(html).toContain('aria-label="Anschluss"');
  expect(html).toContain("Verbinden</button>");
  expect(html).not.toContain("SAE J1939");
});

it("connects here, without another page or pro mode", () => {
  let start: StartConnect = () => {};
  function Probe({ mode }: { mode: Mode }) {
    const latest = { current: { mode, port: "/dev/ttyUSB0", connected: false, connecting: false } as ConnectLatest };
    start = useConnection(latest, (_search, go) => go()).startConnect;
    return null;
  }
  renderToStaticMarkup(<Probe mode="kkl" />);
  start();
  expect(calls.filter((name) => name.startsWith("open_"))).toEqual(["open_kkl_obd"]);
  // The button after a search that only found the echo of such a cable.
  renderToStaticMarkup(<Probe mode="cable" />);
  start({ mode: "kkl" });
  expect(calls.filter((name) => name.startsWith("open_"))).toEqual(["open_kkl_obd", "open_kkl_obd"]);
  expect(calls.filter((name) => name.startsWith("page:"))).toEqual([]);
  expect(settingsStore.get().values.proMode).toBe(false);
});

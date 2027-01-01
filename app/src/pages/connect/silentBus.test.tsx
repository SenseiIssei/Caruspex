// The button for a CAN stick on a silent bus: what it says and what goes to
// the backend are the same bit rate, and a truck does not get it.
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

const now = vi.hoisted(() => ({ truck: false, pro: false, calls: [] as [string, unknown][] }));

// Rendering to text has no live store.
vi.mock("../../lib/store", async (original) => ({
  ...(await original<typeof import("../../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));
vi.mock("../../api", async (original) => ({
  ...(await original<typeof import("../../api")>()),
  call: (name: string, args: unknown) => {
    now.calls.push([name, args]);
    return Promise.resolve(null);
  },
}));
vi.mock("../../state/session", async (original) => ({
  ...(await original<typeof import("../../state/session")>()),
  useProMode: () => now.pro,
}));
// Their explanations open in a document, which is not there either.
vi.mock("../../components/Term", () => ({ Term: () => null, TermStrip: () => null }));
vi.mock("./useAdapterChoice", async (original) => {
  const real = await original<typeof import("./useAdapterChoice")>();
  return { ...real, useAdapterChoice: (latest: never) => ({ ...real.useAdapterChoice(latest), truck: now.truck }) };
});
vi.mock("./useConnection", async (original) => {
  const real = await original<typeof import("./useConnection")>();
  return {
    ...real,
    useConnection: (latest: never, bluetooth: never) => ({ ...real.useConnection(latest, bluetooth), error: "Nothing can be heard", silentStick: "stick:COM5" }),
  };
});

import ConnectPage from "../ConnectPage";
import { SILENT_BUS_RATE, type ConnectLatest, type StartConnect } from "./shared";
import type * as Connection from "./useConnection";

const BUTTON = "Mit 500 kbit/s verbinden";
const ASK = "Auto fragen";
const REASONS = "Häufige Gründe: Zündung aus";

beforeEach(() => {
  now.truck = false;
  now.pro = false;
  now.calls = [];
});

it("offers a car the way on, instead of the usual reasons", () => {
  now.pro = true;
  const html = renderToStaticMarkup(<ConnectPage />);
  expect(html).toContain(BUTTON);
  expect(html).toContain("Nothing can be heard");
  expect(html).not.toContain(REASONS);
});

it("says the same without the words of the trade in simple mode", () => {
  const html = renderToStaticMarkup(<ConnectPage />);
  expect(html).toContain(ASK);
  expect(html).toContain("ist die Zündung an?");
  expect(html).not.toContain("Nothing can be heard");
  expect(html).not.toContain(BUTTON);
});

it("does not offer it with the truck option: that listens at the J1939 rates and asks nothing", () => {
  now.truck = true;
  const html = renderToStaticMarkup(<ConnectPage />);
  expect(html).not.toContain(BUTTON);
  expect(html).not.toContain(ASK);
  expect(html).toContain(REASONS);
});

it("asks at the bit rate the button names, whatever is set in the options", async () => {
  const { useConnection } = await vi.importActual<typeof Connection>("./useConnection");
  const latest = { current: { mode: "cable", canDevices: [], canIndex: 0, canAddress: "", canRate: 250000, canFd: false, truck: false, truckRate: 0, generation: null, year: 2020, connected: false, connecting: false } as unknown as ConnectLatest };
  let start: StartConnect = () => undefined;
  const Probe = () => {
    start = useConnection(latest, (_search, then) => then()).startConnect;
    return null;
  };
  renderToStaticMarkup(<Probe />);
  start({ mode: "can", canSpec: "stick:COM5", canRate: SILENT_BUS_RATE });
  const open = now.calls.find(([name]) => name === "open_can");
  expect(open?.[1]).toMatchObject({ spec: "stick:COM5@500000", truck: undefined });
  expect(BUTTON).toContain(`${SILENT_BUS_RATE / 1000} kbit/s`);
});

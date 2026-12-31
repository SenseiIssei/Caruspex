// A KKL cable where an adapter is expected (issue 605): the page says
// so and connects over it, before the attempt and after it.
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";
import type { ConnectHelp, SerialPortInfo } from "../../api";

const now = vi.hoisted(() => ({ help: null as unknown, ports: [] as unknown[], port: "" }));

// Rendering to text has no live store.
vi.mock("../../lib/store", async (original) => ({
  ...(await original<typeof import("../../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));
vi.mock("./useAdapterChoice", async (original) => {
  const real = await original<typeof import("./useAdapterChoice")>();
  return { ...real, useAdapterChoice: (latest: never) => ({ ...real.useAdapterChoice(latest), mode: "cable", ports: now.ports, port: now.port }) };
});
vi.mock("./useConnection", async (original) => {
  const real = await original<typeof import("./useConnection")>();
  return { ...real, useConnection: (latest: never, bluetooth: never) => ({ ...real.useConnection(latest, bluetooth), error: now.help ? "Only the echo" : null, help: now.help }) };
});

import { connectHelp } from "../../api/mock/advice";
import ConnectPage from "../ConnectPage";
import { maybeKklCable } from "./shared";

const BUTTON = "Über das KKL-Kabel verbinden";
const QUESTION = "Ist das ein KKL-Kabel";
const SEARCH = "Alle Adapter suchen";
const ch340 = { device: "/dev/ttyUSB0", description: "ttyUSB0", likelyAdapter: true, chipGuess: "CH340" } as SerialPortInfo;
const count = (html: string, text: string) => html.split(text).length - 1;

beforeEach(() => {
  now.help = null;
  now.ports = [ch340];
  now.port = "";
});

it("asks about a KKL cable once a port with such a chip is chosen", () => {
  expect(renderToStaticMarkup(<ConnectPage />)).not.toContain(QUESTION);
  now.port = ch340.device;
  const html = renderToStaticMarkup(<ConnectPage />);
  expect(html).toContain(QUESTION);
  expect(count(html, BUTTON)).toBe(1);
});

it("asks nothing about a port without a known chip, unless its name says KKL", () => {
  expect(maybeKklCable(undefined)).toBe(false);
  expect(maybeKklCable({ ...ch340, chipGuess: "" })).toBe(false);
  expect(maybeKklCable({ ...ch340, chipGuess: "", description: "VAG KKL USB" })).toBe(true);
});

it("connects over the cable after only the echo came back, instead of another search", () => {
  const found: ConnectHelp = connectHelp({ kind: "usb", portOpened: true, adapterAnswered: false, onlyEcho: true, baudsTried: [38400] });
  expect(found.items.filter((i) => i.state !== "fine").map((i) => i.id)).toEqual(["kkl"]);
  now.help = found;
  const html = renderToStaticMarkup(<ConnectPage />);
  expect(count(html, BUTTON)).toBe(1);
  // The search below the steps has a button with this text of its own.
  now.help = connectHelp({ kind: "usb", portOpened: true, adapterAnswered: false, baudsTried: [38400] });
  const silent = renderToStaticMarkup(<ConnectPage />);
  expect(silent).not.toContain(BUTTON);
  expect(count(silent, SEARCH)).toBe(count(html, SEARCH) + 1);
});

// The connection over a KKL cable only reads: no page offers to clear over it,
// and none treats the cable as an ELM327.
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

// Rendering to text has no live store.
vi.mock("../../lib/store", async (original) => ({
  ...(await original<typeof import("../../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));
// The explanations of terms open in the page's body.
vi.mock("../../components/Term", async (original) => ({
  ...(await original<object>()),
  Term: () => null,
  TermStrip: () => null,
}));

import type { ConnectRoute, FaultRow } from "../../api";
import { session, setProMode } from "../../state/session";
import AdapterPage from "../AdapterPage";
import FaultsPage from "../FaultsPage";

const CLEAR = "Fehler löschen</button>";
const REPEATEDLY = "Hartnäckig löschen</button>";
const NOTE = "Über das KKL-Kabel liest diese Verbindung nur.";
const fault = { code: "P0300", text: "", kind: "", stored: true } as FaultRow;

const connect = (kind: string) => session.set({ connected: true, haveFaults: true, faults: [fault], route: { kind, device: "" } as ConnectRoute });

beforeEach(() => setProMode(true));

it.each([true, false])("offers no clearing over a KKL cable, but says where it works (pro mode: %s)", (pro) => {
  setProMode(pro);
  connect("kkl");
  const html = renderToStaticMarkup(<FaultsPage />);
  expect(html).not.toContain(CLEAR);
  expect(html).not.toContain(REPEATEDLY);
  expect(html).toContain(NOTE);
  expect(html).toContain("Als CSV speichern");
});

it.each([true, false])("still clears over an adapter (pro mode: %s)", (pro) => {
  setProMode(pro);
  connect("serial");
  const html = renderToStaticMarkup(<FaultsPage />);
  expect(html).toContain(CLEAR);
  expect(html).toContain(REPEATEDLY);
  expect(html).not.toContain(NOTE);
});

it("has nothing to test in a KKL cable", () => {
  const nothing = "In einem KKL-Kabel steckt kein ELM327";
  connect("kkl");
  expect(renderToStaticMarkup(<AdapterPage />)).toContain(nothing);
  connect("serial");
  expect(renderToStaticMarkup(<AdapterPage />)).not.toContain(nothing);
});

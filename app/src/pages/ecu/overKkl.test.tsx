// The page of all control units over a KKL cable: the K-line has no brand
// lists and no request ids, and one unit alone is not cleared there.
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

// Rendering to text has no live store.
vi.mock("../../lib/store", async (original) => ({
  ...(await original<typeof import("../../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));
vi.mock("../../components/Term", async (original) => ({
  ...(await original<object>()),
  Term: () => null,
  TermStrip: () => null,
}));

import type { ConnectRoute, UdsEcuRow } from "../../api";
import { unitName } from "../../lib/unitFaults";
import { Sidebar } from "../../shell/Sidebar";
import { session, setProMode } from "../../state/session";
import { EcuKind, busFor } from "../../xray/layout";
import EcuPage from "../EcuPage";
import KklMore from "./KklMore";

const connect = (kind: string) => session.set({ connected: true, route: { kind, device: "" } as ConnectRoute });

beforeEach(() => setProMode(true));

it("asks all units over the cable, with the clearing that asks first", () => {
  connect("kkl");
  const html = renderToStaticMarkup(<EcuPage />);
  expect(html).toContain("Fragt über das KKL-Kabel jedes bekannte Steuergerät");
  expect(html).toContain("Überall löschen");
  expect(html).not.toContain("ecu-family");
});

it("stays as it is over an adapter", () => {
  connect("serial");
  const html = renderToStaticMarkup(<EcuPage />);
  expect(html).toContain("Fragt über CAN jedes Steuergerät einzeln");
  expect(html).toContain("ecu-family");
  expect(html).not.toContain("Überall löschen");
});

it("shows one page for all units in the sidebar", () => {
  const old = "Steuergeräte über KKL";
  connect("kkl");
  expect(renderToStaticMarkup(<Sidebar compact={false} />)).not.toContain(old);
  connect("serial");
  expect(renderToStaticMarkup(<Sidebar compact={false} />)).toContain(old);
});

it("leads on to the basic setting of the engine and to the output tests", () => {
  const more = (request: number) => renderToStaticMarkup(<KklMore unit={{ request } as UdsEcuRow} />);
  expect(more(0x01)).toContain("Drosselklappe</button>");
  expect(more(0x01)).toContain("Anpassung und Stellglieder</button>");
  expect(more(0x08)).not.toContain("Drosselklappe</button>");
  expect(more(0x08)).toContain("Anpassung und Stellglieder</button>");
});

it("keeps the name of a K-line unit and draws it on that line", () => {
  const unit = { kind: EcuKind.Other, name: "25 Wegfahrsperre", systemName: "IMMO", bus: "kline" } as UdsEcuRow;
  expect(unitName(unit)).toBe("25 Wegfahrsperre");
  expect(unitName({ ...unit, bus: "hs" })).toBe("IMMO");
  expect(busFor({ key: "", kind: EcuKind.Brakes, name: "", faulty: false, source: "uds", bus: "kline" }, false)).toBe("kline");
});

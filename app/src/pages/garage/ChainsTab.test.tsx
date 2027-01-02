import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../lib/store", async (original) => ({
  ...(await original<typeof import("../../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));

vi.mock("../../api", async (original) => ({
  ...(await original<object>()),
  call: vi.fn().mockResolvedValue(undefined),
  on: () => () => undefined,
}));

import { setFuelSource } from "../../state/fuelSourceState";
import { createManualCar, findCar, garageStore, setOwnValues } from "../../state/garage";
import { cleanOwnValues } from "../../state/ownValues";
import { ChainsTab } from "./ChainsTab";

describe("ChainsTab", () => {
  const text = "Bisheriger Ersatzwert, läuft vor der ersten Stufe: ";
  const fuelStage = '<span class="small subtle">fuel_detect</span>';
  const none = cleanOwnValues({});
  let id = "";
  const page = () => renderToStaticMarkup(<ChainsTab car={findCar(id)!} />);

  beforeEach(() => {
    garageStore.set({ cars: [], loaded: true, locked: false, fuelSearch: {} });
    id = createManualCar("Van", "");
  });

  it("shows what stands in for the value so far", () => {
    expect(page()).toContain('<p class="subtle">Für diesen Wert gibt es noch keine Stufe.</p>');
    expect(page()).toContain('<ol class="garage-stages"></ol>');
    expect(page()).not.toContain(text);
    setFuelSource(id, { name: "Tank", request: "222203", header: "17FC0076", unit: "%", source: "OBDb", enabled: true, pack: "VW" });
    expect(page()).toContain(fuelStage);
    expect(page()).toContain("pack|VW|17FC0076|222203|Tank");
    expect(page()).not.toContain(text);
    const stage = { id: "stand-in", owner: "user", source: "own|Level", factor: 1, offset: 0, enabled: true, standInMode: "always" as const };
    setOwnValues(id, { ...none, chains: { "pid:012F": [stage] } });
    expect(page()).toContain("<strong>own|Level</strong>");
    expect(page()).not.toContain(fuelStage);
    expect(page()).not.toContain(text + "own|Level");
  });

  it("accepts a chain on a text-valued standard PID such as [0103]", () => {
    const stage = { id: "t", owner: "user", formula: "INPUT()", factor: 1, offset: 0, enabled: true };
    setOwnValues(id, { ...none, chains: { "pid:0103": [stage] } });
    const html = page();
    expect(html).toContain("[0103]");
    expect(html).toContain("INPUT()");
    expect(html).not.toContain("a chain needs a number");
  });
});

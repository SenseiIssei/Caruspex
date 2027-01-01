// A fault zone asked for from another page is shown as soon as the car
// stands, also when the scene had been given back in the meantime.
import { describe, expect, it, vi } from "vitest";
import { CarZone } from "../../api";
import { zoneAnchor, type CarLayout } from "../../xray/layout";
import { Arrival } from "./arrival";

const layout = { anchors: { engine: [1, 0.7, 0], cooling: [1.9, 0.5, 0], exhaust: [0.2, 0.3, 0] }, hull: { length: 4.3, height: 1.5 } } as unknown as CarLayout;
const before = { position: [3, 2, 3] as [number, number, number], target: [0, 0.5, 0] as [number, number, number] };
const camera = () => ({ flyTo: vi.fn(), lookFrom: vi.fn() });

describe("arriving in the X-ray view", () => {
  it("a zone waits for the car, and goes before the view of the last visit", () => {
    const arrival = new Arrival();
    arrival.want({ zone: CarZone.Exhaust });
    const scene = camera();
    arrival.look(scene, layout, before);
    expect(scene.flyTo).toHaveBeenCalledExactlyOnceWith(zoneAnchor(layout, CarZone.Exhaust));
    expect(scene.lookFrom).not.toHaveBeenCalled();
  });

  it("is shown once, the newest one", () => {
    const arrival = new Arrival();
    arrival.want({ zone: CarZone.Exhaust });
    arrival.want({ zone: CarZone.Cooling });
    const scene = camera();
    arrival.look(scene, layout);
    arrival.look(scene, layout);
    expect(scene.flyTo).toHaveBeenCalledExactlyOnceWith(zoneAnchor(layout, CarZone.Cooling));
  });

  it("without a zone the last view comes back, and a zone is forgotten when the page is left", () => {
    const arrival = new Arrival();
    arrival.want({ zone: CarZone.Exhaust });
    arrival.forget();
    const scene = camera();
    arrival.look(scene, layout, before);
    arrival.look(scene, layout);
    expect(scene.flyTo).not.toHaveBeenCalled();
    expect(scene.lookFrom).toHaveBeenCalledExactlyOnceWith(before);
  });
});

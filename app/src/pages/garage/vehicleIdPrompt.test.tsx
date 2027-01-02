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

import { garageStore } from "../../state/garage";
import { session } from "../../state/session";
import { CarCard } from "./CarCard";
import { ManualCarDialog } from "./dialogs";
import { VehicleIdPromptHost } from "./vehicleIdPrompt";

beforeEach(() => {
  garageStore.set({ cars: [], loaded: true, locked: false });
  session.set({
    connected: true,
    carId: "",
    vin: "",
    pendingIdPrompt: null,
    lastFingerprint: null,
    adapterMismatch: false,
  });
});

describe("Manual car UI & VehicleIdPromptHost", () => {
  it("renders Ohne VIN on CarCard for a VIN-less car", () => {
    const html = renderToStaticMarkup(
      <CarCard
        car={{
          id: "e350-uuid",
          vin: "",
          name: "1999 Ford E-350",
          description: "V10",
          bodyStyle: 0,
          note: "",
          firstSeen: "2026-12-25T08:00:00",
          lastSeen: "2026-12-25T08:00:00",
          checks: [],
          trips: [],
          fuel: [],
          services: [],
        }}
        selected={false}
        current={true}
        onClick={() => undefined}
      />,
    );
    expect(html).toContain("1999 Ford E-350");
    expect(html).toContain("Ohne Fahrgestellnummer");
  });

  it("renders ManualCarDialog with Name and Beschreibung fields", () => {
    const html = renderToStaticMarkup(<ManualCarDialog onClose={() => undefined} onCreated={() => undefined} />);
    expect(html).toContain("Auto ohne Fahrgestellnummer anlegen");
    expect(html).toContain("Name");
    expect(html).toContain("Beschreibung");
  });

  it("tells the owner at setup that a blank manual car cannot be confirmed automatically", () => {
    const html = renderToStaticMarkup(<ManualCarDialog onClose={() => undefined} onCreated={() => undefined} />);
    expect(html).toContain("erkennt dieses Auto nicht von selbst wieder");
    expect(html).toContain("durch einen anderen ersetzen");
  });

  it("offers to save the connected car as a new car, seeded with its fingerprint", () => {
    const html = renderToStaticMarkup(
      <ManualCarDialog
        fingerprint={{ protocol: "1", pidBitmaps: ["BF9FB910"] }}
        onClose={() => undefined}
        onCreated={() => undefined}
      />,
    );
    expect(html).toContain("Auto ohne Fahrgestellnummer anlegen");
    expect(html).toContain("Name");
  });

  it("renders chooseNewOrLink prompt with dedicated adapter checkbox", () => {
    session.set({
      pendingIdPrompt: {
        outcome: "chooseNewOrLink",
        carId: "",
        vin: "",
        fingerprint: { protocol: "1", pidBitmaps: ["BF9FB910"] },
        candidates: [],
        adapterMismatch: false,
        adapter: { kind: "ble", device: "66:1E:11:F3:40:B6" },
      },
    });
    const html = renderToStaticMarkup(<VehicleIdPromptHost />);
    expect(html).toContain("Fahrzeug zuordnen");
    expect(html).toContain("Dieser Adapter bleibt fest in diesem Fahrzeug");
    expect(html).toContain("Später");
  });

  it("renders confirmMovedAdapter warning and move-binding option", () => {
    garageStore.set({
      cars: [
        {
          id: "car-new",
          vin: "",
          name: "1999 Ford E-350",
          description: "",
          bodyStyle: 0,
          note: "",
          firstSeen: "2026-12-25T08:00:00",
          lastSeen: "2026-12-25T08:00:00",
          checks: [],
          trips: [],
          fuel: [],
          services: [],
        },
      ],
      loaded: true,
      locked: false,
    });
    session.set({
      pendingIdPrompt: {
        outcome: "confirmMovedAdapter",
        carId: "car-new",
        vin: "",
        fingerprint: { protocol: "1", pidBitmaps: ["BF9FB910"] },
        candidates: ["car-new"],
        adapterMismatch: true,
        adapter: { kind: "ble", device: "AA:BB" },
      },
    });
    const html = renderToStaticMarkup(<VehicleIdPromptHost />);
    expect(html).toContain("Fester Adapter in anderem Fahrzeug?");
    expect(html).toContain("1999 Ford E-350");
    expect(html).toContain("Feste Adapter-Zuordnung auf dieses Fahrzeug umstellen");
  });
});

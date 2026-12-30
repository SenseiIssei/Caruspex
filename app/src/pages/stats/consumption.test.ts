// The statistics and the trip computer say the same about the same drive.
import { expect, it } from "vitest";
import type { StatsSummary, TripSummary } from "../../api";
import { measureHandlers } from "../../api/mock/areas/measure";
import { emit } from "../../api/mock/runtime";
import { consumptionText, quantity } from "../../lib/units";
import { consumptionOf } from "./consumption";

const engine = { fuel: 1 as const, displacementLitres: 1.4 };

// One round a second into the demo, as the pages get them.
async function drive(values: Record<number, number>, seconds: number) {
  const m = measureHandlers;
  await m.trip_reset!({ config: { ...engine, volumetricEfficiency: 0.85, fuelPricePerLitre: 0, maxGapSeconds: 5, liveWindowSeconds: 5 } });
  await m.stats_engine!({ engine });
  await m.stats_reset!({});
  await m.trip_start!({});
  for (let time = 0; time <= seconds; time++) {
    const rows = Object.entries(values).map(([pid, value]) => ({ pid: Number(pid), value, time }));
    emit("live_values", { rows } as unknown as Parameters<typeof emit<"live_values">>[1]);
  }
  const trip = (await m.trip_stop!({})) as TripSummary;
  return { trip, stats: (await m.stats_summary!({})) as StatsSummary };
}

it("shows a fuel use for a car without an air mass sensor", async () => {
  const { trip, stats } = await drive({ 0x0d: 50, 0x0c: 2000, 0x0b: 45, 0x0f: 25 }, 600);
  expect(trip.averageLitresPer100Km).toBeGreaterThan(1);
  expect(stats.distanceKm).toBe(trip.distanceKm);
  expect(consumptionOf(stats)).toBe(consumptionText(trip.averageLitresPer100Km));
});

it("counts no fuel with the engine off", async () => {
  const { trip, stats } = await drive({ 0x0c: 0, 0x10: 0.6 }, 600);
  expect(trip.fuelLitres).toBe(0);
  expect(consumptionOf(stats)).toBe("--");
});

it("shows the flow per hour while the car stands", async () => {
  const { trip, stats } = await drive({ 0x0d: 0, 0x0c: 800, 0x5e: 0.6 }, 60);
  expect(consumptionOf(stats)).toBe(quantity(trip.idleLitresPerHour, "l/h", 2));
  expect(consumptionOf(null)).toBe("--");
});

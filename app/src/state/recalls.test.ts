// Which model the recalls of a VIN are looked up for.
import { beforeEach, expect, it, vi } from "vitest";

const VIN = "VSSZZZ5FZLR000001";
const model = (id: number, name: string, generation: string) => ({
  id, brand: "SEAT", model: name, generation, displayName: name, yearsText: "", powertrainText: "", bodyName: "", codeBrand: "SEAT", body: 0, yearFrom: 2012,
});
const leon = model(1, "Leon", "III");
const ateca = model(2, "Ateca", "I");
const asked = vi.hoisted(() => [] as unknown[]);
const found = vi.hoisted(() => ({ alternatives: [] as unknown[] }));

vi.mock("../api", async (original) => ({
  ...(await original<object>()),
  call: (command: string, args: unknown) => {
    if (command === "vehicle_recalls") asked.push(args);
    if (command === "match_vin") return Promise.resolve({ generation: leon, alternatives: found.alternatives, year: 2020, confidence: 80, brand: "SEAT" });
    if (command === "catalog_diagnosis") return Promise.resolve({ locationText: "" });
    return Promise.resolve(command === "vehicle_recalls" ? { recalls: [] } : command === "garage_load" ? [] : null);
  },
  on: () => () => undefined,
}));

const { loadGarage, setModel, touchCar } = await import("./garage");
const { recallsOfVin } = await import("./recalls");

beforeEach(() => {
  asked.length = 0;
});

it("asks for the recalls of the only model a VIN fits", async () => {
  found.alternatives = [];
  await recallsOfVin(VIN, 0);
  expect(asked).toEqual([{ generationId: 1, year: 2020 }]);
});

it("takes the model the owner picked, and none while the question is open", async () => {
  found.alternatives = [ateca];
  await loadGarage();
  touchCar(VIN, "SEAT", "", 0);
  expect(await recallsOfVin(VIN, 0)).toBeNull();
  expect(asked).toEqual([]);
  setModel(VIN, "SEAT|Ateca|I");
  await recallsOfVin(VIN, 2021);
  expect(asked).toEqual([{ generationId: 2, year: 2021 }]);
});

// What the app says about a VIN, here with the decoder of the browser preview.
import { describe, expect, it } from "vitest";
import { identifyVin } from "./vehicleIdentity";

describe("the name of a car from its VIN", () => {
  it("names the sister brands of a shared code and leaves the brand open", async () => {
    const car = await identifyVin("VF7SA5FS0BW000001");
    expect(car.known).toBe(true);
    expect(car.title).toBe("Citroën / DS");
    expect(car.brand).toBe("");
    // Both use the same fault texts and control units.
    expect(car.codeBrand).toBe("Citroën");
  });

  it("does not guess a maker it does not know", async () => {
    const car = await identifyVin("ZZZ00000000000001");
    expect(car.known).toBe(false);
    expect(car.brand).toBe("");
    expect(car.codeBrand).toBe("");
  });
});

// What the browser demo has to share with the simulated car of the app.
import { afterAll, describe, expect, it } from "vitest";
import { L, setCoreLanguage } from "./core";
import { builtinPackList } from "./pack";
import { SUPPORTED_PIDS, keysOfPid, pidTable } from "./pids";

const packs = import.meta.glob<{ id: string; name: { de: string; en: string } }>("../../../../crates/caruspex-demo/packs/*.json", {
  eager: true,
  import: "default",
});

describe("values of the browser demo", () => {
  afterAll(() => setCoreLanguage("de"));

  it("has a value for everything the car says it supports", () => {
    // PID 41 belongs to the readiness tests, it is no live value.
    expect(SUPPORTED_PIDS.filter((pid) => pid !== 0x41 && keysOfPid(pid).length === 0)).toEqual([]);
  });

  it("names a pack in German and in English as the app does", async () => {
    for (const code of ["de", "en"] as const) {
      await setCoreLanguage(code);
      const listed = Object.fromEntries(builtinPackList().map((p) => [p.id, p.name]));
      expect(listed).toEqual(Object.fromEntries(Object.values(packs).map((p) => [p.id, p.name[code]])));
    }
  });

  it("translates names that only differ in their numbers", async () => {
    await setCoreLanguage("ru");
    expect(L("Lambdasonde Bank 2 Sonde 3, Spannung", "O2 sensor bank 2 sensor 3, voltage")).toBe("Датчик O2, ряд 2, датчик 3, напряжение");
    expect(L("", "Something 7 else")).toBe("Something 7 else");
    expect(pidTable().filter((p) => !/[Ѐ-ӿ]/.test(p.name))).toEqual([]);
  });
});

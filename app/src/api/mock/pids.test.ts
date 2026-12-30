// What the browser demo has to share with the simulated car of the app.
import { afterAll, describe, expect, it } from "vitest";
import { setCoreLanguage } from "./core";
import { builtinPackList } from "./pack";
import { SUPPORTED_PIDS, keysOfPid } from "./pids";

type Name = { de: string; en: string };
const packs = import.meta.glob<{ id: string; name: Name; variants?: Record<string, { name?: Name }> }>("../../../../crates/caruspex-demo/packs/*.json", {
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
      // A variant with a name of its own is an entry of its own.
      const all = Object.values(packs).flatMap((p) => [
        [p.id, p.name[code]],
        ...Object.entries(p.variants ?? {}).flatMap(([key, v]) => (v.name ? [[`${p.id}-${key.replaceAll("_", "-")}`, v.name[code]]] : [])),
      ]);
      expect(listed).toEqual(Object.fromEntries(all));
    }
  });
});

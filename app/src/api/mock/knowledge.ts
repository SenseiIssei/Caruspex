// Lookups into the core data that the demo can answer: fault codes, zones,
// the PID table. Catalog and VIN lookups live in areas/knowledge.ts.
import { whatToDo } from "./advice";
import { lexicon, locateDtc, lookupDtc, genericCount } from "./dtc";
import { DEFAULT_LIVE_PIDS, pidTable } from "./pids";
import { L } from "./core";
import type { PartialHandlers } from "./runtime";

export const knowledgeHandlers: PartialHandlers = {
  lookup_dtc: ({ code, unit }) => lookupDtc(code, unit),
  // A few parts are enough to look at; ?shared shows counts of other cars.
  repair_parts: ({ code }) => ({
    parts: [
      { id: "wiring", name: L("Kabel oder Stecker", "Wiring or connector") },
      { id: "hose", name: L("Schlauch oder Undichtigkeit", "Hose or leak") },
      { id: "sensor", name: L("Sensor", "Sensor") },
      { id: "spark_plug", name: L("Zündkerze", "Spark plug") },
      { id: "ignition_coil", name: L("Zündspule", "Ignition coil") },
      { id: "catalyst", name: L("Katalysator", "Catalytic converter") },
      { id: "other", name: L("Etwas anderes", "Something else") },
      { id: "nothing", name: L("Nichts repariert, nur gelöscht", "Nothing repaired, only cleared") },
    ],
    likely:
      code === "P0420" ? ["catalyst", "sensor", "hose"] : code.startsWith("P030") ? ["spark_plug", "ignition_coil", "hose"] : ["hose", "sensor"],
    shared: new URLSearchParams(location.search).has("shared")
      ? { cars: 15, sameBrand: true, parts: [{ id: "hose", cars: 12 }, { id: "sensor", cars: 3 }] }
      : null,
  }),
  locate_dtc: ({ code }) => locateDtc(code),
  what_to_do: ({ input }) => whatToDo(input),
  dtc_lexicon: () => lexicon(),
  brand_families: () => [{ key: "", label: L("SAE/ISO (alle Marken)", "SAE/ISO (all brands)"), count: genericCount() }],
  brand_family: () => "",
  pid_table: () => pidTable(),
  default_live_pids: () => DEFAULT_LIVE_PIDS,
  pid_packs: () => [],
  obdb_packs: () => [],
  packs_for_car: () => [],
};

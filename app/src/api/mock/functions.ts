// The page "Functions" in the browser demo. The table is not kept here: a
// Rust test writes data/functions.json out of caruspex_protocols::functions
// and fails when it is out of date (app/src-tauri/src/functions.rs).
import tested from "../../../../data/tested.json";
import type { FunctionRow, FunctionUnit, FunctionWay } from "../types";
import table from "./data/functions.json";

const answers = table as Record<string, string>;
const hex = (address: number) => address.toString(16).toUpperCase().padStart(2, "0");

interface Tested {
  car: string;
  interface: string;
  adapter?: string;
  works: string[][];
  ways?: string[][];
}

const WORDS: Record<string, number> = { engine: 0x01, abs: 0x03, climate: 0x08, airbag: 0x15, cluster: 0x17, immobilizer: 0x25, comfort: 0x46 };

// Tested::confirms() of the backend, on the same file.
function confirms(entry: Tested, unit: FunctionUnit, name: FunctionRow["function"]): boolean {
  const kLine = unit.way === "kwp1281" || unit.way === "kwp2000";
  const reads = name === "identify" || name === "faults";
  const words = entry.works.some(([phrase, ...units]) => {
    const named = kLine && entry.interface === "kkl" && units.some((u) => u in WORDS && WORDS[u] === unit.address);
    switch (phrase) {
      case "faults": return reads && named;
      case "answers": return name === "identify" && named;
      case "cleared": return name === "clear" && named;
      case "groups": return name === "measure" && kLine && entry.interface === "kkl" && unit.engine;
      case "count": return reads && unit.way === "uds";
      case "obd": return reads && unit.way === "obd";
      case "obd_no_vin":
        return name === "measure" ? unit.engine && ["obd", "uds", "tp20"].includes(unit.way) : name === "faults" && unit.way === "obd";
      default: return false;
    }
  });
  return (
    words ||
    (entry.ways ?? []).some(
      ([way, done, ...at]) =>
        way === (kLine ? "kline" : unit.way) && done === name && (at.length === 0 || (unit.address !== null && at.includes(hex(unit.address)))),
    )
  );
}

export function functionRows(unit: FunctionUnit, port: string): FunctionRow[] {
  // Gearbox, instruments, climate and the units of a battery car (EcuKind).
  const measures = unit.address === null ? [1, 5, 8, 14, 15, 16].includes(unit.kind ?? -1) : [0x02, 0x17, 0x46].includes(unit.address);
  const at = unit.engine ? "01" : unit.address === 8 || unit.address === 9 ? hex(unit.address) : measures ? "measures" : "";
  const answer = answers[`${unit.way}/${at}/${port}`];
  if (!answer) return [];
  return answer.split(",").map((part) => {
    const [name, state, why] = part.split(":") as [FunctionRow["function"], FunctionRow["state"], FunctionRow["why"]];
    const cars = state === "not-yet" ? [] : (tested as Tested[]).filter((entry) => confirms(entry, unit, name));
    return {
      function: name,
      state,
      why,
      confirmed: cars.map((c) => ({ car: c.car, adapter: c.interface === "kkl" ? "KKL" : c.interface === "enet" ? "ENET" : (c.adapter ?? "") })),
    };
  });
}

export function expectedUnits(brand: string, year: number, port: string): (FunctionUnit & { port: string })[] {
  const family = /^(VW|Volkswagen|Audi|Seat|Skoda|Cupra)$/i.test(brand) ? "VAG" : /^(BMW|Mini)$/i.test(brand) ? "BMW" : "";
  const from = [2013, 2008, 2004, 1, 0].find((y) => year >= y) ?? 0;
  const units = (answers[`expected/${family}/${from}`] ?? "").split(",").map((part) => {
    const [way, address, engine] = part.split("/") as [FunctionWay, string, string];
    return { way, address: address ? parseInt(address, 16) : null, engine: engine === "true" };
  });
  const noCan = port === "obdlink" && units.some((u) => u.way === "kwp1281");
  return units.map((u) => ({ ...u, port: noCan ? "obdlink-no-can" : port }));
}

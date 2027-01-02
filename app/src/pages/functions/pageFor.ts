// The page a function of a control unit is on.
import type { FunctionRow, FunctionUnit } from "../../api";
import type { PageId } from "../../shell/pages";

export function pageFor({ way, engine }: FunctionUnit, { function: name, state }: FunctionRow, port: string, overKkl = false): PageId | null {
  switch (way) {
    case "obd":
    case "j1939":
      if (name === "measure") return "live";
      // The VIN is with the car on the start page.
      return name === "identify" ? "start" : "faults";
    case "uds":
      return name === "measure" ? (engine ? "live" : null) : "ecus";
    case "bmw":
      return "bmw";
    case "tp20":
      if (name === "measure") return "live";
      // Clearing is on the page of the K-line, over the CAN interface.
      return name === "clear" || port === "can" ? "scan" : "ecus";
    case "kwp1281":
    case "kwp2000":
      // A connection over the cable has all units on one page. The measuring
      // blocks of the others are only there, so without it that comes first.
      if (name === "measure" && !engine) return overKkl ? "ecus" : "connect";
      if (overKkl && name === "measure") return "live";
      if (overKkl && name !== "basic" && name !== "output") return "ecus";
      if (name === "basic" || name === "measure") return "throttle";
      if (name === "output") return "kkl";
      return state === "now" && port.startsWith("obdlink") ? "ecus" : "scan";
  }
}

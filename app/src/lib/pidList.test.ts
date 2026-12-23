import { expect, it } from "vitest";
import type { PidInfo } from "../api";
import { pidListCsv } from "./pidList";

const info = (pid: number, sub: number, name: string, unit = ""): PidInfo => ({
  key: pid + sub * 256,
  pid,
  sub,
  name,
  unit,
  category: 0,
  categoryName: "Engine",
  displayMin: 0,
  displayMax: 0,
  warnLow: 0,
  warnHigh: 0,
  isText: false,
  title: "",
});

it("lists every value of the supported PIDs, in order, and none of the others", () => {
  const table = [info(0x0c, 0, "Engine speed", "1/min"), info(0x0d, 0, "Speed", "km/h"), info(0x24, 0, "Lambda; bank 1"), info(0x24, 1, 'The "voltage"', "V")];
  expect(pidListCsv("PID;Area;Value;Unit", new Set([0x24, 0xdf, 0x0c]), table, "Unknown value")).toBe(
    'PID;Area;Value;Unit\n0x0C;Engine;Engine speed;1/min\n0x24;Engine;"Lambda; bank 1";\n0x24;Engine;"The ""voltage""";V\n0xDF;;Unknown value;\n',
  );
});

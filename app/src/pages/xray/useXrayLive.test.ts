// Values of an earlier measurement do not hang on the parts as current ones.
import { expect, it } from "vitest";
import type { LiveRow } from "../../api";
import { freshRows } from "./useXrayLive";

it("leaves out what is much older than the newest value", () => {
  const row = (pid: number, time: number) => [pid, { pid, time, value: 1 } as LiveRow] as const;
  const values = new Map([row(0x05, 100), row(0x0c, 700), row(0x2f, 690)]);
  expect(freshRows([0x05, 0x0c, 0x2f, 0x42], values).map((r) => r.pid)).toEqual([0x0c, 0x2f]);
  expect(freshRows([0x05], new Map())).toEqual([]);
});

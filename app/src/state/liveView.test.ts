// The numbers the pages read from live rows.
import { expect, it, vi } from "vitest";
import type { LiveRow } from "../api";
import { live } from "./session";

vi.mock("react", async (original) => ({
  ...(await original<typeof import("react")>()),
  useRef: <T,>(current: T) => ({ current }),
  useCallback: <T,>(callback: T) => callback,
  useSyncExternalStore: <T,>(_subscribe: unknown, snapshot: () => T) => snapshot(),
  useContext: () => true,
}));

import { useLiveValues } from "./liveView";

it("gives no number for the blank marker, and keeps a real 0", () => {
  const row = (pid: number, value: number, text = ""): LiveRow => ({
    pid, name: "", unit: "", text, value, warn: false, time: 0, displayMin: 0, displayMax: 0,
  });
  try {
    live.set(0xa6, { ...row(0xa6, 0, "\u00a0"), reason: "no value" });
    live.set(0x0d, row(0x0d, 0));
    live.set(0x0c, row(0x0c, 800));
    expect(useLiveValues([0xa6, 0x0d, 0x0c, 0x05])).toEqual([undefined, 0, 800, undefined]);
  } finally {
    for (const pid of [0xa6, 0x0d, 0x0c]) live.delete(pid);
  }
});

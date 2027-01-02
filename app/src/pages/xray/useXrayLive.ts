// The live values that hang on their part in the X-ray view.
import { useEffect, useState } from "react";
import type { LiveRow } from "../../api";
import { useCarSwitch, useInterval } from "../../lib/hooks";
import { anyLive, startLive, stopLive, useLiveRun } from "../../state/liveRun";
import { live } from "../../state/session";
import { LIVE_KEYS } from "./names";

// The slowest values are read about every ten seconds; what is much older than
// the newest one is left from an earlier measurement.
const FRESH_S = 30;

export function freshRows(pids: readonly number[], values: ReadonlyMap<number, LiveRow>): LiveRow[] {
  let newest = -Infinity;
  for (const row of values.values()) newest = Math.max(newest, row.time);
  return pids.map((pid) => values.get(pid)).filter((r): r is LiveRow => !!r && newest - r.time <= FRESH_S);
}

export function useXrayLive({ active, connected, supported }: { active: boolean; connected: boolean; supported: number[] }) {
  const [liveRows, setLiveRows] = useState<LiveRow[]>([]);
  useInterval(
    () => {
      const rows = anyLive() ? freshRows(LIVE_KEYS.map((k) => k.pid), live) : [];
      setLiveRows((old) => (old.length === rows.length && old.every((r, i) => r === rows[i]) ? old : rows));
    },
    active && connected ? 400 : null,
  );
  useEffect(() => {
    if (!connected) setLiveRows([]);
  }, [connected]);
  useCarSwitch(() => setLiveRows([]));
  const liveOn = useLiveRun("xray");
  const toggleLive = () => {
    if (liveOn) {
      void stopLive("xray");
      return;
    }
    const pids = LIVE_KEYS.map((k) => k.pid).filter((p) => supported.length === 0 || supported.includes(p));
    void startLive("xray", pids);
  };
  // Also while the link is gone: then nothing goes on when it is back.
  useEffect(() => {
    if (!active) void stopLive("xray");
  }, [active]);

  return { liveRows, liveOn, toggleLive };
}

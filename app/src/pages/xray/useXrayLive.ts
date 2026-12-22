// The live values that hang on their part in the X-ray view.
import { useEffect, useState } from "react";
import type { LiveRow } from "../../api";
import { useInterval } from "../../lib/hooks";
import { startLive, stopLive, useLiveRun } from "../../state/liveRun";
import { live } from "../../state/session";
import { LIVE_KEYS } from "./names";

export function useXrayLive({ active, connected, supported }: { active: boolean; connected: boolean; supported: number[] }) {
  const [liveRows, setLiveRows] = useState<LiveRow[]>([]);
  useInterval(
    () => {
      const rows = LIVE_KEYS.map((k) => live.get(k.pid)).filter((r): r is LiveRow => !!r);
      setLiveRows((old) => (old.length === rows.length && old.every((r, i) => r === rows[i]) ? old : rows));
    },
    active && connected ? 400 : null,
  );
  useEffect(() => {
    if (!connected) setLiveRows([]);
  }, [connected]);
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

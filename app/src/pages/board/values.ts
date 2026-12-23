// The values a tile can show: the PID table, and the manufacturer values of
// the packs that fit the car. The packs are only fetched when a board has one
// of their values or the list to pick from is open.
import { useEffect, useMemo, useState } from "react";
import { call } from "../../api";
import type { PidInfo, PidPackInfo } from "../../api";
import { packRef, pidRef } from "../../state/boards";
import { useSession } from "../../state/session";

export interface BoardValue {
  ref: string;
  // The live key, and what to ask for it: a PID or a manufacturer value.
  key: number;
  pid?: number;
  name: string;
  unit: string;
  group: string;
  note?: string;
  // The scale of round tiles and bars; without one the value has neither.
  range?: readonly [number, number];
  warn?: readonly [number, number];
}

const NO_PACKS: PidPackInfo[] = [];

function ofPid(p: PidInfo): BoardValue {
  return {
    ref: pidRef(p.key),
    key: p.key,
    pid: p.pid,
    name: p.name,
    unit: p.unit,
    group: p.categoryName,
    range: !p.isText && p.displayMax > p.displayMin ? [p.displayMin, p.displayMax] : undefined,
    warn: p.warnLow !== 0 || p.warnHigh !== 0 ? [p.warnLow, p.warnHigh] : undefined,
  };
}

export function useBoardValues(withPacks: boolean): { values: Map<string, BoardValue>; ready: boolean } {
  const [table, setTable] = useState<PidInfo[] | null>(null);
  const [packs, setPacks] = useState<PidPackInfo[] | null>(null);
  const generationId = useSession((s) => s.identity?.generation?.id ?? null);
  const year = useSession((s) => s.identity?.year ?? 0);

  useEffect(() => {
    let gone = false;
    void call("pid_table").then(
      (rows) => !gone && setTable(rows),
      () => undefined,
    );
    return () => void (gone = true);
  }, []);

  useEffect(() => {
    setPacks(null);
    if (!withPacks) return;
    let gone = false;
    const own = generationId === null ? Promise.resolve(NO_PACKS) : call("obdb_packs", { generationId, year }).catch(() => NO_PACKS);
    void Promise.all([call("pid_packs").catch(() => NO_PACKS), own]).then((lists) => !gone && setPacks(lists.flat()));
    return () => void (gone = true);
  }, [withPacks, generationId, year]);

  const values = useMemo(() => {
    const map = new Map<string, BoardValue>();
    for (const p of table ?? []) if (p.pid !== 0 && p.key < 0x100000) map.set(pidRef(p.key), ofPid(p));
    for (const pack of packs ?? []) {
      for (const row of pack.values) {
        // A board starts by itself, so nothing on it may set off an alarm.
        if (row.alarm) continue;
        const ref = packRef(pack.id, row);
        map.set(ref, { ref, key: row.key, name: row.name, unit: row.unit, group: pack.title, note: pack.unconfirmed });
      }
    }
    return map;
  }, [table, packs]);

  return { values, ready: table !== null && (!withPacks || packs !== null) };
}

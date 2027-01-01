// The values a tile can show: the PID table, the imported values, and the
// manufacturer values of the packs that fit the car. The packs are only fetched when a board has one
// of their values or the list to pick from is open.
import { useEffect, useMemo, useState } from "react";
import { call } from "../../api";
import type { PidInfo, PidPackInfo } from "../../api";
import { language, t } from "../../i18n";
import { packRef, pidRef } from "../../state/boards";
import { carSettingBoardValues } from "../../state/carSettings";
import { derivedBoardValues } from "../../state/derivedCatalog";
import { COMBINED_FUEL_REF, DTE_RESERVE_REF, FUEL_LEVEL_PID } from "./fuelTile";
import { DISTANCE_TO_EMPTY_KEY } from "../../state/derivedValues";
import { plainName } from "../../state/obdbNames";
import { isOff, refOf, useImported, useOwnValues } from "../../state/ownValues";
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
  // The owner has switched it off.
  off?: boolean;
  // Offered by a built-in pack already; a tile that has it keeps it.
  twin?: boolean;
  // There is only an English name for it, in an app that speaks another
  // language.
  foreign?: boolean;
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

/** `forCar`: the ids of the packs made for the connected car. Not the ones
 *  that only listen, whose values rarely reach the socket. */
export function useBoardValues(withPacks: boolean): { values: Map<string, BoardValue>; ready: boolean; forCar: ReadonlySet<string> } {
  const [table, setTable] = useState<PidInfo[] | null>(null);
  const [packs, setPacks] = useState<PidPackInfo[] | null>(null);
  const [forCar, setForCar] = useState<ReadonlySet<string>>(new Set());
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
    const made = call("packs_for_car", { generationId }).catch((): string[] => []);
    void Promise.all([call("pid_packs").catch(() => NO_PACKS), own, made]).then(([all, car, ids]) => {
      if (gone) return;
      setPacks([...all, ...car]);
      setForCar(new Set([...ids, ...car.filter((p) => !p.listen).map((p) => p.id)]));
    });
    return () => void (gone = true);
  }, [withPacks, generationId, year]);

  const imported = useImported();
  const [own] = useOwnValues();

  const values = useMemo(() => {
    const map = new Map<string, BoardValue>();
    for (const p of table ?? []) if (p.pid !== 0 && p.key < 0x100000) map.set(pidRef(p.key), ofPid(p));
    const standard = (key: number) => map.get(pidRef(key))?.name;
    const english = language() === "en";
    for (const pack of packs ?? []) {
      const obdb = !english && pack.id.startsWith("obdb-");
      for (const row of pack.values) {
        // A board starts by itself, so nothing on it may set off an alarm.
        if (row.alarm) continue;
        const ref = packRef(pack.id, row);
        const plain = obdb ? plainName(row.name, standard) : undefined;
        map.set(ref, { ref, key: row.key, name: plain ?? row.name, unit: row.unit, group: pack.title, note: pack.unconfirmed, off: isOff(own, row), twin: row.twin, foreign: obdb && plain === undefined });
      }
    }
    for (const v of carSettingBoardValues()) map.set(v.ref, v);
    for (const v of derivedBoardValues()) map.set(v.ref, v);
    map.set(COMBINED_FUEL_REF, {
      ref: COMBINED_FUEL_REF,
      key: FUEL_LEVEL_PID,
      pid: FUEL_LEVEL_PID,
      name: t("caruspex::BoardPage", "Tankstand mit Unter-Leer"),
      unit: "%",
      group: t("caruspex::LivePage", "Berechnete Werte"),
      range: [0, 100],
      note: t("caruspex::LivePage", "Nur eine Schätzung. Das Auto kann früher stehen bleiben, als die Zahl sagt, und eine trocken laufende Kraftstoffpumpe geht kaputt. Rechtzeitig tanken."),
    });
    map.set(DTE_RESERVE_REF, {
      ref: DTE_RESERVE_REF,
      key: DISTANCE_TO_EMPTY_KEY,
      name: t("caruspex::BoardPage", "Reichweite mit Reserve"),
      unit: "km",
      group: t("caruspex::LivePage", "Berechnete Werte"),
      note: t("caruspex::LivePage", "Nur eine Schätzung. Das Auto kann früher stehen bleiben, als die Zahl sagt, und eine trocken laufende Kraftstoffpumpe geht kaputt. Rechtzeitig tanken."),
    });
    for (const row of imported) {
      if (row.alarm) continue;
      const ref = refOf(row);
      map.set(ref, { ref, key: row.key, name: row.name, unit: row.unit, group: t("caruspex::LivePage", "Eigene Werte"), range: row.range, off: isOff(own, row) });
    }
    return map;
  }, [table, packs, imported, own]);

  return { values, ready: table !== null && (!withPacks || packs !== null), forCar };
}

// The user's limits for live values. They listen only while there are some:
// without a limit no reading passes through here. They hold on every page,
// so the driving mode warns as well.
import { on } from "../api";
import { toast } from "../components/Toast";
import { translator } from "../i18n";
import { LimitWatch, type Limit } from "../lib/limits";
import { createStore, useStore } from "../lib/store";
import { warningTone } from "../lib/tone";
import { limitQuantity, quantity, turned } from "../lib/units";

const tr = translator("caruspex::LivePage");
const STORE_KEY = "caruspex.liveLimits";
// Keys of packs and imported values start here. They are numbered as they
// are loaded, so their limits are not kept for the next start.
const FIRST_CUSTOM_KEY = 0x100000;

// By live key. A plain object: the store compares slices by their keys, and
// two Maps would always look the same to it.
export type Limits = Readonly<Record<number, Limit>>;

interface LimitState {
  limits: Limits;
  sound: boolean;
}

export const hasLimits = (limits: Limits): boolean => Object.keys(limits).length > 0;
const list = (limits: Limits): [number, Limit][] => Object.entries(limits).map(([key, l]) => [Number(key), l]);

// Only the sides that are numbers. 0 l/100 km are endless km/l, which JSON
// keeps as null, and every reading is above that.
function usable(limit: Limit | null | undefined): Limit | null {
  const kept: Limit = {};
  if (Number.isFinite(limit?.low)) kept.low = limit!.low;
  if (Number.isFinite(limit?.high)) kept.high = limit!.high;
  return Object.keys(kept).length > 0 ? kept : null;
}

function load(): LimitState {
  const state: LimitState = { limits: {}, sound: true };
  try {
    const saved = JSON.parse(localStorage.getItem(STORE_KEY) ?? "null") as { limits?: [number, Limit][]; sound?: boolean } | null;
    if (!saved) return state;
    const limits = (Array.isArray(saved.limits) ? saved.limits : [])
      .map(([key, l]): [number, Limit | null] => [key, usable(l)])
      .filter((entry): entry is [number, Limit] => typeof entry[0] === "number" && entry[1] !== null);
    return { limits: Object.fromEntries(limits), sound: saved.sound !== false };
  } catch {
    return state;
  }
}

function save(): void {
  const { limits, sound } = limitStore.get();
  try {
    localStorage.setItem(STORE_KEY, JSON.stringify({ limits: list(limits).filter(([key]) => key < FIRST_CUSTOM_KEY), sound }));
  } catch {
    // Without storage the limits only last for this session.
  }
}

export const limitStore = createStore<LimitState>(load());
const watch = new LimitWatch();
let unlisten: (() => void) | null = null;

function follow(): void {
  const wanted = hasLimits(limitStore.get().limits);
  if (!wanted) {
    unlisten?.();
    unlisten = null;
    watch.clear();
    return;
  }
  if (unlisten) return;
  const stops = [
    on("live_values", ({ rows }) => {
      const { limits, sound } = limitStore.get();
      const now = performance.now();
      let beep = false;
      for (const row of rows) {
        const limit = row.text ? undefined : limits[row.pid];
        const event = limit && watch.check(row.pid, row.value, limit, now);
        if (!event) continue;
        beep = true;
        if (event.kind === "again") continue; // the tone alone reminds
        const value = quantity(row.value, row.unit, 1, row.name);
        const at = limitQuantity(event.limit, row.unit, row.name);
        toast(
          (event.side === "high") !== turned(row.unit) ? tr("%1: %2, über deiner Grenze von %3", row.name, value, at) : tr("%1: %2, unter deiner Grenze von %3", row.name, value, at),
          "warning",
          8000,
        );
      }
      if (beep && sound) warningTone();
    }),
    on("closed", () => watch.clear()),
    on("car_switched", () => watch.clear()),
  ];
  unlisten = () => stops.forEach((stop) => stop());
}

// Called once when the window starts.
export const startLiveLimits = follow;

export function setLimit(key: number, limit: Limit | null): void {
  const limits: Record<number, Limit> = { ...limitStore.get().limits };
  const kept = usable(limit);
  if (kept) limits[key] = kept;
  else delete limits[key];
  watch.forget(key);
  limitStore.set({ limits });
  save();
  follow();
}

export function setLimitSound(sound: boolean): void {
  limitStore.set({ sound });
  save();
}

export function useLimits(): Limits {
  return useStore(limitStore, (s) => s.limits);
}

export function useLimitSound(): boolean {
  return useStore(limitStore, (s) => s.sound);
}

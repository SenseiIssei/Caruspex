// The owner's own boards: which live values stand on them, in which form and
// size. Kept with the car in the garage, so a backup has them too; a car
// without a VIN has one set for this device.
import { carValue } from "./carAccess";
import { useMemo } from "react";
import type { CustomRow, GarageBoard, GarageBoardTile } from "../api";
import { carKey, MAX_BOARDS, setBoards, useGarage } from "./garage";
import { createStore, useStore } from "../lib/store";

export const FORMS = ["number", "round", "bar", "history"] as const;
export const SIZES = ["small", "wide", "large"] as const;
export type TileForm = (typeof FORMS)[number];
export type TileSize = (typeof SIZES)[number];

export interface BoardTile {
  // pidRef(), packRef(), ownRef() or an optional combined tile.
  value: string;
  form: TileForm;
  size: TileSize;
}

export interface Board {
  // Empty: it has the name the page gives it.
  name: string;
  tiles: BoardTile[];
}

// More would neither be read at a useful pace nor fit on a screen.
export const MAX_TILES = 12;
export { MAX_BOARDS };
export const MAX_NAME = 40;

export const pidRef = (key: number): string => `pid:${key}`;

// Values of packs get a new key with every start, so they are kept by what
// they ask. The English short name tells two values of one answer apart.
export const packRef = (pack: string, row: CustomRow): string => ["pack", pack, row.header, row.request, row.shortNameEn ?? row.shortName].join("|");

// Imported values too; their name tells them apart, as in the imported file.
export const ownRef = (row: CustomRow): string => ["own", row.header, row.request, row.name].join("|");

// What a tile of a value that is not there can still be called.
export const refName = (ref: string): string =>
  ref.startsWith("pack|") ? ref.split("|").slice(4).join("|") : ref.startsWith("own|") ? ref.split("|").slice(3).join("|") : "";

// From the garage file or the storage of the browser: whatever does not fit
// is left out.
export function cleanBoards(raw: unknown): Board[] {
  if (!Array.isArray(raw)) return [];
  const pick = <T extends string>(all: readonly T[], v: unknown): T => (all.includes(v as T) ? (v as T) : all[0]!);
  return (raw as Partial<GarageBoard>[])
    .filter((b) => b && Array.isArray(b.tiles))
    .slice(0, MAX_BOARDS)
    .map((b) => ({
      name: typeof b.name === "string" ? b.name.slice(0, MAX_NAME) : "",
      tiles: (b.tiles as Partial<GarageBoardTile>[])
        .filter((x) => typeof x?.value === "string" && /^(pid:\d+$|pack\||own\||tile:fuel-below-empty$|tile:dte-below-empty$)/.test(x.value))
        .slice(0, MAX_TILES)
        .map((x) => ({ value: x.value!, form: pick(FORMS, x.form), size: pick(SIZES, x.size) })),
    }));
}

// The board of a car whose owner has not made one: of these the values it has.
const FIRST: readonly [number, TileForm, TileSize][] = [
  [0x0d, "round", "large"],
  [0x0c, "round", "large"],
  [0x5b, "bar", "wide"],
  [0x04, "history", "wide"],
  [0x05, "bar", "wide"],
  [0x42, "number", "small"],
  [0x0f, "number", "small"],
  [0x2f, "bar", "wide"],
  [0x46, "number", "small"],
  [0x5c, "number", "small"],
];

export function firstBoard(supported: readonly number[]): Board {
  const has = (pid: number) => supported.length === 0 || supported.includes(pid);
  return { name: "", tiles: FIRST.filter(([pid]) => has(pid)).map(([pid, form, size]) => ({ value: pidRef(pid), form, size })) };
}

// --- Without a car in the garage ------------------------------------------------

const KEY = "caruspex.boards";

function load(): Board[] {
  try {
    return cleanBoards(JSON.parse(localStorage.getItem(KEY) ?? "null"));
  } catch {
    return [];
  }
}

const loose = createStore<{ boards: Board[] }>({ boards: load() });

// The boards of this car and how to change them. None were made: empty.
export function useBoards(carId: string): [Board[], (boards: Board[]) => void] {
  const stored = useGarage((s) => (carId ? s.cars.find((c) => carKey(c) === carId) : undefined));
  const here = useStore(loose, (s) => s.boards);
  const kept = useMemo(() => cleanBoards(carValue("Boards", stored)), [carValue("Boards", stored)]);
  if (stored) return [kept, (boards) => setBoards(carId, boards)];
  return [
    here,
    (boards) => {
      loose.set({ boards });
      try {
        localStorage.setItem(KEY, JSON.stringify(boards));
      } catch {
        // Without storage the boards only last for this session.
      }
    },
  ];
}

// --- The last minute of a value ---------------------------------------------------

export const HISTORY_SECONDS = 60;
// Closer together the points would lie on the same pixel.
const APART = 0.5;
// Longer without a reading is a break, not a straight line.
const BREAK = 10;

export class History {
  readonly times: number[] = [];
  readonly values: number[] = [];

  /** Whether the picture changes with it. */
  add(time: number, value: number): boolean {
    const { times, values } = this;
    const last = times.length - 1;
    if (last >= 0 && (time < times[last]! || time - times[last]! > BREAK)) times.length = values.length = 0;
    else if (last >= 0 && time - times[last]! < APART) return false;
    const full = times.length > 0 && time - times[0]! >= HISTORY_SECONDS;
    const flat = values.every((v) => v === value);
    times.push(time);
    values.push(value);
    while (time - times[0]! > HISTORY_SECONDS) {
      times.shift();
      values.shift();
    }
    // A value that stood still for the whole minute stays the same line.
    return !(full && flat);
  }
}

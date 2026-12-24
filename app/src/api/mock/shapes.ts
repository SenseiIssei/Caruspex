// The body shapes in catalog.json (app/scripts/extract-catalog.py): the
// packed rows of crates/caruspex-vehicles/src/generated/shapes.rs, one text
// per generation, read here like crates/caruspex-vehicles/src/shapes.rs does.
import type { BodyShape } from "../types";

// Name, then the lowest value and the step of a number, or the words.
type Field = [string, number, number] | [string, string[]];

export interface ShapeData {
  shapeFields: Field[];
  // Base64 by "brand|model|generation": per row the body, 8 bytes of mask and
  // one byte per field it sets.
  shapes: Record<string, string>;
}

const MASK_BYTES = 8;

export function bodyShapes(data: ShapeData, key: string): BodyShape[] {
  const bytes = Uint8Array.from(atob(data.shapes[key] ?? ""), (c) => c.charCodeAt(0));
  const out: BodyShape[] = [];
  let at = 0;
  while (at < bytes.length) {
    const body = bytes[at]!;
    const mask = bytes.subarray(at + 1, at + 1 + MASK_BYTES);
    at += 1 + MASK_BYTES;
    const values: BodyShape["values"] = {};
    data.shapeFields.forEach((f, i) => {
      if (!((mask[i >> 3]! >> (i & 7)) & 1)) return;
      const byte = bytes[at++]!;
      values[f[0]] = f.length === 2 ? f[1][byte]! : Math.round((f[1] + f[2] * byte) * 10000) / 10000;
    });
    out.push({ body, values });
  }
  return out;
}

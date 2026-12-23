// The detailed parts by their id. layout.ts says where a part is and how
// large; here it gets its form. A part nobody knows stays the plain body of
// layout.ts (scene.ts draws it).
import type * as THREE from "three";
import type { CarLayout, Part, Tube, Wheel } from "../layout";
import { buildCabin, buildCabinTube } from "./cabin";
import { buildDriveline, buildDrivelineTube } from "./driveline";
import { buildEngine, buildEngineTube } from "./engine";
import { partsLayout, wheelKey, type PartsInput } from "./input";
import { Kit } from "./kit";
import { buildSystems, buildSystemsTube } from "./systems";
import { buildBrake, buildCorner, buildWheel } from "./wheels";

export function partDetail(part: Part, layout: CarLayout, quality: number): THREE.BufferGeometry | null {
  const k = new Kit(quality);
  for (const build of [buildEngine, buildDriveline, buildCabin, buildSystems]) if (build(k, part, layout)) return k.build();
  return null;
}

export function tubeDetail(tube: Tube, layout: CarLayout, quality: number): THREE.BufferGeometry | null {
  const k = new Kit(quality);
  for (const build of [buildEngineTube, buildDrivelineTube, buildCabinTube, buildSystemsTube]) if (build(k, tube, layout)) return k.build();
  return null;
}

export function wheelDetail(w: Wheel, layout: CarLayout, quality: number): { wheel: THREE.BufferGeometry | null; brake: THREE.BufferGeometry | null; corner: THREE.BufferGeometry | null } {
  const make = (build: (k: Kit, w: Wheel, layout: CarLayout) => boolean) => {
    const k = new Kit(quality);
    return build(k, w, layout) ? k.build() : null;
  };
  return { wheel: make(buildWheel), brake: make(buildBrake), corner: make(buildCorner) };
}

// One part ready for the graphics card, as kit.ts packs it.
export interface PackedPart {
  // "part:<id>", "tube:<id>" or "wheel:<wheelKey>:wheel|brake|corner".
  key: string;
  position: Float32Array;
  look: Int8Array;
  index: Uint16Array | Uint32Array;
  // The ball round it: middle and radius.
  ball: [number, number, number, number];
}

export function buildDetails(input: PartsInput, quality: number): PackedPart[] {
  const layout = partsLayout(input) as CarLayout;
  const out: PackedPart[] = [];
  const add = (key: string, geo: THREE.BufferGeometry | null) => {
    if (!geo) return;
    geo.computeBoundingSphere();
    const { center, radius } = geo.boundingSphere!;
    const normal = geo.getAttribute("normal") as THREE.InterleavedBufferAttribute;
    out.push({
      key,
      position: geo.getAttribute("position").array as Float32Array,
      look: normal.data.array as Int8Array,
      index: geo.index!.array as Uint16Array | Uint32Array,
      ball: [center.x, center.y, center.z, radius],
    });
  };
  for (const part of layout.parts) {
    const geo = partDetail(part, layout, quality);
    if (geo && part.tilt) geo.rotateZ(part.tilt);
    add(`part:${part.id}`, geo);
  }
  for (const tube of layout.tubes) add(`tube:${tube.id}`, tubeDetail(tube, layout, quality));
  const seen = new Set<string>();
  for (const w of layout.wheels) {
    const key = wheelKey(w);
    if (w.moto || seen.has(key)) continue;
    seen.add(key);
    for (const [piece, geo] of Object.entries(wheelDetail(w, layout, quality))) add(`wheel:${key}:${piece}`, geo);
  }
  return out;
}

export const buffersOf = (parts: PackedPart[]): ArrayBufferLike[] => parts.flatMap((p) => [p.position.buffer, p.look.buffer, p.index.buffer]);

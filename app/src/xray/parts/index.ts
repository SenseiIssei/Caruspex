// The detailed parts by their id. layout.ts says where a part is and how
// large; here it gets its form. A part nobody knows stays the plain body of
// layout.ts (scene.ts draws it).
import type * as THREE from "three";
import type { CarLayout, Part, Tube, Wheel } from "../layout";
import { bodywork, buildBodywork } from "./bodywork";
import { buildCabin, buildCabinTube } from "./cabin";
import { buildDriveline, buildDrivelineTube } from "./driveline";
import { buildEngine, buildEngineTube } from "./engine";
import { partsLayout, wheelKey, type PartsInput } from "./input";
import { Kit } from "./kit";
import { buildMoto, buildMotoBrake, buildMotoTube, buildMotoWheel } from "./moto";
import { buildSystems, buildSystemsTube } from "./systems";
import { buildBrake, buildCorner, buildWheel } from "./wheels";

export function partDetail(part: Part, layout: CarLayout, quality: number): THREE.BufferGeometry | null {
  const k = new Kit(quality);
  for (const build of [buildMoto, buildEngine, buildDriveline, buildBodywork, buildCabin, buildSystems]) if (build(k, part, layout)) return k.build();
  return null;
}

export function tubeDetail(tube: Tube, layout: CarLayout, quality: number): THREE.BufferGeometry | null {
  const k = new Kit(quality);
  for (const build of [buildMotoTube, buildEngineTube, buildDrivelineTube, buildCabinTube, buildSystemsTube]) if (build(k, tube, layout)) return k.build();
  return null;
}

export function wheelDetail(w: Wheel, layout: CarLayout, quality: number): { wheel: THREE.BufferGeometry | null; brake: THREE.BufferGeometry | null; corner: THREE.BufferGeometry | null } {
  const make = (build: (k: Kit, w: Wheel, layout: CarLayout) => boolean) => {
    const k = new Kit(quality);
    return build(k, w, layout) ? k.build() : null;
  };
  if (w.moto) return { wheel: make(buildMotoWheel), brake: make(buildMotoBrake), corner: null };
  return { wheel: make(buildWheel), brake: make(buildBrake), corner: make(buildCorner) };
}

// One part ready for the graphics card, as kit.ts packs it.
export interface PackedPart {
  // "part:<id>", "tube:<id>" or "wheel:<wheelKey>:wheel|brake|corner";
  // bodywork as "part:<id>:clear" with its lines ":joints" and ":pressed".
  key: string;
  position: Float32Array;
  look: Int8Array | Int16Array;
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
    const sheet = bodywork(part, layout, quality)?.pack(part.center);
    if (!sheet) continue;
    const ball = ballOf(sheet.position);
    out.push({ key: `part:${part.id}:clear`, position: sheet.position, look: sheet.look, index: sheet.index, ball });
    // Lines have no surface; their numbers stay empty.
    for (const lines of ["joints", "pressed"] as const) {
      const n = sheet[lines].length / 3;
      if (n) out.push({ key: `part:${part.id}:${lines}`, position: sheet[lines], look: new Int8Array(n * 4), index: Uint32Array.from({ length: n }, (_, i) => i), ball });
    }
  }
  for (const tube of layout.tubes) add(`tube:${tube.id}`, tubeDetail(tube, layout, quality));
  const seen = new Set<string>();
  for (const w of layout.wheels) {
    const key = wheelKey(w);
    if (seen.has(key)) continue;
    seen.add(key);
    for (const [piece, geo] of Object.entries(wheelDetail(w, layout, quality))) add(`wheel:${key}:${piece}`, geo);
  }
  return out;
}

// The ball round points: the middle of their box, the farthest of them.
function ballOf(p: Float32Array): PackedPart["ball"] {
  const lo = [Infinity, Infinity, Infinity];
  const hi = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < p.length; i++) {
    lo[i % 3] = Math.min(lo[i % 3]!, p[i]!);
    hi[i % 3] = Math.max(hi[i % 3]!, p[i]!);
  }
  const [x, y, z] = [0, 1, 2].map((q) => (lo[q]! + hi[q]!) / 2) as [number, number, number];
  let r = 0;
  for (let i = 0; i < p.length; i += 3) r = Math.max(r, Math.hypot(p[i]! - x, p[i + 1]! - y, p[i + 2]! - z));
  return [x, y, z, r];
}

export const buffersOf = (parts: PackedPart[]): ArrayBufferLike[] => parts.flatMap((p) => [p.position.buffer, p.look.buffer, p.index.buffer]);

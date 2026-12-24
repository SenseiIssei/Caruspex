// The body of a truck, a tractor unit or a bus, from the numbers of
// ../../heavy.ts: the closed forms as skins cut into panels (cab.ts, bonnet.ts,
// bus.ts, cargo.ts), and what is fixed to them (fittings.ts).
import type * as THREE from "three";
import type { PackedPart } from "../../parts";
import { scalePoints } from "../../scale";
import { stroke } from "../curves";
import type { BodyInput } from "../input";
import { packBody, type BodyPanel, type PackedBody } from "../panels";
import { conventional } from "./bonnet";
import { bus } from "./bus";
import { cabover } from "./cab";
import { cargoBox, fins, lampFrames, rearGuards, sideGuard, skirts } from "./cargo";
import { fittings, type Fittings } from "./fittings";
import type { Fine } from "./skin";

export type PackedMesh = Omit<PackedPart, "key">;

export interface HeavyParts {
  // What differs between the sides, each drawn on its side only; both are
  // built as a left side.
  left: PackedBody | null;
  right: PackedBody | null;
  fittings: Record<keyof Fittings, PackedMesh>;
}

export type PackedHeavy = PackedBody & { heavy: HeavyParts };

export interface HeavyModel {
  panels: BodyPanel[];
  left: BodyPanel[];
  right: BodyPanel[];
  fit: Fittings;
}

export function buildHeavy(b: BodyInput, cell = 0.0135): HeavyModel {
  const model = buildBig(b, cell);
  const { scale } = b.heavy!;
  if (scale) {
    for (const p of [...model.panels, ...model.left, ...model.right]) {
      scalePoints(scale, p.position, p.normal);
      scalePoints(scale, p.edges);
      scalePoints(scale, p.creases);
    }
    for (const kit of Object.values(model.fit)) kit.bend((position: number[], normal: number[]) => scalePoints(scale, position, normal));
  }
  return model;
}

function buildBig(b: BodyInput, cell: number): HeavyModel {
  const h = b.heavy!;
  const { plan: p } = h;
  const fine: Fine = { k: Math.min(2.2, cell / 0.0135) };
  const fit = fittings(fine.k > 1.3 ? 0.5 : 1);
  const out: HeavyModel = { panels: [], left: [], right: [], fit };
  if (h.kind === "citybus" || h.kind === "coach") return { ...out, ...bus(b, h, fine, fit) };
  const half = b.width / 2;
  const bonnet = h.cab === "conventional";
  out.panels.push(...(bonnet ? conventional : cabover)(b, h, fine, fit));
  rearGuards(b, h, fit);
  lampFrames(h, fit);
  if (h.cargo) {
    out.panels.push(...cargoBox(h, fine, fit));
    sideGuard(b, h, fit, p.frontAxle - p.r - 2.05);
    return out;
  }
  // A tractor: fairings between the axles and, behind a high cab, fins.
  out.panels.push(...skirts(b, h, fine, fit, p.frontAxle - p.r - (bonnet ? 0.16 : 0.17), bonnet ? p.r * 2 - 0.05 : 1.02));
  if (p.cabHeight > p.shieldTop + 0.45) {
    const lean = bonnet ? 0.05 : 0;
    const wall = stroke([[1, half - 0.016 - lean], [2, half - 0.028 - lean], [3, half - 0.066 - lean * 0.8], [p.cabHeight, half - 0.137 - lean * 0.2]], 0.3);
    out.panels.push(...fins(wall, p.cabBack, 1.3, p.cabHeight - 0.34, fine));
  }
  return out;
}

function packed(geo: THREE.BufferGeometry): PackedMesh {
  const { center, radius } = geo.boundingSphere!;
  return {
    position: geo.getAttribute("position").array as Float32Array,
    look: (geo.getAttribute("normal") as THREE.InterleavedBufferAttribute).data.array as Int8Array,
    index: geo.index!.array as Uint16Array | Uint32Array,
    ball: [center.x, center.y, center.z, radius],
  };
}

export function packHeavy(m: HeavyModel): PackedHeavy {
  const side = (panels: BodyPanel[]) => (panels.length ? packBody({ panels }) : null);
  const meshes = Object.fromEntries(Object.entries(m.fit).map(([key, kit]) => [key, packed(kit.build())])) as HeavyParts["fittings"];
  return { ...packBody(m), heavy: { left: side(m.left), right: side(m.right), fittings: meshes } };
}

// Everything that can be handed over instead of copied.
export function buffersOf(p: PackedBody & Partial<PackedHeavy>): ArrayBufferLike[] {
  const body = (q: PackedBody) => [q.position.buffer, q.look.buffer, q.index.buffer, q.edges.buffer, q.creases.buffer];
  const { heavy } = p;
  if (!heavy) return body(p);
  return [p, heavy.left, heavy.right].flatMap((q) => (q ? body(q) : [])).concat(Object.values(heavy.fittings).flatMap((q) => [q.position.buffer, q.look.buffer, q.index.buffer]));
}

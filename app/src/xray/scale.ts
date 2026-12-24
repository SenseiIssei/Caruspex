// Light trucks and small buses. Their cab, frame and boxes are laid out in
// the size of a big truck, where every part has its place, and brought down
// to their own size as a whole: by one number for the width, and above the
// wheels by a second one where the cab is lower than that.
import { clampInside, makeHull, type CarLayout, type Part, type Vec3 } from "./layout";
import type { Profile } from "./shape";

export interface Scale {
  // Everything times this.
  by: number;
  // From this height of the big truck upwards the heights are also taken
  // times `above`; the wheels below stay round.
  knee: number;
  above: number;
}

export const heightOf = (s: Scale, y: number): number => s.by * (y <= s.knee ? y : s.knee + (y - s.knee) * s.above);
const pointOf = (s: Scale, p: Vec3): Vec3 => [p[0] * s.by, heightOf(s, p[1]), p[2] * s.by];

function partOf(s: Scale, part: Part): Part {
  const { by } = s;
  const size: Vec3 = [part.size[0] * by, part.size[1] * by, part.size[2] * by];
  const center = pointOf(s, part.center);
  // What lies above the knee gets lower; a tilted part keeps its form.
  if (!part.tilt) {
    const round = part.shape === "cylinder";
    const tall = !round ? part.size[1] : part.axis === "y" ? part.size[0] : part.size[1];
    const low = heightOf(s, part.center[1] - tall / 2);
    const high = heightOf(s, part.center[1] + tall / 2);
    center[1] = (low + high) / 2;
    if (!round) size[1] = high - low;
    else if (part.axis === "y") size[0] = high - low;
    else size[1] = size[2] = high - low;
  }
  const explode = part.explode && (part.explode.map((v) => v * by) as Vec3);
  return { ...part, center, size, ...(explode && { explode }) };
}

function profileOf(s: Scale, p: Profile, from: number, to: number): Profile {
  const { by } = s;
  const share = (y: number) => heightOf(s, y * from) / to;
  // A lamp or grille hangs from an edge: both of its ends go with the height.
  const hung = <T extends { width: number; drop: number; height: number }>(edge: number, q: T): T => {
    const top = heightOf(s, edge - q.drop);
    return { ...q, width: q.width * by, drop: heightOf(s, edge) - top, height: top - heightOf(s, edge - q.drop - q.height) };
  };
  return {
    ...p,
    top: p.top.map(([u, y]) => [u, share(y)]),
    belt: share(p.belt),
    beltRear: share(p.beltRear),
    seams: p.seams.map((q) => ({ ...q, x: q.x * by, top: heightOf(s, q.top), bottom: heightOf(s, q.bottom) })),
    clearance: heightOf(s, p.clearance),
    headlight: { ...hung(p.noseTop, p.headlight), wrap: p.headlight.wrap * by },
    taillight: { ...hung(p.tailTop, p.taillight), wrap: p.taillight.wrap * by },
    grille: { ...hung(p.noseTop, p.grille), intakeWidth: p.grille.intakeWidth * by, intakeHeight: p.grille.intakeHeight * by },
    noseTop: heightOf(s, p.noseTop),
    tailTop: heightOf(s, p.tailTop),
    glassTop: heightOf(s, p.glassTop),
  };
}

// A finished layout in the size of a big truck, brought to its own size.
export function scaleLayout(big: CarLayout, s: Scale): CarLayout {
  const { by } = s;
  const { hull, size } = big;
  const height = heightOf(s, hull.height);
  const own = makeHull(hull.length * by, hull.width * by, height, profileOf(s, hull.profile, hull.height, height));
  // The underbody rises towards the ends by the same amount in every size.
  const at = (p: Vec3) => clampInside(own, pointOf(s, p), 0.03);
  const mm = (v: number) => Math.round(v * by);
  return {
    ...big,
    hull: own,
    frontAxle: big.frontAxle * by,
    rearAxle: big.rearAxle * by,
    wheels: big.wheels.map((w) => ({ ...w, center: pointOf(s, w.center), radius: w.radius * by, width: w.width * by })),
    parts: big.parts.map((p) => {
      const part = partOf(s, p);
      return { ...part, center: clampInside(own, part.center, 0.01) };
    }),
    tubes: big.tubes.map((t) => ({ ...t, points: t.points.map(at), radius: t.radius * by, ...(t.branches && { branches: t.branches.map((b) => b.map(at)) }), ...(t.explode && { explode: t.explode.map((v) => v * by) as Vec3 }) })),
    ecus: big.ecus.map((e) => ({ ...e, position: at(e.position) })),
    routes: big.routes.map((r) => ({ ...r, points: r.points.map(at) })),
    busLabels: big.busLabels.map((l) => ({ ...l, anchor: at(l.anchor) })),
    obd: at(big.obd),
    adapter: { ...big.adapter, socket: at(big.adapter.socket) },
    hub: at(big.hub),
    anchors: Object.fromEntries(Object.entries(big.anchors).map(([key, p]) => [key, at(p)])),
    size: { lengthMm: mm(size.lengthMm), widthMm: mm(size.widthMm), heightMm: Math.round(height * 1000), wheelbaseMm: mm(size.wheelbaseMm), trackMm: mm(size.trackMm), wheelMm: mm(size.wheelMm) },
  };
}

// Points and normals of a mesh (x, y, z one after the other), in place.
export function scalePoints(s: Scale, position: { [i: number]: number; length: number }, normal?: { [i: number]: number }): void {
  for (let i = 0; i < position.length; i += 3) {
    if (normal && position[i + 1]! > s.knee) {
      const y = normal[i + 1]! / s.above;
      const l = Math.hypot(normal[i]!, y, normal[i + 2]!) || 1;
      normal[i]! /= l;
      normal[i + 1] = y / l;
      normal[i + 2]! /= l;
    }
    position[i]! *= s.by;
    position[i + 1] = heightOf(s, position[i + 1]!);
    position[i + 2]! *= s.by;
  }
}

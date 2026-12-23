// The front and the rear face: where the lamps, the grille and the intake
// of shape.ts lie on the body. They are measured along the face from the
// middle outwards and on round the corner, so a lamp that wraps round
// follows the body on to the side.
import type { Lamp } from "../shape";
import type { BodyInput } from "./input";
import { distanceTo, outline, type Point } from "./curves";
import type { Field } from "./mesh";
import type { CarSurface } from "./surface";

type C = [number, number] | [number, number, number];

export interface LampPlace {
  g: Field;
  // Along the face: inner and outer end; heights of the edges there.
  s0: number;
  s1: number;
  top: number;
  height: number;
  rise: number;
  kind: "round" | "box" | "swept" | "tall";
  twin: boolean;
  bar: boolean;
  // How much sooner a tall lamp starts at a height.
  lean: (y: number) => number;
}

export interface Opening {
  g: Field;
  // Half the width in the middle opening, 0 for a side one.
  half: number;
  from: number;
  low: number;
  high: number;
}

export interface Face {
  // Distance along the face to a point.
  along: (x: number, y: number, z: number) => number;
  // The point on the skin at a distance and height.
  point: (d: number, y: number) => [number, number, number];
  lamp: LampPlace | null;
  grille: Opening[];
  intake: Opening[];
}

const WEIGHT = 0.75;

export function faceOf(b: BodyInput, s: CarSurface, end: "front" | "rear"): Face {
  const { at, sill } = s;
  const p = b.profile;
  const half = b.width / 2;
  const dir = end === "front" ? 1 : -1;
  const middle = end === "front" ? (y: number) => at.front + s.nose(y) : (y: number) => at.rear + s.tail(y);
  const sweep = end === "front" ? s.noseSweep : s.tailSweep;
  const along = (x: number, y: number, z: number) => z + WEIGHT * Math.max(0, dir * (middle(y) - x));

  const points = new Map<number, [number, number, number][]>();
  const row = (y: number) => {
    const key = Math.round(y * 500);
    let list = points.get(key);
    if (!list) {
      list = [];
      // Out along the face, then back along the side.
      for (let z = 0; z < half - 0.12; z += 0.02) list.push([hit(middle(y) + dir * 0.05, y, z, -dir, 0), y, z]);
      const x0 = list[list.length - 1]![0];
      for (let k = 0.012; k < 0.8; k += 0.02) {
        const x = x0 - dir * k;
        list.push([x, y, hit(half + 0.05, y, x, 0, -1)]);
      }
      points.set(key, list);
    }
    return list;
  };
  // Marches on to the skin along x (dx) or z (dz).
  const hit = (start: number, y: number, other: number, dx: number, dz: number) => {
    let q = start;
    for (let i = 0; i < 60; i++) {
      const f = dx ? s.f(q, y, other) : s.f(other, y, q);
      if (f < 0.0004) break;
      q += (dx || dz) * f * 0.7;
    }
    return q;
  };
  const point = (d: number, y: number): [number, number, number] => {
    const list = row(y);
    for (let i = 1; i < list.length; i++) {
      const a = list[i - 1]!;
      const c = list[i]!;
      const da = along(...a);
      const dc = along(...c);
      if (dc >= d) {
        const t = dc - da > 1e-6 ? Math.max(0, (d - da) / (dc - da)) : 0;
        return [a[0] + (c[0] - a[0]) * t, y, a[2] + (c[2] - a[2]) * t];
      }
    }
    return list[list.length - 1]!;
  };

  const zc = half - 0.1;
  const corner = zc + WEIGHT * sweep(zc);
  // How much sooner the corner comes at a height, where the body leans in.
  const lean = (y: number) => {
    const x = middle(y) - dir * 0.4;
    return Math.max(0, s.side(x, s.light(x)) - s.side(x, y) - 0.012);
  };
  const place = (lamp: Lamp, faceTop: number): LampPlace | null => {
    const room = faceTop - (sill + 0.12);
    const k = lamp.drop + lamp.height > room && lamp.drop > 0 ? Math.max(0.2, room / (lamp.drop + lamp.height)) : 1;
    const round = lamp.round < 3.2;
    const tall = lamp.height > lamp.width;
    const swept = !round && !tall && lamp.wrap > 0.02;
    // The outlines of shape.ts are cautious: a wrapped lamp is longer.
    const height = Math.max(0.045, lamp.height * k * (swept ? 1.12 : 1));
    const width = lamp.width * (swept ? 1.38 : 1);
    const top = faceTop - lamp.drop * k + (swept ? 0.012 : 0);
    const s1 = corner + (lamp.wrap > 0 ? lamp.wrap * 0.75 : lamp.wrap) + 0.02;
    const s0 = Math.max(0.12, s1 - width);
    const w = s1 - s0;
    if (w < 0.05) return null;
    const h = height;
    const rise = lamp.rise + (swept && end === "front" ? 0.03 : 0);
    const soft = Math.min(0.03, (h * 1.6) / Math.max(3, lamp.round));
    let d: (u: number, v: number) => number;
    if (round) {
      const circle = (cx: number, rx: number, ry: number) => (u: number, v: number) => {
        const q = Math.hypot((u - cx) / rx, (v + h / 2) / ry);
        return (q - 1) * Math.min(rx, ry);
      };
      if (lamp.twin) {
        const r = Math.min(w / 4 - 0.004, h / 2);
        const a = circle(w * 0.25, r, r);
        const c = circle(w * 0.75, r, r);
        d = (u, v) => Math.min(a(u, v), c(u, v));
      } else {
        const r = Math.min(w, h) / 2;
        d = Math.max(w, h) / Math.min(w, h) < 1.35 ? circle(w - r, r, r) : circle(w / 2, w / 2, h / 2);
      }
    } else {
      const shape: C[] = swept
        ? end === "front"
          ? [[0, -h * 0.86, soft * 0.6], [w * 0.32, -h, soft * 2], [w * 0.78, -h * 0.94, 0.05], [w, -h * 0.42, soft], [w * 0.985, -h * 0.02, soft * 0.5], [w * 0.62, h * 0.02, 0.2], [0.01, -h * 0.26, soft * 0.6]]
          : [[0.02, -h * 0.94, soft], [w * 0.9, -h, 0.03], [w, -h * 0.5, soft], [w * 0.95, 0, soft], [w * 0.5, 0, 0.1], [0, -h * 0.16, soft]]
        : [[0, -h, soft], [w, -h, soft], [w, 0, soft], [0, 0, soft]];
      d = distanceTo(outline(shape, soft));
    }
    const g: Field = (x, y, z) => {
      const back = dir * (middle(y) - x);
      if (back > 0.75 || back < -0.1) return Math.max(0.05, Math.abs(back) - 0.7);
      const u = along(x, y, z) - s0 + (tall ? lean(y) : 0);
      return d(u, y - top - rise * (u / w - 0.5));
    };
    return { g, s0, s1, top, height: h, rise, kind: round ? "round" : tall ? "tall" : swept ? "swept" : "box", twin: lamp.twin, bar: lamp.bar, lean: tall ? lean : () => 0 };
  };
  const lamp = end === "front" ? place(p.headlight, at.noseTop) : p.rearFace < 0 || b.shape.style === "pickup" ? null : place(p.taillight, at.tailTop);

  const grille: Opening[] = [];
  const intake: Opening[] = [];
  if (end === "front") {
    const face = (d: (z: number, y: number) => number): Field => (x, y, z) => Math.max(d(z, y), at.front - 0.55 - x);
    const box = (z0: number, z1: number, low: number, high: number, r: number, lean: number): Opening => {
      const c: C[] = z0 <= 0
        ? [[-z1 - lean, high, r], [z1 + lean, high, r], [z1 - lean, low, r], [-z1 + lean, low, r]]
        : [[z0 - lean * 0.4, high, r], [z1 + lean, high, r], [z1 - lean, low, r], [z0 + lean * 0.6, low, r]];
      const poly: Point[] = outline(c, r);
      return { g: face(distanceTo(poly)), half: z0 <= 0 ? z1 : 0, from: Math.max(0, z0), low, high };
    };
    const { grille: q } = p;
    const inner = lamp ? point(lamp.s0, lamp.top - lamp.height / 2)[2] - 0.022 : half - 0.2;
    const top = at.noseTop - q.drop + (lamp?.kind === "swept" && q.height < 0.09 ? 0.006 : 0);
    const low = Math.max(sill + 0.13, top - q.height);
    const beside = lamp !== null && low < lamp.top && top > lamp.top - lamp.height;
    const w = Math.min(q.width, beside ? inner : half - 0.14);
    const r = Math.min(0.045, (Math.min(q.height, w) * 1.7) / Math.max(3.4, q.round));
    if (q.openings > 0 && top - low > 0.02 && w > 0.04) {
      if (q.openings === 2) grille.push(box(0.014, w, low, top, Math.max(r, 0.018), 0.012));
      else grille.push(box(0, w, low, top, r, q.round >= 9 ? 0 : 0.01));
    }
    if (q.intakeWidth > 0.02 && q.intakeHeight > 0.02) {
      const a = sill + 0.075;
      const c = Math.min(a + q.intakeHeight * 1.35, q.openings > 0 ? low - 0.05 : at.noseTop - 0.14);
      if (c - a > 0.03) {
        const wide = Math.min(q.intakeWidth * 0.86, half - 0.3);
        intake.push(box(0, wide, a, c, 0.028, -0.018));
        // Openings for the fog lamps beside it, where there is room.
        const from = wide + 0.075;
        const to = half - 0.15;
        if (to - from > 0.13 && q.intakeHeight > 0.07) intake.push(box(from, to, a + 0.012, c - 0.012, 0.022, 0.012));
      }
    }
  }
  return { along, point, lamp, grille, intake };
}

// What is fixed to the body of a truck or bus, out of the kit of the parts:
// strips and rails along the surface, mudguards, mirrors, lamps, wipers,
// steps, handles and plates. Own work; plates and displays carry no text.
import * as THREE from "three";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import type { Vec3 } from "../../layout";
import { F, Kit, type Finish as Surface, type P2 } from "../../parts/kit";
import { rounded, shell } from "../details";
import type { Field } from "../mesh";
import { FINISHES } from "../panels";

export const paint = FINISHES.indexOf("paint") as never;
export const glass = FINISHES.indexOf("glass") as never;
export const trim = FINISHES.indexOf("trim") as never;
export const lens = FINISHES.indexOf("lamp") as never;

// Drawn as lacquer like the body, as solid parts, and as lit lamps; all of
// them on the left and mirrored. What only one side has is in the last two,
// in the coordinates of the vehicle.
export interface Fittings {
  clear: Kit;
  solid: Kit;
  head: Kit;
  tail: Kit;
  onlyClear: Kit;
  onlySolid: Kit;
}

export const fittings = (quality: number): Fittings => ({
  clear: new Kit(quality),
  solid: new Kit(quality),
  head: new Kit(quality),
  tail: new Kit(quality),
  onlyClear: new Kit(quality),
  onlySolid: new Kit(quality),
});

// --- Points on the body ------------------------------------------------------------

// Marches from outside along x or z on to the surface.
export function faceX(f: Field, dir: 1 | -1, from: number, y: number, z: number): number {
  let x = from;
  for (let i = 0; i < 60; i++) {
    const d = f(x, y, z);
    // Past the end of the face there is nothing to meet.
    if (d < 0.0004 || dir * (from - x) > 1.5) break;
    x -= dir * d * 0.8;
  }
  return x;
}
export function sideZ(f: Field, from: number, x: number, y: number): number {
  let z = from;
  for (let i = 0; i < 60; i++) {
    const d = f(x, y, z);
    if (d < 0.0004 || from - z > 0.8) break;
    z -= d * 0.8;
  }
  return z;
}
// A line across the face at a height, from z0 to z1, moved out by off.
export function acrossFace(f: Field, dir: 1 | -1, from: number, y: number, z0: number, z1: number, off: number, n = 10): Vec3[] {
  return Array.from({ length: n + 1 }, (_, i): Vec3 => {
    const z = z0 + ((z1 - z0) * i) / n;
    return [faceX(f, dir, from, y, z) + dir * off, y, z];
  });
}

// The point of the front at a height whose measure u (out along the face,
// then back round the corner) is d.
export function onFace(f: Field, front: number, u: (x: number, z: number) => number, z0: number, z1: number, d: number, y: number): Vec3 {
  let best: Vec3 = [front, y, d];
  let miss = 9;
  for (let z = z0; z < z1; z += 0.008) {
    const x = faceX(f, 1, front + 0.05, y, z);
    const e = Math.abs(u(x, z) - d);
    if (e < miss) {
      miss = e;
      best = [x, y, z];
    }
  }
  return best;
}

// --- Pieces ------------------------------------------------------------------------

interface Frame {
  p: Vec3;
  // The two directions of the section.
  a: Vec3;
  b: Vec3;
}

const cross = (a: Vec3, b: Vec3): Vec3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (v: Vec3): Vec3 => {
  const l = Math.hypot(...v) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
};

// A closed section drawn along frames, with flat sides and flat ends.
// half: an end in the middle stays open, the other half goes on there.
export function sweep(k: Kit, frames: Frame[], section: P2[], half = false): void {
  let area = 0;
  section.forEach((q, i) => {
    const r = section[(i + 1) % section.length]!;
    area += q[0] * r[1] - r[0] * q[1];
  });
  const s = area < 0 ? [...section].reverse() : section;
  const first = frames[0]!;
  const last = frames[frames.length - 1]!;
  const next = frames[1]!;
  const along = [next.p[0] - first.p[0], next.p[1] - first.p[1], next.p[2] - first.p[2]] as Vec3;
  const c = cross(first.a, first.b);
  const flip = c[0] * along[0] + c[1] * along[1] + c[2] * along[2] < 0;
  const position: number[] = [];
  const normal: number[] = [];
  const index: number[] = [];
  const put = (f: Frame, q: P2, n: Vec3) => {
    for (let i = 0; i < 3; i++) position.push(f.p[i]! + f.a[i]! * q[0] + f.b[i]! * q[1]);
    normal.push(...n);
    return position.length / 3 - 1;
  };
  const face = (x: number, y: number, z: number) => (flip ? index.push(x, z, y) : index.push(x, y, z));
  for (let i = 0; i < s.length; i++) {
    const q = s[i]!;
    const r = s[(i + 1) % s.length]!;
    const l = Math.hypot(r[0] - q[0], r[1] - q[1]);
    if (l < 1e-7) continue;
    const n: P2 = [(r[1] - q[1]) / l, -(r[0] - q[0]) / l];
    let before = -1;
    for (const f of frames) {
      const w: Vec3 = [f.a[0] * n[0] + f.b[0] * n[1], f.a[1] * n[0] + f.b[1] * n[1], f.a[2] * n[0] + f.b[2] * n[1]];
      const v = put(f, q, w);
      put(f, r, w);
      if (before >= 0) {
        face(before, before + 1, v + 1);
        face(before, v + 1, v);
      }
      before = v;
    }
  }
  for (const [f, side] of [[first, -1], [last, 1]] as const) {
    if (half && f.p[2] === 0) continue;
    const g = cross(f.a, f.b);
    const d = side * (flip ? -1 : 1);
    const n = unit([g[0] * d, g[1] * d, g[2] * d]);
    // A fan from the middle is enough: the sections are nearly convex.
    const mid: P2 = [s.reduce((m, q) => m + q[0], 0) / s.length, s.reduce((m, q) => m + q[1], 0) / s.length];
    const m = put(f, mid, n);
    const ring = s.map((q) => put(f, q, n));
    ring.forEach((v, i) => {
      const w = ring[(i + 1) % ring.length]!;
      if (side > 0) face(m, v, w);
      else face(m, w, v);
    });
  }
  k.mesh(position, normal, index);
}

// A rectangle with small bevels as a section.
export const slab = (w: number, h: number, c = Math.min(w, h) * 0.2): P2[] => [
  [w / 2 - c, -h / 2], [w / 2, -h / 2 + c], [w / 2, h / 2 - c], [w / 2 - c, h / 2],
  [-w / 2 + c, h / 2], [-w / 2, h / 2 - c], [-w / 2, -h / 2 + c], [-w / 2 + c, -h / 2],
];

// A rail or strip along points: `deep` across it in the level, `high` upright.
export function rail(k: Kit, points: Vec3[], deep: number, high: number, bevel?: number): void {
  const frames = points.map((p, i): Frame => {
    const q = points[Math.max(0, i - 1)]!;
    const r = points[Math.min(points.length - 1, i + 1)]!;
    // Straight across in the middle, where the other half goes on.
    const t = p[2] === 0 && (i === 0 || i === points.length - 1) ? ([0, 0, Math.sign(r[2] - q[2]) || 1] as Vec3) : unit([r[0] - q[0], r[1] - q[1], r[2] - q[2]]);
    const up: Vec3 = Math.abs(t[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0];
    const a = unit(cross(up, t));
    return { p, a, b: cross(t, a) };
  });
  sweep(k, frames, slab(deep, high, bevel), true);
}

// A mudguard: a thin shell round the wheel with a rolled edge on both sides.
// Angles in degrees, 0 to the front, 90 up.
export function guard(k: Kit, x: number, y: number, r: number, from: number, to: number, z0: number, z1: number, thick = 0.008): void {
  const n = Math.max(8, Math.round((Math.abs(to - from) / 5) * Math.max(0.6, k.quality)));
  const frames = Array.from({ length: n + 1 }, (_, i): Frame => {
    const a = ((from + ((to - from) * i) / n) * Math.PI) / 180;
    return { p: [x + Math.cos(a) * r, y + Math.sin(a) * r, 0], a: [0, 0, 1], b: [Math.cos(a), Math.sin(a), 0] };
  });
  const e = 0.016;
  // The sheet and its two edges turned down.
  sweep(k, frames, [[z0 + thick, 0], [z1 - thick, 0], [z1 - thick, thick], [z0 + thick, thick]]);
  for (const [a, b] of [[z0, z0 + thick], [z1 - thick, z1]] as const) sweep(k, frames, [[a, -e], [b, -e], [b, thick], [a, thick]]);
}

// A mirror: arm, housing and glass. at: the middle of the housing, w and h
// its size, foot: where its arms are fixed.
export function mirror(k: Kit, at: Vec3, w: number, h: number, feet: Vec3[], turn = 0.16, second = true): void {
  const q = k.quality;
  for (const f of feet) k.finish(trim).tube([f, [at[0] + 0.03, f[1], at[2] - w * 0.2], [at[0] + 0.02, at[1] + Math.sign(f[1] - at[1]) * h * 0.4, at[2] - w * 0.1]], 0.014, 0.06);
  k.with(at, () => {
    k.finish(paint).geometry(new RoundedBoxGeometry(0.17, h, w, q > 0.7 ? 6 : 3, Math.min(0.07, w * 0.3)));
    const split = second ? -h * 0.24 : -h / 2;
    const pane = (y0: number, y1: number) => k.with([-0.084, (y0 + y1) / 2, 0], () => {
      k.finish(trim).plate(rounded(w / 2 - 0.014, (y1 - y0) / 2 - 0.004, 0.03), 0.012, "x");
      k.finish(glass).with([-0.008, 0, 0], () => k.plate(rounded(w / 2 - 0.026, (y1 - y0) / 2 - 0.016, 0.022), 0.006, "x"));
    });
    pane(split + 0.004, h / 2 - 0.014);
    if (second) pane(-h / 2 + 0.014, split - 0.004);
  }, [0, turn, 0]);
}

// A round lamp unit behind the lens, looking along +x (dir 1) or -x.
export function unitLamp(fit: Fittings, at: Vec3, r: number, dir: 1 | -1 = 1): void {
  const turn: Vec3 = [0, dir > 0 ? 0 : Math.PI, 0];
  fit.solid.with(at, () => {
    fit.solid.finish(F.Chrome).turn([[-r * 0.9, r * 0.25], [-r * 0.6, r * 0.62], [-r * 0.2, r * 0.88], [0.004, r], [0.01, r * 1.06], [0.002, r * 1.12], [-r * 0.9, r * 0.42], [-r * 0.9, r * 0.25]], "x");
    fit.solid.finish(F.Black).ring(r * 0.78, r * 0.62, 0.012);
  }, turn);
  const lit = dir > 0 ? fit.head : fit.tail;
  lit.with(at, () => lit.turn([[-r * 0.12 - 0.01, r * 0.6], [-r * 0.12, r * 0.58], [r * 0.1, r * 0.46], [r * 0.22, r * 0.24], [r * 0.26, 0]], "x"), turn);
}

// A handle in its bowl on a side wall, along x.
export function handle(k: Kit, f: Field, x: number, y: number, from: number, w = 0.2): void {
  const z = sideZ(f, from, x, y);
  const lean = Math.atan2(sideZ(f, from, x, y + 0.02) - sideZ(f, from, x, y - 0.02), 0.04);
  k.with([x, y, z], () => {
    k.finish(trim).box(w + 0.03, 0.07, 0.008, 0.003);
    k.finish(paint).with([0, 0.004, 0.022], () => k.geometry(shell(w / 2, 0.016, 0.012, k.quality, 3.6)));
    for (const e of [-1, 1]) k.with([e * w * 0.42, 0.004, 0.01], () => k.box(0.024, 0.024, 0.022, 0.006));
  }, [lean, 0, 0]);
}

// A wiper on the windscreen: arm from its pivot, blade across.
export function wiper(k: Kit, f: Field, from: number, pivot: P2, tip: P2, blade: number, tilt = 0): void {
  const on = (z: number, y: number, off: number): Vec3 => [faceX(f, 1, from, y, z) + off, y, z];
  const [z0, y0] = pivot;
  const [z1, y1] = tip;
  k.finish(F.Black).with(on(z0, y0, 0.012), () => k.cyl(0.022, 0.03, "x"));
  const line = (a: P2, b: P2, off: number, n: number) => Array.from({ length: n + 1 }, (_, i) => on(a[0] + ((b[0] - a[0]) * i) / n, a[1] + ((b[1] - a[1]) * i) / n, off));
  k.tube(line(pivot, tip, 0.034, 6), 0.0075, 0);
  const l = Math.hypot(z1 - z0, y1 - y0) || 1;
  // The blade lies along the arm, turned by tilt.
  const c = Math.cos(tilt);
  const s = Math.sin(tilt);
  const d: P2 = [((z1 - z0) * c - (y1 - y0) * s) / l, ((z1 - z0) * s + (y1 - y0) * c) / l];
  const h = blade / 2;
  rail(k, line([z1 - d[0] * h, y1 - d[1] * h], [z1 + d[0] * h, y1 + d[1] * h], 0.016, 8), 0.012, 0.016);
}

// A number plate without any text, bent with the face; its left half.
export function plate(k: Kit, f: Field, dir: 1 | -1, from: number, y: number): void {
  const line = (w: number, off: number) => acrossFace(f, dir, from, y, 0, w, off, 6);
  k.finish(F.Black);
  rail(k, line(0.266, 0.006), 0.008, 0.124, 0.001);
  k.finish(F.Light);
  rail(k, line(0.257, 0.0115), 0.006, 0.106, 0.001);
}

// Lamellae in an opening of the face: bars from the middle to half, evenly
// between two heights.
export function louvres(k: Kit, f: Field, dir: 1 | -1, from: number, z0: number, z1: number | ((y: number) => number), low: number, high: number, n: number, surface: Surface = F.Black, off = -0.012, tall = 0.42): void {
  const step = (high - low) / n;
  k.finish(surface);
  for (let i = 0; i < n; i++) {
    const y = low + step * (i + 0.5);
    rail(k, acrossFace(f, dir, from, y, z0, typeof z1 === "number" ? z1 : z1(y), off, 8), 0.022, step * tall);
  }
}

// A small lamp on a flat side or face: housing and lens.
export function marker(fit: Fittings, at: Vec3, axis: "x" | "z", w = 0.09, h = 0.034): void {
  const box = (k: Kit, a: number, b: number, d: number, r: number) => (axis === "z" ? k.box(a, b, d, r) : k.box(d, b, a, r));
  fit.solid.with(at, () => {
    fit.solid.finish(F.Black);
    box(fit.solid, w + 0.014, h + 0.014, 0.014, 0.004);
    fit.solid.finish(F.Orange).with(axis === "z" ? [0, 0, 0.008] : [0.008, 0, 0], () => box(fit.solid, w, h, 0.012, 0.004));
  });
}

// A flat housing on the roof, its left half: a cushion with steep sides,
// standing on y = -high / 2.
export function pod(length: number, high: number, half: number, quality: number, power = 9): THREE.BufferGeometry {
  const n = Math.round(12 * Math.max(0.6, quality));
  const ease = Array.from({ length: n + 1 }, (_, i) => 1 - (1 - i / n) ** 3);
  const us = [...ease.slice(1).reverse().map((q) => -q), ...ease];
  const position: number[] = [];
  const normal: number[] = [];
  const index: number[] = [];
  for (const u of us) {
    // Inside the outline seen from above.
    const reach = (1 - Math.abs(u) ** power) ** (1 / power);
    for (const e of ease) {
      const v = e * reach;
      const y = Math.max(0, 1 - Math.abs(u) ** power - v ** power) ** (1 / power);
      position.push((u * length) / 2, y * high - high / 2, v * half);
      const g = [(Math.sign(u) * Math.abs(u) ** (power - 1) * 2) / length, y ** (power - 1) / high, v ** (power - 1) / half];
      const l = Math.hypot(...g) || 1;
      normal.push(g[0]! / l, g[1]! / l, g[2]! / l);
    }
  }
  const w = n + 1;
  for (let i = 0; i + 1 < us.length; i++) for (let j = 0; j < n; j++) index.push(i * w + j, i * w + j + 1, (i + 1) * w + j + 1, i * w + j, (i + 1) * w + j + 1, (i + 1) * w + j);
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.Float32BufferAttribute(position, 3));
  geo.setAttribute("normal", new THREE.Float32BufferAttribute(normal, 3));
  geo.setIndex(index);
  return geo;
}

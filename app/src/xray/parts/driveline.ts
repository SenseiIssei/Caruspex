// Gearbox, shafts, differentials, turbocharger, intake and exhaust.
// Own work from general knowledge of how such parts are built; no drawing,
// scan or model of a maker went into it.
import * as THREE from "three";
import { clampInside, crossways, cylindersAlong, headOn, headsOf, type CarLayout, type Part, type Tube, type Vec3 } from "../layout";
import { F, gear, type Kit, type P2 } from "./kit";

// --- Shapes both files use (systems.ts too) -----------------------------------

const v = (p: Vec3) => new THREE.Vector3(...p);
export const mix = (a: Vec3, b: Vec3, t: number): Vec3 => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
export const add = (a: Vec3, b: Vec3, s = 1): Vec3 => [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s];
const clamp = (x: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, x));
export const partOf = (layout: CarLayout, id: string) => layout.parts.find((p) => p.id === id);
export const tubeOf = (layout: CarLayout, id: string) => layout.tubes.find((t) => t.id === id);

// A path with its corners rounded to `bend` (as far as the legs allow).
export function smooth(points: Vec3[], bend: number, quality = 1): Vec3[] {
  const pts = points.filter((p, i) => i === 0 || v(p).distanceTo(v(points[i - 1]!)) > 1e-5);
  if (pts.length < 3) return pts;
  const out: Vec3[] = [pts[0]!];
  for (let i = 1; i < pts.length - 1; i++) {
    const c = v(pts[i]!);
    const a = v(pts[i - 1]!).sub(c);
    const b = v(pts[i + 1]!).sub(c);
    const la = a.length();
    const lb = b.length();
    a.divideScalar(la);
    b.divideScalar(lb);
    const angle = Math.acos(clamp(a.dot(b), -1, 1));
    const turn = Math.PI - angle;
    if (turn < 0.04) {
      out.push(pts[i]!);
      continue;
    }
    const t = Math.min(bend * Math.tan(Math.min(turn, 2.8) / 2), la * 0.495, lb * 0.495);
    const w = Math.max(0.2, Math.sin(angle / 2));
    const n = Math.max(3, Math.ceil((turn / 0.17) * Math.max(0.6, quality)));
    for (let j = 0; j <= n; j++) {
      const u = j / n;
      const [k0, k1, k2] = [(1 - u) * (1 - u), 2 * w * u * (1 - u), u * u];
      const p = c.clone().addScaledVector(a, t).multiplyScalar(k0).addScaledVector(c, k1).addScaledVector(c.clone().addScaledVector(b, t), k2).divideScalar(k0 + k1 + k2);
      out.push([p.x, p.y, p.z]);
    }
  }
  out.push(pts[pts.length - 1]!);
  return out.filter((p, i) => i === 0 || v(p).distanceTo(v(out[i - 1]!)) > 1e-5);
}

interface Frame { t: THREE.Vector3; n: THREE.Vector3; b: THREE.Vector3 }
function frames(path: Vec3[]): Frame[] {
  let n = new THREE.Vector3();
  return path.map((_, i) => {
    const t = v(path[Math.min(path.length - 1, i + 1)]!).sub(v(path[Math.max(0, i - 1)]!)).normalize();
    if (i === 0) n = Math.abs(t.y) < 0.9 ? new THREE.Vector3(0, 1, 0) : new THREE.Vector3(1, 0, 0);
    n = n.clone().addScaledVector(t, -n.dot(t)).normalize();
    return { t, n, b: new THREE.Vector3().crossVectors(t, n) };
  });
}

export function lengthOf(path: Vec3[]): number {
  let l = 0;
  for (let i = 1; i < path.length; i++) l += v(path[i]!).distanceTo(v(path[i - 1]!));
  return l;
}

// The point at a distance along a path (negative: from its end) and the
// direction there.
export function along(path: Vec3[], dist: number): { p: Vec3; d: Vec3 } {
  let left = dist < 0 ? lengthOf(path) + dist : dist;
  for (let i = 1; i < path.length; i++) {
    const a = v(path[i - 1]!);
    const b = v(path[i]!);
    const l = a.distanceTo(b);
    if (left <= l || i === path.length - 1) {
      const d = b.clone().sub(a).normalize();
      const p = a.addScaledVector(d, clamp(left, 0, l));
      return { p: [p.x, p.y, p.z], d: [d.x, d.y, d.z] };
    }
    left -= l;
  }
  return { p: path[0]!, d: [1, 0, 0] };
}

// The piece of a path between two distances.
export function cut(path: Vec3[], from: number, to: number): Vec3[] {
  const out: Vec3[] = [along(path, from).p];
  let l = 0;
  for (let i = 1; i < path.length; i++) {
    l += v(path[i]!).distanceTo(v(path[i - 1]!));
    if (l > from + 1e-4 && l < to - 1e-4) out.push(path[i]!);
  }
  out.push(along(path, to).p);
  return out;
}

// A path beside another one, u to its upper and w to its right side.
export function beside(path: Vec3[], u: number, w: number): Vec3[] {
  const f = frames(path);
  return path.map((p, i): Vec3 => {
    const q = v(p).addScaledVector(f[i]!.n, u).addScaledVector(f[i]!.b, w);
    return [q.x, q.y, q.z];
  });
}

// Builds a piece at a point with its x axis along a direction.
export function aim(k: Kit, p: Vec3, d: Vec3, build: () => void, up: Vec3 = [0, 1, 0]): void {
  const x = v(d).normalize();
  let y = v(up);
  if (Math.abs(y.normalize().dot(x)) > 0.98) y = Math.abs(x.y) < 0.9 ? new THREE.Vector3(0, 1, 0) : new THREE.Vector3(1, 0, 0);
  y.addScaledVector(x, -y.dot(x)).normalize();
  const e = new THREE.Euler().setFromRotationMatrix(new THREE.Matrix4().makeBasis(x, y, new THREE.Vector3().crossVectors(x, y)));
  k.with(p, build, [e.x, e.y, e.z]);
}

// A skin over rows of points that all go round the same way, its ends
// closed. Edges sharper than about 37 degrees between the rows stay sharp;
// which way is outwards comes from the volume.
export function skin(k: Kit, rows: Vec3[][], caps: [boolean, boolean] = [true, true]): void {
  const R = rows.length;
  const N = rows[0]!.length;
  const face: THREE.Vector3[][] = [];
  let volume = 0;
  const mid = v(rows[0]![0]!);
  for (let i = 0; i + 1 < R; i++) {
    face.push([]);
    for (let j = 0; j < N; j++) {
      const a = v(rows[i]![j]!).sub(mid);
      const b = v(rows[i]![(j + 1) % N]!).sub(mid);
      const c = v(rows[i + 1]![j]!).sub(mid);
      const d = v(rows[i + 1]![(j + 1) % N]!).sub(mid);
      const n = d.clone().sub(a).cross(c.clone().sub(b));
      face[i]!.push(n);
      volume += a.dot(n) + d.dot(n);
    }
  }
  const s = volume < 0 ? -1 : 1;
  const pos: number[] = [];
  const nor: number[] = [];
  const idx: number[] = [];
  const put = (p: Vec3, n: THREE.Vector3) => {
    const l = n.length() || 1;
    pos.push(...p);
    nor.push((n.x / l) * s, (n.y / l) * s, (n.z / l) * s);
    return pos.length / 3 - 1;
  };
  const low: number[][] = [];
  const high: number[][] = [];
  for (let i = 0; i < R; i++) {
    low.push([]);
    high.push([]);
    for (let j = 0; j < N; j++) {
      const p = rows[i]![j]!;
      const before = i > 0 ? face[i - 1]![j]!.clone().add(face[i - 1]![(j + N - 1) % N]!) : null;
      const after = i + 1 < R ? face[i]![j]!.clone().add(face[i]![(j + N - 1) % N]!) : null;
      if (before && after && before.dot(after) > 0.8 * before.length() * after.length()) {
        const q = put(p, before.normalize().add(after.normalize()));
        low[i]!.push(q);
        high[i]!.push(q);
      } else {
        low[i]!.push(before ? put(p, before) : -1);
        high[i]!.push(after ? put(p, after) : -1);
      }
    }
  }
  const tri = (a: number, b: number, c: number) => (s > 0 ? idx.push(a, b, c) : idx.push(a, c, b));
  for (let i = 0; i + 1 < R; i++) {
    for (let j = 0; j < N; j++) {
      const j1 = (j + 1) % N;
      tri(high[i]![j]!, high[i]![j1]!, low[i + 1]![j]!);
      tri(low[i + 1]![j]!, high[i]![j1]!, low[i + 1]![j1]!);
    }
  }
  for (const end of [0, 1]) {
    if (!caps[end]) continue;
    const row = rows[end ? R - 1 : 0]!;
    const c = new THREE.Vector3();
    for (const p of row) c.add(v(p));
    c.divideScalar(N);
    const n = new THREE.Vector3();
    for (let j = 0; j < N; j++) n.add(v(row[j]!).sub(c).cross(v(row[(j + 1) % N]!).sub(c)));
    if (n.length() < 1e-9) continue;
    if (!end) n.negate();
    const m = put([c.x, c.y, c.z], n);
    const at = row.map((p) => put(p, n));
    for (let j = 0; j < N; j++) end ? tri(m, at[j]!, at[(j + 1) % N]!) : tri(m, at[(j + 1) % N]!, at[j]!);
  }
  k.mesh(pos, nor, idx);
}

// A pipe through points (rounded already) whose radius may change: r gets
// the share of the length.
export function sweep(k: Kit, path: Vec3[], r: number | ((t: number) => number), caps: [boolean, boolean] = [true, true]): void {
  const f = frames(path);
  const total = lengthOf(path) || 1;
  const at = typeof r === "number" ? () => r : r;
  const most = Math.max(at(0), at(0.5), at(1));
  const n = Math.max(8, Math.min(32, k.seg(most)));
  let l = 0;
  skin(k, path.map((p, i) => {
    if (i) l += v(p).distanceTo(v(path[i - 1]!));
    const q = at(l / total);
    return Array.from({ length: n }, (_, j): Vec3 => {
      const a = (j / n) * Math.PI * 2;
      const x = v(p).addScaledVector(f[i]!.n, Math.cos(a) * q).addScaledVector(f[i]!.b, Math.sin(a) * q);
      return [x.x, x.y, x.z];
    });
  }), caps);
}

// The outline round circles [x, y, radius], as a rubber band would lie.
export function band(circles: [number, number, number][], n = 48): P2[] {
  return Array.from({ length: n }, (_, i): P2 => {
    const a = ((i + 0.5) / n) * Math.PI * 2;
    const [c, s] = [Math.cos(a), Math.sin(a)];
    let best = circles[0]!;
    for (const q of circles) if (q[0] * c + q[1] * s + q[2] > best[0] * c + best[1] * s + best[2]) best = q;
    return [best[0] + c * best[2], best[1] + s * best[2]];
  });
}

// An oval or a rounded rectangle (e: 2 an ellipse, 5 almost a rectangle).
export function oval(rx: number, ry: number, e = 2, n = 40, cx = 0, cy = 0): P2[] {
  return Array.from({ length: n }, (_, i): P2 => {
    const a = ((i + 0.5) / n) * Math.PI * 2;
    const [c, s] = [Math.cos(a), Math.sin(a)];
    return [cx + rx * Math.sign(c) * Math.abs(c) ** (2 / e), cy + ry * Math.sign(s) * Math.abs(s) ** (2 / e)];
  });
}

// Moves an outline outwards by d (for outlines without hollows).
export function grown(o: P2[], d: number): P2[] {
  const N = o.length;
  const flip = o.reduce((s, p, i) => s + p[0] * o[(i + 1) % N]![1] - p[1] * o[(i + 1) % N]![0], 0) < 0 ? -1 : 1;
  return o.map((p, i): P2 => {
    const a = o[(i + N - 1) % N]!;
    const b = o[(i + 1) % N]!;
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    return [p[0] + ((b[1] - a[1]) / l) * d * flip, p[1] - ((b[0] - a[0]) / l) * d * flip];
  });
}

// n points spread evenly along a closed outline, with the way outwards.
export function spread(o: P2[], n: number, start = 0): { p: P2; out: P2 }[] {
  const N = o.length;
  const l = o.map((p, i) => Math.hypot(o[(i + 1) % N]![0] - p[0], o[(i + 1) % N]![1] - p[1]));
  const total = l.reduce((a, b) => a + b, 0);
  const flip = o.reduce((s, p, i) => s + p[0] * o[(i + 1) % N]![1] - p[1] * o[(i + 1) % N]![0], 0) < 0 ? -1 : 1;
  return Array.from({ length: n }, (_, q) => {
    let left = (((q + start) / n) % 1) * total;
    let i = 0;
    while (i < N - 1 && left > l[i]!) left -= l[i++]!;
    const a = o[i]!;
    const b = o[(i + 1) % N]!;
    const t = left / (l[i]! || 1);
    const d = l[i]! || 1;
    return { p: [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], out: [((b[1] - a[1]) / d) * flip, (-(b[0] - a[0]) / d) * flip] };
  });
}

// A cast rib: a wall standing on a line of points along the way `out`.
export function rib(k: Kit, line: Vec3[], out: Vec3[], height: number, width: number): void {
  const pos: number[] = [];
  const nor: number[] = [];
  const idx: number[] = [];
  const quad = (a: THREE.Vector3, b: THREE.Vector3, c: THREE.Vector3, d: THREE.Vector3, n: THREE.Vector3) => {
    const base = pos.length / 3;
    for (const q of [a, b, c, d]) {
      pos.push(q.x, q.y, q.z);
      nor.push(n.x, n.y, n.z);
    }
    const flip = b.clone().sub(a).cross(d.clone().sub(a)).dot(n) < 0;
    idx.push(...(flip ? [base, base + 2, base + 1, base, base + 3, base + 2] : [base, base + 1, base + 2, base, base + 2, base + 3]));
  };
  const row = line.map((p, i) => {
    const t = v(line[Math.min(line.length - 1, i + 1)]!).sub(v(line[Math.max(0, i - 1)]!)).normalize();
    const o = v(out[i]!).normalize();
    const s = new THREE.Vector3().crossVectors(t, o).normalize();
    const foot = v(p).addScaledVector(o, -0.004);
    const top = v(p).addScaledVector(o, height);
    return { t, o, s, a: foot.clone().addScaledVector(s, width / 2), b: top.clone().addScaledVector(s, width * 0.36), c: top.clone().addScaledVector(s, -width * 0.36), d: foot.clone().addScaledVector(s, -width / 2) };
  });
  for (let i = 0; i + 1 < row.length; i++) {
    const [p, q] = [row[i]!, row[i + 1]!];
    quad(p.a, q.a, q.b, p.b, p.s);
    quad(p.b, q.b, q.c, p.c, p.o);
    quad(p.d, q.d, q.c, p.c, p.s.clone().negate());
  }
  const [f, l] = [row[0]!, row[row.length - 1]!];
  quad(f.a, f.b, f.c, f.d, f.t.clone().negate());
  quad(l.a, l.b, l.c, l.d, l.t);
  k.mesh(pos, nor, idx);
}

// --- Fittings, all round the x axis at the origin -------------------------------

// A worm drive clamp round a hose of radius r.
export function hoseClamp(k: Kit, r: number): void {
  k.finish(F.Steel).ring(r + 0.0016, r - 0.001, 0.009, "x", 0.0004);
  k.with([0, r + 0.0035, 0], () => {
    k.box(0.0105, 0.006, 0.013, 0.0012);
    k.with([0, 0.0005, 0.01], () => k.cyl(0.0032, 0.008, "z"));
  });
}

// A spring band clamp with its two ears.
export function springClamp(k: Kit, r: number): void {
  k.finish(F.Steel).ring(r + 0.0014, r - 0.001, 0.011, "x", 0.0003);
  for (const s of [1, -1]) k.with([s * 0.002, r + 0.005, s * 0.0045], () => k.box(0.007, 0.011, 0.0018, 0));
}

// Two flanges bolted together, with two or three bolts.
function pipeFlange(k: Kit, r: number, bolts = 2, turn = 0): void {
  const ear = r * 1.62;
  const holes = Array.from({ length: bolts }, (_, i): [number, number, number] => {
    const a = turn + (i / bolts) * Math.PI * 2;
    return [Math.cos(a) * ear, Math.sin(a) * ear, r * 0.36];
  });
  const shape = band([[0, 0, r * 1.3], ...holes], 36);
  for (const s of [1, -1]) k.with([s * r * 0.15, 0, 0], () => k.finish(F.Steel).plate(shape, r * 0.24, "x", 0.001));
  for (const [z, y] of holes) {
    k.with([r * 0.27, y, z], () => k.finish(F.Steel).bolt(r * 0.2, "x"));
    k.with([-r * 0.27, y, z], () => k.finish(F.Steel).bolt(r * 0.2, "x"), [0, Math.PI, 0]);
  }
}

// The clamp ring of a turbocharger's flange: a V band with its bolt.
function vBand(k: Kit, r: number): void {
  const w = r * 0.17;
  k.finish(F.Steel).turn([[-w, r * 0.96], [-w, r * 1.1], [-w * 0.55, r * 1.2], [w * 0.55, r * 1.2], [w, r * 1.1], [w, r * 0.96]], "x");
  k.with([0, r * 1.22, 0], () => {
    for (const s of [1, -1]) k.with([0, r * 0.06, s * r * 0.16], () => k.box(w * 1.7, r * 0.26, r * 0.07, 0.0008));
    k.with([0, r * 0.08, 0], () => k.cyl(r * 0.055, r * 0.62, "z"));
    k.with([0, r * 0.08, r * 0.2], () => k.bolt(r * 0.09, "z"));
  });
}

// A rubber boot of a drive shaft: folds from radius a to b, 0 to length.
function boot(k: Kit, a: number, b: number, length: number, folds = 5): void {
  const profile: P2[] = [[0, a * 0.98], [length * 0.1, a * 0.98]];
  const n = folds;
  for (let i = 0; i < n; i++) {
    const at = (q: number) => length * (0.12 + 0.76 * ((i + q) / n));
    const r = a + ((b * 1.35 - a) * (i + 0.5)) / n;
    profile.push([at(0.08), r * 0.86], [at(0.3), r * 1.02], [at(0.45), r * 1.08], [at(0.6), r * 1.02], [at(0.92), r * 0.8]);
  }
  profile.push([length * 0.9, b * 1.12], [length, b * 1.12], [length, b * 0.5]);
  k.finish(F.Rubber).turn(profile, "x", k.seg(a, 1.2));
  k.with([length * 0.05, 0, 0], () => k.finish(F.Steel).ring(a * 1.02, a * 0.9, length * 0.075, "x", 0.0004));
  k.with([length * 0.945, 0, 0], () => k.finish(F.Steel).ring(b * 1.18, b, length * 0.06, "x", 0.0004));
}

// A universal joint between two yokes, r the radius of the shaft.
function cross(k: Kit, r: number): void {
  for (const s of [1, -1]) {
    k.with([0, 0, 0], () => {
      k.finish(F.Iron).turn([[r * 0.75, 0], [r * 0.75, r * 0.72], [r * 1.0, r * 0.98], [r * 1.35, r * 1.0]], "x");
      for (const q of [1, -1]) k.with([r * 0.32, 0, q * r * 0.72], () => k.finish(F.Iron).box(r * 1.15, r * 0.8, r * 0.34, r * 0.1));
      k.finish(F.Steel).cyl(r * 0.3, r * 1.94, "z");
    }, s > 0 ? [0, 0, 0] : [Math.PI / 2, 0, Math.PI]);
  }
}

// --- Where the driveline meets the engine -----------------------------------------

interface Mount {
  engine: Part;
  // The crankshaft lies across the car.
  wide: boolean;
  // The way from the engine to its exhaust side.
  side: Vec3;
  turbo: Part | null;
}
function mountOf(layout: CarLayout): Mount | null {
  const engine = partOf(layout, "engine");
  const exhaust = tubeOf(layout, "exhaust");
  if (!engine || !exhaust || layout.vehicle === "moto") return null;
  const wide = crossways(engine);
  const p = exhaust.points[0]!;
  return { engine, wide, side: wide ? [Math.sign(p[0] - engine.center[0]) || 1, 0, 0] : [0, 0, Math.sign(p[2] - engine.center[2]) || -1], turbo: partOf(layout, "turbo") ?? null };
}

// The turbocharger's frame: x along its shaft (the compressor at +x), y up,
// -z away from the engine; and the places where pipes meet it.
interface TurboFrame {
  q: number;
  yaw: number;
  home: Vec3;
  wide: boolean;
  at(p: Vec3): Vec3;
  way(d: Vec3): Vec3;
}
const TURBINE = { x: -0.034, base: 0.03, from: 0.008, to: 0.017 };
const COMPRESSOR = { x: 0.036, base: 0.034, from: 0.008, to: 0.018 };
function turboFrame(m: Mount): TurboFrame | null {
  if (!m.turbo) return null;
  const q = m.turbo.size[1] / 0.172;
  // Transverse engines: a little closer to the block, clear of the fan.
  const yaw = m.wide ? (m.side[0] > 0 ? -Math.PI / 2 : Math.PI / 2) : m.side[2] < 0 ? 0 : Math.PI;
  const turn = (p: Vec3): Vec3 => [p[0] * Math.cos(yaw) + p[2] * Math.sin(yaw), p[1], -p[0] * Math.sin(yaw) + p[2] * Math.cos(yaw)];
  const home: Vec3 = turn([0, 0, m.wide ? 0.02 : 0]);
  const c = m.turbo.center;
  return { q, yaw, home, wide: m.wide, at: (p) => add(add(c, home), turn([p[0] * q, p[1] * q, p[2] * q])), way: turn };
}

// Where the shafts of a driven axle leave their differential: the left and
// the right flange. Null where layout.ts has no housing for them.
function outputs(layout: CarLayout, x: number): { left: Vec3; right: Vec3; housed: boolean } {
  const front = Math.abs(x - layout.frontAxle) < 0.02;
  const r = layout.wheels[0]!.radius;
  const diff = partOf(layout, front ? "front-diff" : "rear-diff");
  if (diff) return { left: add(diff.center, [0, 0, diff.size[2] / 2]), right: add(diff.center, [0, 0, -diff.size[2] / 2]), housed: true };
  const box = partOf(layout, "gearbox");
  if (box && box.axis === "z" && Math.abs(box.center[0] - x) < 0.35) {
    const d = finalDrive(layout, box);
    return { left: add(box.center, [d.x, d.y, d.left]), right: add(box.center, [d.x, d.y, d.right]), housed: true };
  }
  return { left: [x, r, 0.08], right: [x, r, -0.08], housed: false };
}

// The final drive inside a transverse gearbox or a transaxle, relative to
// the gearbox: its axis and how far it reaches to both sides.
function finalDrive(layout: CarLayout, box: Part): { x: number; y: number; left: number; right: number; inline: boolean } {
  const engine = partOf(layout, "engine")!;
  const r = layout.wheels[0]!.radius;
  const inline = Math.abs(engine.center[2] - box.center[2]) < 0.05;
  if (inline) {
    const axle = Math.abs(box.center[0] - layout.rearAxle) < Math.abs(box.center[0] - layout.frontAxle) ? layout.rearAxle : layout.frontAxle;
    return { x: axle - box.center[0], y: r - box.center[1], left: 0.12, right: -0.12, inline };
  }
  // Behind the block, so that the long shaft passes it.
  const x = engine.center[0] - engine.size[0] / 2 - 0.045 - box.center[0];
  const face = engine.center[2] + engine.size[2] / 2 - box.center[2];
  return { x: clamp(x, -0.12, 0.04), y: r + 0.02 - box.center[1], left: 0.045, right: clamp(face, -0.18, -0.06) - 0.035, inline };
}

// --- Gearboxes ----------------------------------------------------------------------

// A cast case along z: rows of outlines, and the point of its surface at an
// angle, for ribs.
interface Station { z: number; o: P2[] }
function casting(k: Kit, stations: Station[], axis: "x" | "z"): void {
  skin(k, stations.map((s) => s.o.map((p): Vec3 => (axis === "z" ? [p[0], p[1], s.z] : [s.z, p[1], p[0]]))));
}
function station(stations: Station[], z: number): P2[] {
  const up = stations[stations.length - 1]!.z > stations[0]!.z ? 1 : -1;
  let i = 0;
  while (i < stations.length - 2 && (stations[i + 1]!.z - z) * up < 0) i++;
  const [a, b] = [stations[i]!, stations[i + 1]!];
  const t = clamp((z - a.z) / (b.z - a.z || 1), 0, 1);
  return a.o.map((p, j): P2 => [p[0] + (b.o[j]![0] - p[0]) * t, p[1] + (b.o[j]![1] - p[1]) * t]);
}
const lift = (p: P2, z: number, axis: "x" | "z"): Vec3 => (axis === "z" ? [p[0], p[1], z] : [z, p[1], p[0]]);
// Ribs along the case at the shares `at` of its outline, from z0 to z1.
function lengthRibs(k: Kit, stations: Station[], axis: "x" | "z", at: number[], z0: number, z1: number, height: number, width: number): void {
  for (const share of at) {
    const line: Vec3[] = [];
    const out: Vec3[] = [];
    for (let i = 0; i <= 8; i++) {
      const z = z0 + ((z1 - z0) * i) / 8;
      const s = spread(station(stations, z), 1, share)[0]!;
      line.push(lift(s.p, z, axis));
      out.push(lift(s.out, 0, axis));
    }
    rib(k, line, out, height, width);
  }
}
// Ribs round the case between two shares of its outline.
function roundRibs(k: Kit, stations: Station[], axis: "x" | "z", at: number[], from: number, to: number, height: number, width: number): void {
  for (const z of at) {
    const o = station(stations, z);
    const n = Math.max(6, Math.round((to - from) * 40 * Math.max(0.6, k.quality)));
    const q = Array.from({ length: n + 1 }, (_, i) => spread(o, 1, (from + ((to - from) * i) / n + 1) % 1)[0]!);
    rib(k, q.map((s) => lift(s.p, z, axis)), q.map((s) => lift(s.out, 0, axis)), height, width);
  }
}
// A flange round the case with its bolts; the heads look along dir.
function caseFlange(k: Kit, o: P2[], z: number, thick: number, bolts: number, size: number, axis: "x" | "z", dir: 1 | -1, start = 0): void {
  k.with(axis === "z" ? [0, 0, z] : [z, 0, 0], () => {
    k.finish(F.Cast).plate(grown(o, size * 1.1), thick, axis, 0.0015);
    for (const { p, out } of spread(o, bolts, start)) {
      const c: P2 = [p[0] + out[0] * size * 1.1, p[1] + out[1] * size * 1.1];
      k.with(lift(c, 0, axis), () => {
        k.finish(F.Cast).cyl(size * 1.75, thick * 1.5, axis);
        k.with(axis === "z" ? [0, 0, dir * thick * 0.75] : [dir * thick * 0.75, 0, 0], () => k.finish(F.Steel).bolt(size, axis), axis === "z" ? [dir > 0 ? 0 : Math.PI, 0, 0] : [0, dir > 0 ? 0 : Math.PI, 0]);
      });
    }
  });
}

// The union of circles that all hold the point c, blended where they meet.
function bulged(circles: [number, number, number][], c: P2, n: number): P2[] {
  return Array.from({ length: n }, (_, i): P2 => {
    const a = (i / n) * Math.PI * 2;
    const [ux, uy] = [Math.cos(a), Math.sin(a)];
    let sum = 0;
    for (const [x, y, r] of circles) {
      const along = (x - c[0]) * ux + (y - c[1]) * uy;
      const off = (x - c[0]) * uy - (y - c[1]) * ux;
      const t = along + Math.sqrt(Math.max(0, r * r - off * off));
      sum += Math.max(1e-4, t) ** 14;
    }
    const t = sum ** (1 / 14);
    return [c[0] + ux * t, c[1] + uy * t];
  });
}

// A sensor or a switch with its connector, standing on the origin along y.
function sensor(k: Kit, s = 1): void {
  k.finish(F.Steel).turn([[0, 0], [0, 0.011 * s], [0.007 * s, 0.011 * s], [0.007 * s, 0]], "y", 6);
  k.with([0, 0.013 * s, 0], () => k.finish(F.Black).cyl(0.008 * s, 0.014 * s, "y"));
  k.with([0.008 * s, 0.021 * s, 0], () => k.finish(F.Black).box(0.026 * s, 0.012 * s, 0.014 * s, 0.002 * s));
}

// The gearbox beside a transverse engine: the bell housing on the engine's
// end, the case with the final drive behind and below, the end cover.
function gearboxAcross(k: Kit, part: Part, layout: CarLayout): void {
  const s = part.size[0] / 0.36;
  const n = k.quality > 0.7 ? 72 : 40;
  const engine = partOf(layout, "engine")!;
  const d = finalDrive(layout, part);
  const half = part.size[0] / 2;
  const face = clamp(engine.center[2] + engine.size[2] / 2 - part.center[2], -half, -half * 0.4);
  const bell = clamp((engine.center[0] - part.center[0]) * 0.76, -0.11, 0.11);
  const long = half - face;
  const c: P2 = [bell * 0.42, 0.012 * s];
  const row = (z: number, a: [number, number, number], b: [number, number, number]): Station => ({ z: face + z * long, o: bulged([[bell * a[0], a[1] * s, a[2] * s], [b[0] * s, b[1] * s, b[2] * s]], c, n) });
  const main: Station[] = [
    row(0, [1, 0.012, 0.15], [-0.02, 0.015, 0.128]),
    row(0.09, [1, 0.012, 0.148], [-0.02, 0.015, 0.128]),
    row(0.2, [0.92, 0.012, 0.138], [-0.02, 0.015, 0.126]),
    row(0.3, [0.76, 0.01, 0.118], [-0.02, 0.013, 0.124]),
    row(0.38, [0.6, 0.008, 0.102], [-0.02, 0.01, 0.12]),
    row(0.46, [0.5, 0.004, 0.092], [-0.02, 0.004, 0.115]),
    row(0.6, [0.45, 0, 0.088], [-0.02, -0.002, 0.108]),
    row(0.74, [0.42, 0, 0.084], [-0.02, -0.004, 0.105]),
  ];
  k.finish(F.Cast);
  casting(k, main, "z");
  // End cover: fifth gear and the bearings, a little smaller, its edge round.
  const coverAt = (z: number, g: number): Station => ({ z: face + z * long, o: grown(main[main.length - 1]!.o, g * s) });
  const cover = [coverAt(0.76, -0.004), coverAt(0.9, -0.007), coverAt(0.95, -0.011), coverAt(0.98, -0.02), coverAt(0.99, -0.034)];
  k.finish(F.Alu);
  casting(k, cover, "z");
  for (const [x, y, r] of [[-0.045, 0.035, 0.03], [0.03, -0.012, 0.036], [-0.06, -0.045, 0.022]] as const) {
    k.with([x * s, y * s, face + long * 0.985], () => k.finish(F.Alu).turn([[-0.01, r * s * 1.15], [0.002, r * s], [0.008, r * s * 0.94], [0.008, r * s * 0.6], [0.005, r * s * 0.55], [0.005, 0]], "z", 40));
  }
  // The flanges: to the engine, and between case and cover.
  caseFlange(k, main[0]!.o, face + 0.006 * s, 0.013 * s, 11, 0.0062 * s, "z", 1, 0.3);
  caseFlange(k, main[main.length - 1]!.o, face + 0.75 * long, 0.014 * s, 12, 0.0045 * s, "z", 1);
  // Ribs: fanning over the bell, a net over the case.
  k.finish(F.Cast);
  lengthRibs(k, main, "z", [0.04, 0.1, 0.16, 0.22, 0.28, 0.34, 0.4, 0.46, 0.85, 0.92, 0.98], face + long * 0.05, face + long * 0.42, 0.006 * s, 0.0045 * s);
  roundRibs(k, main, "z", [0.5, 0.585, 0.67].map((z) => face + long * z), 0.17, 0.62, 0.005 * s, 0.004 * s);
  lengthRibs(k, main, "z", [0.2, 0.27, 0.34, 0.41, 0.48, 0.55], face + long * 0.42, face + long * 0.73, 0.005 * s, 0.004 * s);
  // The final drive: a drum with bearing seats at both ends, joined to the
  // case by a web.
  const [l, r] = [d.left, d.right];
  const R = 0.083 * s;
  k.finish(F.Cast);
  const join = (g: number) => band([[d.x, d.y, R - 0.008 * s + g], [-0.02 * s, 0.0, 0.085 * s + g], [c[0], -0.03 * s, 0.09 * s + g]], n);
  casting(k, [{ z: face + 0.012, o: join(0) }, { z: l - 0.05 * s, o: join(-0.002) }, { z: l - 0.038 * s, o: join(-0.012 * s) }], "z");
  k.with([d.x, d.y, 0], () => {
    k.finish(F.Cast).turn([[r, 0], [r, 0.04 * s], [r + 0.016, 0.043 * s], [r + 0.02, 0.05 * s], [face - 0.002, 0.056 * s], [face - 0.002, R], [face + 0.02, R + 0.002], [l - 0.05 * s, R], [l - 0.032 * s, R * 0.93], [l - 0.018 * s, R * 0.7], [l - 0.014 * s, 0.05 * s], [l, 0.047 * s], [l, 0]], "z", n);
    // The seam of the two halves with its bolts.
    const seam = face + (l - face) * 0.52;
    k.finish(F.Cast).turn([[seam - 0.007 * s, R - 0.002], [seam - 0.007 * s, R + 0.0065 * s], [seam + 0.007 * s, R + 0.0065 * s], [seam + 0.007 * s, R - 0.002]], "z", n);
    for (let i = 0; i < 6; i++) {
      const a = Math.PI * (0.98 + i * 0.17);
      k.with([Math.cos(a) * (R + 0.007 * s), Math.sin(a) * (R + 0.007 * s), seam], () => {
        k.finish(F.Cast).cyl(0.0085 * s, 0.02 * s, "z");
        k.with([0, 0, 0.01 * s], () => k.finish(F.Steel).bolt(0.0048 * s, "z"));
      });
    }
    k.round(9, "z", () => {
      const a = l - 0.05 * s;
      rib(k, [[0.05 * s, 0, l - 0.004 * s], [0.06 * s, 0, l - 0.016 * s], [R * 0.93, 0, l - 0.033 * s], [R, 0, a], [R + 0.001, 0, face + 0.02]], [[0.5, 0, 1], [0.6, 0, 1], [0.8, 0, 1], [1, 0, 0.3], [1, 0, 0]], 0.005 * s, 0.0045 * s);
    }, 0.2);
    for (const z of [l + 0.001, r - 0.001]) k.with([0, 0, z], () => k.finish(F.Rubber).ring(0.036 * s, 0.02 * s, 0.006, "z"));
    // Drain plug.
    k.with([0, -R - 0.001, (face + l) / 2], () => k.finish(F.Steel).bolt(0.009 * s, "y"), [Math.PI, 0, 0]);
  });
  // The valve body behind its black cover on the front of the case.
  const w = long * 0.42;
  const zc = face + long * 0.53;
  k.with([c[0] + 0.062 * s, -0.012 * s, zc], () => {
    const o = (g: number) => oval(w / 2 + g, 0.076 * s + g, 7, 36);
    const deep = 0.075 * s;
    k.finish(F.Cast);
    skin(k, [0, 1].map((i) => o(0.004).map((p): Vec3 => [i * (deep - 0.03 * s), p[1], p[0]])));
    k.with([deep - 0.027 * s, 0, 0], () => k.finish(F.Cast).plate(o(0.007), 0.008 * s, "x", 0.0015));
    k.finish(F.Black);
    skin(k, ([[-0.024, 0.003], [-0.016, 0.003], [-0.016, -0.003], [0.0, -0.005], [0.006, -0.009], [0.008, -0.016]] as P2[]).map(([x, g]) => o(g * s).map((p): Vec3 => [deep + x * s, p[1], p[0]])));
    for (const y of [-0.045, -0.015, 0.015, 0.045]) k.with([deep + 0.008 * s, y * s, 0], () => k.finish(F.Black).box(0.005 * s, 0.005 * s, w * 0.74, 0.0015));
    for (const { p } of spread(o(0.001), 10, 0.5)) k.with([deep - 0.016 * s, p[1], p[0]], () => k.finish(F.Steel).bolt(0.0042 * s, "x"));
    k.with([deep * 0.55, 0.076 * s + 0.012 * s, -w * 0.2], () => {
      k.finish(F.Black).box(0.034 * s, 0.026 * s, 0.03 * s, 0.004 * s);
      k.with([0, 0.017 * s, 0], () => k.finish(F.Black).box(0.026 * s, 0.014 * s, 0.022 * s, 0.003 * s));
    });
  });
  // On top: the selector shaft with its lever, the oil cooler, a switch.
  const top = (x: number, z: number) => {
    const o = station(main, face + long * z);
    let y = 0;
    for (const p of o) if (Math.abs(p[0] - x) < 0.012 * s) y = Math.max(y, p[1]);
    return y;
  };
  k.with([-0.05 * s, top(-0.05 * s, 0.36) - 0.008, face + long * 0.36], () => {
    k.finish(F.Cast).turn([[0, 0.031 * s], [0.012 * s, 0.027 * s], [0.03 * s, 0.024 * s], [0.03 * s, 0]], "y");
    k.with([0, 0.032 * s, 0], () => k.finish(F.Cast).plate(band([[0, 0, 0.024 * s], [0.026 * s, 0.012 * s, 0.008 * s], [-0.026 * s, -0.012 * s, 0.008 * s]], 28), 0.007 * s, "y", 0.001));
    for (const q of [1, -1]) k.with([q * 0.026 * s, 0.0355 * s, q * 0.012 * s], () => k.finish(F.Steel).bolt(0.0045 * s));
    k.finish(F.Steel).with([0, 0.043 * s, 0], () => k.cyl(0.008 * s, 0.022 * s, "y"));
    k.with([-0.022 * s, 0.05 * s, 0.006 * s], () => {
      k.finish(F.Steel).plate(band([[0.022 * s, -0.006 * s, 0.012 * s], [-0.026 * s, 0.004 * s, 0.008 * s]], 24), 0.005 * s, "y", 0.001);
      k.with([-0.026 * s, 0.008 * s, 0.004 * s], () => k.finish(F.Steel).sphere(0.006 * s));
    });
  });
  const cool = clamp(bell + 0.0, -0.08, 0.09);
  k.with([cool, top(cool, 0.22) + 0.006 * s, face + long * 0.21], () => {
    k.finish(F.Cast).box(0.06 * s, 0.022 * s, 0.05 * s, 0.004 * s);
    k.row(6, [0, 0.0052 * s, 0], () => k.finish(F.Alu).box(0.074 * s, 0.0032 * s, 0.058 * s, 0.001)).with([0, 0.021 * s, 0], () => {
      k.finish(F.Alu).box(0.07 * s, 0.004 * s, 0.054 * s, 0.001);
      for (const q of [1, -1]) k.with([q * 0.02 * s, 0.006 * s, q * 0.012 * s], () => k.finish(F.Alu).turn([[0, 0.009 * s], [0.004 * s, 0.0075 * s], [0.012 * s, 0.0075 * s], [0.014 * s, 0.0088 * s], [0.017 * s, 0.0078 * s], [0.017 * s, 0.0055 * s], [0.002 * s, 0.0055 * s]], "y"));
    });
  });
  // The breather with its cap, plugs of the detents along the case.
  k.with([0.012 * s, top(0.012 * s, 0.64) - 0.003, face + long * 0.64], () => {
    k.finish(F.Alu).cyl(0.006 * s, 0.018 * s, "y");
    k.with([0, 0.012 * s, 0], () => k.finish(F.Black).turn([[-0.004 * s, 0], [-0.004 * s, 0.0095 * s], [0.006 * s, 0.0095 * s], [0.0085 * s, 0.007 * s], [0.0085 * s, 0]], "y", 24));
  });
  for (const z of [0.47, 0.56, 0.65]) k.with([-0.024 * s, top(-0.024 * s, z) - 0.002, face + long * z], () => {
    k.finish(F.Cast).cyl(0.0095 * s, 0.01 * s, "y");
    k.with([0, 0.005 * s, 0], () => k.finish(F.Steel).bolt(0.0055 * s));
  });
  k.with([-0.085 * s, top(-0.085 * s, 0.56) - 0.004, face + long * 0.56], () => sensor(k, s), [0, 2.4, 0.5]);
  // The mount at the end: an aluminium arm to a rubber bush, and the
  // torque arm at the bottom.
  k.with([-0.112 * s, 0.018 * s, face + long * 0.82], () => {
    k.finish(F.Alu).with([0.012 * s, 0.004 * s, -0.004 * s], () => k.box(0.06 * s, 0.05 * s, 0.034 * s, 0.006 * s));
    k.with([-0.034 * s, 0.02 * s, 0.004 * s], () => {
      k.finish(F.Alu).ring(0.031 * s, 0.024 * s, 0.042 * s, "z");
      k.finish(F.Rubber).ring(0.0245 * s, 0.01 * s, 0.038 * s, "z");
      k.finish(F.Steel).ring(0.0105 * s, 0.005 * s, 0.05 * s, "z");
    });
    for (const y of [-0.012, 0.018]) k.with([0.014 * s, y * s, 0.013 * s], () => k.finish(F.Steel).bolt(0.0062 * s, "z"));
  });
}

// The gearbox behind a longitudinal engine, or (transaxle) between a rear
// or mid engine and its axle. d: the way from the gearbox to the engine.
function gearboxAlong(k: Kit, part: Part, layout: CarLayout, transaxle: boolean): void {
  const engine = partOf(layout, "engine")!;
  const heavy = !!layout.heavy;
  const n = k.quality > 0.7 ? 72 : 40;
  const dir = Math.sign(engine.center[0] - part.center[0]) || 1;
  const face = Math.abs(engine.center[0] - part.center[0]) - engine.size[0] / 2;
  const length = transaxle ? part.size[1] : part.size[0];
  const s = (transaxle ? 0.3 : part.size[1]) / 0.3;
  // The crankshaft lies in the lower third of the block.
  const crank = clamp(engine.center[1] - engine.size[1] * 0.17 - part.center[1], -0.05 * s, 0.075 * s);
  const back = -length / 2;
  const T = face - back;
  const at = (t: number) => face - t * T;
  const row = (t: number, y: number, rz: number, ry: number, e = 2.2): Station => ({ z: at(t), o: oval(rz * s, ry * s, e, n, 0, y) });
  const drop = (t: number) => crank * (1 - t);
  const main = transaxle
    ? [row(0, crank, 0.158, 0.15), row(0.05, crank, 0.156, 0.148), row(0.2, crank * 0.9, 0.13, 0.13), row(0.32, crank * 0.6, 0.1, 0.112, 2.6), row(0.7, crank * 0.4, 0.088, 0.104, 2.8), row(0.9, crank * 0.3, 0.082, 0.098, 2.8)]
    : [
        row(0, crank, 0.158, 0.15),
        row(0.04, crank, 0.157, 0.149),
        row(0.16, drop(0.1), 0.145, 0.136, 2.3),
        row(0.29, drop(0.4), 0.12, 0.118, 2.6),
        row(0.34, drop(0.5), 0.114, 0.113, 2.8),
        row(0.58, drop(0.75), 0.106, 0.104, 2.8),
      ];
  k.with([0, 0, 0], () => {
    k.finish(F.Cast);
    casting(k, main, "x");
    caseFlange(k, main[0]!.o, at(0) - 0.007 * s, 0.014 * s, 12, 0.0062 * s, "x", -1, 0.5);
    const seam = main[main.length - 1]!;
    caseFlange(k, seam.o, seam.z - 0.004 * s, 0.016 * s, transaxle ? 10 : 12, 0.005 * s, "x", -1);
    k.finish(F.Cast);
    lengthRibs(k, main, "x", [0.02, 0.09, 0.16, 0.23, 0.3, 0.37, 0.44, 0.51, 0.93], at(0.03), at(transaxle ? 0.3 : 0.33), 0.007 * s, 0.005 * s);
    if (transaxle) {
      const d = finalDrive(layout, part);
      const x = clamp(d.x * dir, at(0.75), at(0.3));
      // The tail: a short cover with the bearings.
      const last = main[main.length - 1]!.o;
      k.finish(F.Alu);
      casting(k, ([[0.92, -0.004], [0.97, -0.008], [0.99, -0.016], [1, -0.03]] as P2[]).map(([t, g]) => ({ z: at(t), o: grown(last, g * s) })), "x");
      // The differential's cheeks with their bolted covers.
      for (const q of [1, -1]) {
        k.with([x, d.y, 0], () => {
          k.finish(F.Cast).turn([[0.03, 0.092], [0.075, 0.09], [0.09, 0.084], [0.092, 0.05], [Math.abs(d.left), 0.046], [Math.abs(d.left), 0]], "z");
          k.round(8, "z", () => {
            k.with([0.074, 0, 0.09], () => k.finish(F.Steel).bolt(0.0048, "z"));
            k.finish(F.Cast);
            rib(k, [[0.05, 0, 0.105], [0.062, 0, 0.0925]], [[1, 0, 1], [1, 0, 1]], 0.008, 0.005);
          });
          k.with([0, 0, Math.abs(d.left) + 0.001], () => k.finish(F.Rubber).ring(0.036, 0.02, 0.006, "z"));
        }, q > 0 ? [0, 0, 0] : [0, Math.PI, 0]);
      }
      roundRibs(k, main, "x", [0.45, 0.6, 0.75].map(at), 0.05, 0.45, 0.005, 0.0045);
      k.with([at(0.6), main[4]!.o.reduce((m, p) => Math.max(m, p[1]), 0) - 0.004, 0.03], () => sensor(k));
      return;
    }
    // The tail housing down to the output flange.
    const tail = [row(0.6, drop(0.76), 0.1, 0.098, 2.8), row(0.66, drop(0.82), 0.094, 0.09, 2.5), row(0.78, drop(0.95), 0.074, 0.072), row(0.88, 0, 0.058, 0.057), row(0.94, 0, 0.05, 0.05), row(0.955, 0, 0.044, 0.044)];
    k.finish(F.Cast);
    casting(k, tail, "x");
    lengthRibs(k, tail, "x", [0.06, 0.19, 0.31, 0.44, 0.56, 0.69, 0.81, 0.94], at(0.63), at(0.9), 0.0055 * s, 0.0045 * s);
    roundRibs(k, main, "x", [0.38, 0.44, 0.5, 0.555].map(at), -0.04, 0.54, 0.005 * s, 0.0045 * s);
    k.with([at(0.955) - 0.004 * s, 0, 0], () => {
      k.finish(F.Rubber).ring(0.04 * s, 0.02 * s, 0.008 * s);
      k.finish(F.Steel).with([-0.012 * s, 0, 0], () => k.cyl(0.024 * s, 0.03 * s));
      k.with([-0.022 * s, 0, 0], () => k.finish(F.Steel).plate(band([0, 1, 2].map((i) => [Math.cos((i * 2 * Math.PI) / 3) * 0.036 * s, Math.sin((i * 2 * Math.PI) / 3) * 0.036 * s, 0.013 * s]), 36), 0.011 * s, "x", 0.0015));
    });
    const under = Math.min(...main[4]!.o.map((p) => p[1]));
    if (!heavy) {
      // The oil pan of an automatic: a cast rail, the pressed pan, its bolts.
      const [x0, x1] = [at(0.3), at(0.72)];
      k.with([(x0 + x1) / 2, 0, 0], () => {
        const o = (g: number) => oval((x0 - x1) / 2 + g * s, 0.104 * s + g * s, 8, 44);
        const layer = (y: number, g: number) => o(g).map((p): Vec3 => [p[0], y, p[1]]);
        k.finish(F.Cast);
        skin(k, [layer(under + 0.05 * s, -0.016), layer(under + 0.006 * s, -0.001), layer(under - 0.002 * s, 0)]);
        k.finish(F.Rubber).with([0, under - 0.003 * s, 0], () => k.plate(o(0.0045), 0.003 * s, "y", 0));
        k.finish(F.Black);
        skin(k, ([[-0.0045, 0.006], [-0.0085, 0.006], [-0.0085, -0.004], [-0.018, -0.008], [-0.024, -0.012], [-0.026, -0.02]] as P2[]).map(([y, g]) => layer(under + y * s, g)));
        for (const z of [-0.055, -0.0275, 0, 0.0275, 0.055]) k.with([0, under - 0.0255 * s, z * s], () => k.box((x0 - x1) * 0.72, 0.004 * s, 0.007 * s, 0.0015));
        for (const { p } of spread(o(0), 16, 0.5)) k.with([p[0], under - 0.0085 * s, p[1]], () => k.finish(F.Steel).bolt(0.0042 * s), [Math.PI, 0, 0]);
        k.with([(x0 - x1) * -0.38, under - 0.026 * s, 0.07 * s], () => k.finish(F.Steel).bolt(0.007 * s), [Math.PI, 0, 0]);
      });
    } else {
      // A truck's gearbox: the shift actuator with its valves on top, the
      // cover of the power take-off, an oil filter cap.
      const roof = Math.max(...main[4]!.o.map((p) => p[1]));
      k.with([at(0.42), roof + 0.012 * s, 0], () => {
        k.finish(F.Alu).box(0.17 * s, 0.05 * s, 0.13 * s, 0.006 * s);
        k.with([-0.01 * s, 0.032 * s, 0], () => k.finish(F.Black).box(0.13 * s, 0.022 * s, 0.1 * s, 0.006 * s));
        for (const [x, z] of [[1, 1], [1, -1], [-1, 1], [-1, -1], [0, 1], [0, -1]] as const) k.with([x * 0.076 * s, 0.025 * s, z * 0.057 * s], () => k.finish(F.Steel).bolt(0.0042 * s));
        k.with([0.06 * s, 0.005 * s, 0.075 * s], () => k.finish(F.Black).cyl(0.014 * s, 0.03 * s, "z"));
        k.with([0.02 * s, 0.005 * s, 0.075 * s], () => k.finish(F.Brass).cyl(0.006 * s, 0.03 * s, "z"));
      });
      k.with([at(0.46), drop(0.6) - 0.02 * s, 0.1 * s], () => {
        k.finish(F.Alu).plate(oval(0.05 * s, 0.04 * s, 5, 32), 0.022 * s, "z", 0.002);
        for (const { p } of spread(oval(0.041 * s, 0.031 * s, 5, 32), 6, 0.5)) k.with([p[0], p[1], 0.011 * s], () => k.finish(F.Steel).bolt(0.0042 * s, "z"));
      });
      k.with([at(0.5), under + 0.004, 0], () => k.finish(F.Steel).bolt(0.009 * s), [Math.PI, 0, 0]);
    }
    // Selector lever, plug of the control unit, oil cooler unions.
    k.with([at(0.47), drop(0.6) + 0.02 * s, 0.104 * s], () => {
      k.finish(F.Steel).cyl(0.009 * s, 0.03 * s, "z");
      k.with([-0.018 * s, -0.012 * s, 0.013 * s], () => k.plate(band([[0.018 * s, 0.012 * s, 0.013 * s], [-0.024 * s, -0.016 * s, 0.008 * s]], 24), 0.005 * s, "z", 0.001));
      k.with([-0.042 * s, -0.028 * s, 0.019 * s], () => k.sphere(0.006 * s));
    });
    k.with([at(0.53), drop(0.7) - 0.03 * s, -0.104 * s], () => {
      k.finish(F.Black).cyl(0.021 * s, 0.03 * s, "z");
      k.with([0, 0, -0.012 * s], () => k.ring(0.024 * s, 0.02 * s, 0.01 * s, "z"));
    });
    for (const t of [0.36, 0.41]) k.with([at(t), drop(0.5) + 0.03 * s, -0.112 * s], () => {
      k.finish(F.Steel).turn([[0, 0.009 * s], [0.012 * s, 0.009 * s], [0.012 * s, 0.006 * s], [0.03 * s, 0.006 * s], [0.03 * s, 0]], "z", 12);
    }, [0, Math.PI, 0]);
    if (!heavy) {
      // The rear mount on its cross member.
      k.with([at(0.8), 0, 0], () => {
        k.finish(F.Alu).with([0, -0.066 * s, 0], () => k.box(0.05 * s, 0.03 * s, 0.08 * s, 0.005 * s));
        k.finish(F.Rubber).with([0, -0.087 * s, 0], () => k.box(0.044 * s, 0.018 * s, 0.07 * s, 0.006 * s));
        k.finish(F.Iron).with([0, -0.101 * s, 0], () => k.box(0.06 * s, 0.012 * s, 0.36 * s, 0.003));
        for (const q of [1, -1]) {
          k.finish(F.Iron).with([0, -0.1 * s, 0], () => rib(k, [[0.024 * s, 0, q * 0.05 * s], [0.024 * s, 0, q * 0.17 * s]], [[0, 1, 0], [0, 1, 0]], 0.014, 0.004));
          k.with([0, -0.095 * s, q * 0.155 * s], () => k.finish(F.Steel).bolt(0.007 * s));
        }
      });
    }
    // Four-wheel drive: the transfer case beside the tail with its output
    // to the front axle.
    const split = transferOf(layout);
    if (split) {
      const [x, y, z] = split.map((q, i) => q - part.center[i]!) as Vec3;
      const o = (g: number) => band([[0, 0, 0.07 + g], [z, y, 0.052 + g]], n);
      k.finish(F.Cast);
      casting(k, [{ z: x - 0.085, o: o(-0.008) }, { z: x - 0.078, o: o(0) }, { z: x - 0.03, o: o(0) }, { z: x - 0.024, o: o(-0.006) }], "x");
      caseFlange(k, o(0), x - 0.054, 0.012, 12, 0.0042, "x", -1);
      k.with([x, y, z], () => k.finish(F.Cast).turn([[-0.03, 0.044], [-0.012, 0.03], [0, 0.03], [0, 0]], "x"));
    }
  }, [0, dir > 0 ? 0 : Math.PI, 0]);
}

// Where the shaft to the front axle leaves the gearbox of a four-wheel
// drive with a longitudinal engine.
function transferOf(layout: CarLayout): Vec3 | null {
  const box = partOf(layout, "gearbox");
  const engine = partOf(layout, "engine");
  if (!box || box.axis !== "x" || !engine || !partOf(layout, "front-diff")) return null;
  return [box.center[0] - box.size[0] * 0.2, box.center[1] - 0.03, engine.center[2] + engine.size[2] / 2 + 0.03];
}

// The gear case of a motorcycle behind the crankcase, or the belt case of
// a scooter beside its rear wheel.
function gearboxMoto(k: Kit, part: Part, layout: CarLayout): void {
  const [x, y, z] = part.size;
  if (x > y * 1.8) {
    const o = (g: number) => band([[x / 2 - y * 0.42, 0, y * 0.42 + g], [-x / 2 + y * 0.5, 0, y * 0.5 + g]], 56);
    k.finish(F.Cast);
    casting(k, [{ z: -z / 2, o: o(-0.012) }, { z: -z / 2 + 0.01, o: o(-0.004) }, { z: z * 0.12, o: o(-0.004) }], "z");
    caseFlange(k, o(-0.006), z * 0.12, 0.012, 12, 0.0038, "z", 1);
    k.finish(F.Alu);
    casting(k, [{ z: z * 0.18, o: o(-0.006) }, { z: z * 0.36, o: o(-0.01) }, { z: z * 0.44, o: o(-0.018) }, { z: z * 0.46, o: o(-0.03) }], "z");
    for (const c of [x / 2 - y * 0.42, -x / 2 + y * 0.5]) k.with([c, 0, z * 0.46], () => {
      k.finish(F.Alu).turn([[-0.004, y * 0.3], [0.003, y * 0.27], [0.003, y * 0.1], [0.001, y * 0.09], [0.001, 0]], "z");
      k.round(10, "z", () => rib(k, [[y * 0.12, 0, 0.003], [y * 0.25, 0, 0.003]], [[0, 0, 1], [0, 0, 1]], 0.002, 0.004));
    });
    return;
  }
  const o = (g: number) => band([[x * 0.16, y * 0.08, y * 0.34 + g], [-x * 0.14, y * 0.12, y * 0.3 + g], [0, -y * 0.16, y * 0.33 + g]], 56);
  k.finish(F.Cast);
  casting(k, [{ z: -z * 0.36, o: o(-0.002) }, { z: z * 0.36, o: o(-0.002) }], "z");
  caseFlange(k, o(-0.004), 0, 0.01, 10, 0.0036, "z", 1);
  for (const q of [1, -1]) {
    k.with([0, 0, 0], () => {
      const c = (g: number) => band([[x * 0.12, y * 0.06, y * 0.3 + g], [-x * 0.1, -y * 0.06, y * 0.28 + g]], 48);
      k.finish(q > 0 ? F.Cast : F.Alu);
      casting(k, [{ z: z * 0.35, o: c(0.004) }, { z: z * 0.44, o: c(0.002) }, { z: z * 0.48, o: c(-0.004) }, { z: z * 0.5, o: c(-0.014) }], "z");
      for (const { p, out } of spread(c(0.002), 9)) k.with([p[0] - out[0] * 0.0, p[1], z * 0.4], () => {
        k.finish(F.Cast).cyl(0.0068, z * 0.12, "z");
        k.with([0, 0, z * 0.06], () => k.finish(F.Steel).bolt(0.0036, "z"));
      });
      k.with([0, 0, z * 0.5], () => k.finish(F.Alu).turn([[-0.004, y * 0.2], [0.002, y * 0.18], [0.002, y * 0.13], [0, y * 0.12], [0, 0]], "z"));
    }, q > 0 ? [0, 0, 0] : [0, Math.PI, 0]);
  }
  k.with([-x * 0.05, y * 0.4, z * 0.12], () => sensor(k, 0.8));
  void layout;
}

// --- Turbocharger ----------------------------------------------------------------------

// A spiral housing round the x axis: its section grows from r0 to r1 on the
// way round and leaves along a tangent. end: the angle where it leaves.
function volute(k: Kit, x: number, base: number, r0: number, r1: number, end: number, dir: 1 | -1, out: number, r2 = r1): void {
  const n = Math.round(56 * Math.max(0.6, k.quality));
  const path: Vec3[] = [];
  const radii: number[] = [];
  for (let i = 0; i <= n; i++) {
    const t = i / n;
    const a = end - dir * (1 - t) * Math.PI * 1.94;
    const r = r0 + (r1 - r0) * t ** 0.85;
    path.push([x, Math.cos(a) * (base + r), Math.sin(a) * (base + r)]);
    radii.push(r);
  }
  const [ty, tz] = [-Math.sin(end) * dir, Math.cos(end) * dir];
  const e = path[path.length - 1]!;
  for (const t of [0.25, 0.5, 0.75, 1]) {
    path.push([x, e[1] + ty * out * t, e[2] + tz * out * t]);
    radii.push(r1 + (r2 - r1) * t);
  }
  const l = path.map((_, i) => lengthOf(path.slice(0, i + 1)));
  const total = l[l.length - 1]!;
  sweep(k, path, (t) => {
    let i = 0;
    while (i < l.length - 2 && l[i + 1]! < t * total - 1e-9) i++;
    const f = clamp((t * total - l[i]!) / (l[i + 1]! - l[i]! || 1), 0, 1);
    return radii[i]! + (radii[i + 1]! - radii[i]!) * f;
  });
}
// Where such a housing ends, and the way out.
function voluteEnd(x: number, base: number, r1: number, end: number, dir: 1 | -1, out: number): { p: Vec3; d: Vec3 } {
  const d: Vec3 = [0, -Math.sin(end) * dir, Math.cos(end) * dir];
  return { p: [x, Math.cos(end) * (base + r1) + d[1] * out, Math.sin(end) * (base + r1) + d[2] * out], d };
}
const turbineIn = () => voluteEnd(TURBINE.x, TURBINE.base, TURBINE.to, Math.PI / 2, -1, 0.05);
const compressorOut = (wide: boolean) => voluteEnd(COMPRESSOR.x, COMPRESSOR.base, COMPRESSOR.to, wide ? -Math.PI / 2 : Math.PI, 1, wide ? 0.052 : 0.03);

function wheelOf(k: Kit, r: number, depth: number, blades: number): void {
  // A bladed wheel seen from +x: hub, blades leaning into the turn, a nut.
  k.turn([[-depth, r * 0.96], [-depth * 0.8, r * 0.9], [-depth * 0.35, r * 0.4], [0, r * 0.24], [depth * 0.1, r * 0.2], [depth * 0.1, 0]], "x");
  k.round(blades, "x", () => {
    const steps = 5;
    const line: Vec3[] = [];
    const out: Vec3[] = [];
    for (let i = 0; i <= steps; i++) {
      const t = i / steps;
      const a = t * 0.5;
      const q = r * (0.26 + 0.66 * t);
      line.push([-depth * (0.1 + 0.7 * t), Math.cos(a) * q, Math.sin(a) * q]);
      out.push([1, 0.2, 0]);
    }
    rib(k, line, out, depth * 0.42, r * 0.045);
  });
  k.with([depth * 0.1, 0, 0], () => k.bolt(r * 0.15, "x"));
}

function turbo(k: Kit, m: Mount): void {
  const f = turboFrame(m)!;
  const fine = Math.round(48 * Math.max(0.6, k.quality));
  k.with(f.home, () => {
    // Turbine side: iron, the inlet flange upwards, the outlet along -x.
    const T = TURBINE;
    k.finish(F.Iron);
    volute(k, T.x, T.base, T.from, T.to, Math.PI / 2, -1, 0.05, T.to);
    k.turn([[T.x - 0.046, 0.0225], [T.x - 0.046, 0.028], [T.x - 0.041, 0.03], [T.x - 0.036, 0.0265], [T.x - 0.022, 0.026], [T.x - 0.012, 0.033], [T.x + 0.008, 0.036], [T.x + 0.017, 0.034], [T.x + 0.017, 0]], "x", fine);
    // Webs from the outlet to the scroll, and the studs of its flange.
    k.round(6, "x", () => rib(k, [[T.x - 0.036, 0.0262, 0], [T.x - 0.022, 0.0262, 0], [T.x - 0.013, 0.034, 0]], [[0, 1, 0], [-0.3, 1, 0], [-1, 0.6, 0]], 0.004, 0.0036), 0.5);
    k.round(4, "x", () => {
      k.with([T.x - 0.0435, 0.0305, 0], () => k.finish(F.Iron).cyl(0.0056, 0.006, "x"));
      k.with([T.x - 0.0465, 0.0305, 0], () => k.finish(F.Steel).bolt(0.0036, "x"), [0, Math.PI, 0]);
    }, 0.4);
    k.finish(F.Iron);
    k.turn([[T.x - 0.018, 0], [T.x - 0.018, 0.0225], [T.x - 0.046, 0.0225]].reverse() as P2[], "x", fine);
    k.with([T.x - 0.02, 0, 0], () => {
      k.finish(F.Heat);
      wheelOf(k, 0.0205, 0.012, 10);
    }, [0, Math.PI, 0]);
    const inlet = turbineIn();
    aim(k, inlet.p, inlet.d, () => {
      const holes: [number, number, number][] = [[1, 1], [1, -1], [-1, 1], [-1, -1]].map(([a, b]) => [a! * 0.019, b! * 0.0185, 0.008]);
      k.with([-0.004, 0, 0], () => k.finish(F.Iron).plate(band(holes, 32), 0.009, "x", 0.001));
      for (const [z, y] of holes) k.with([-0.0085, y, z], () => k.finish(F.Steel).bolt(0.0044, "x"), [0, Math.PI, 0]);
    });
    // Compressor side: aluminium, the hose neck of the inlet along +x.
    const C = COMPRESSOR;
    const out = compressorOut(f.wide);
    k.finish(F.Alu);
    volute(k, C.x, C.base, C.from, C.to, f.wide ? -Math.PI / 2 : Math.PI, 1, f.wide ? 0.052 : 0.03, 0.0165);
    k.finish(F.Alu).turn([[C.x - 0.019, 0], [C.x - 0.019, 0.042], [C.x - 0.013, 0.0445], [C.x + 0.004, 0.039], [C.x + 0.012, 0.031], [C.x + 0.02, 0.0255], [C.x + 0.04, 0.0245], [C.x + 0.042, 0.0262], [C.x + 0.047, 0.0262], [C.x + 0.049, 0.0245], [C.x + 0.049, 0.021]], "x", fine);
    k.turn([[C.x + 0.049, 0.021], [C.x + 0.026, 0.019], [C.x + 0.012, 0.0185], [C.x + 0.012, 0]], "x", fine);
    k.round(8, "x", () => rib(k, [[C.x + 0.036, 0.0245, 0], [C.x + 0.02, 0.0255, 0], [C.x + 0.011, 0.032, 0]], [[0, 1, 0], [0.3, 1, 0], [1, 0.8, 0]], 0.0028, 0.0026), 0.2);
    k.with([C.x + 0.026, 0, 0], () => {
      k.finish(F.Alu);
      wheelOf(k, 0.0178, 0.013, 12);
    });
    aim(k, out.p, out.d, () => k.finish(F.Alu).turn([[-0.012, 0.0165], [-0.01, 0.0182], [-0.006, 0.0182], [-0.004, 0.0165], [0, 0.0162], [0, 0.0135], [-0.02, 0.0135], [-0.02, 0]], "x"));
    // Centre housing with the oil feed on top, the drain below and water
    // unions; bolts round the back plate.
    k.finish(F.Iron).turn([[T.x + 0.014, 0], [T.x + 0.014, 0.039], [T.x + 0.02, 0.0395], [T.x + 0.023, 0.028], [T.x + 0.032, 0.0235], [T.x + 0.044, 0.0245], [T.x + 0.05, 0.034], [C.x - 0.016, 0.036], [C.x - 0.016, 0]], "x", fine);
    k.round(6, "x", () => k.with([C.x - 0.0195, 0.0385, 0], () => k.finish(F.Steel).bolt(0.0036, "x"), [0, Math.PI, 0]), 0.3);
    k.with([T.x + 0.017, 0, 0], () => vBand(k, 0.0355));
    const mid = (T.x + C.x) / 2 + 0.002;
    k.with([mid, 0.022, 0], () => {
      k.finish(F.Steel).turn([[0, 0.0085], [0.006, 0.0085], [0.006, 0.0062], [0.016, 0.0062], [0.016, 0]], "y", 12);
      k.with([0, 0.0115, 0], () => k.finish(F.Steel).ring(0.0088, 0.005, 0.0075, "y"));
      k.with([0, 0.016, 0], () => k.finish(F.Steel).bolt(0.0058));
    });
    k.finish(F.Steel).tube([[mid, 0.0335, 0.006], [mid, 0.0335, 0.026], [mid, 0.012, 0.042], [mid, -0.012, 0.05]], 0.0026, 0.012);
    k.with([mid, -0.022, 0], () => {
      k.finish(F.Iron).turn([[-0.012, 0], [-0.012, 0.011], [0.004, 0.0125], [0.004, 0]], "y");
      k.with([0, -0.014, 0], () => k.finish(F.Steel).plate(band([[0, 0, 0.012], [0, 0.017, 0.006], [0, -0.017, 0.006]], 28), 0.004, "y", 0.0007));
      for (const s of [1, -1]) k.with([0, -0.016, s * 0.017], () => k.finish(F.Steel).bolt(0.0035), [Math.PI, 0, 0]);
    });
    k.finish(F.Steel).tube([[mid, -0.036, 0], [mid, -0.056, 0.002], [mid, -0.068, 0.03], [mid, -0.07, 0.044]], 0.0078, 0.02);
    // The wastegate: a pressure can beside the compressor, the rod to the
    // lever on the turbine.
    const can: Vec3 = [C.x + 0.004, f.wide ? -0.058 : 0.052, f.wide ? -0.03 : -0.026];
    k.with(can, () => {
      k.finish(F.Steel).turn([[-0.014, 0], [-0.014, 0.012], [-0.011, 0.0175], [-0.002, 0.019], [-0.002, 0.021], [0.002, 0.021], [0.002, 0.019], [0.011, 0.0165], [0.014, 0.01], [0.014, 0]], "x", 32);
      k.with([0.014, 0, 0], () => k.finish(F.Brass).cyl(0.003, 0.018, "x"));
      k.with([0.0, -can[1] * 0.18, 0.01], () => k.finish(F.Iron).box(0.004, 0.034, 0.02, 0.001));
    });
    const lever: Vec3 = [T.x - 0.012, can[1] * 0.86, can[2]];
    k.finish(F.Steel).tube([[can[0] - 0.012, can[1], can[2]], [lever[0], lever[1], lever[2]]], 0.0022, 0);
    k.with([lever[0] + 0.018, can[1] * 0.93, can[2]], () => k.finish(F.Steel).cyl(0.0042, 0.01, "x"));
    k.with([lever[0], lever[1], lever[2]], () => {
      k.finish(F.Steel).cyl(0.0052, 0.01, "z");
      k.with([0, lever[1] > 0 ? -0.01 : 0.01, 0.006], () => k.plate(band([[0, 0.012, 0.006], [0, -0.012, 0.006]].map((q) => [q[0]!, q[1]!, q[2]!]), 20), 0.004, "z", 0.0007));
      k.with([0, lever[1] > 0 ? -0.022 : 0.022, 0.012], () => k.finish(F.Iron).cyl(0.007, 0.022, "z"));
    });
    // The plate that says what it is stays blank.
    k.with([C.x + 0.012, 0.031, 0.02], () => k.finish(F.Steel).box(0.012, 0.001, 0.016, 0), [0.6, 0, -0.5]);
  }, [0, f.yaw, 0], f.q);
}

// --- Exhaust ----------------------------------------------------------------------------

// The exhaust ports of a leaning head: on its outer side, which looks down
// as far as the bank leans. d: the way out of them.
function portsOfBank(layout: CarLayout, m: Mount): { ports: Vec3[]; d: Vec3; lean: number } {
  const head = headOn(layout, m.side)!;
  const [along, out] = m.wide ? [2, 0] : [0, 2];
  const lean = Math.atan2(Math.abs(head.center[out]! - m.engine.center[out]!), head.center[1] - m.engine.center[1] + m.engine.size[1] * 0.25);
  const [cos, sin] = [Math.cos(lean), Math.sin(lean)];
  const d: Vec3 = [m.side[0] * cos, -sin, m.side[2] * cos];
  const n: Vec3 = [m.side[0] * sin, cos, m.side[2] * sin];
  const c = add(add(head.center, d, head.size[out]! / 2), n, -head.size[1] * 0.12);
  const ports = cylindersAlong(layout, head).map((x) => {
    const p: Vec3 = [...c];
    p[along] = x;
    return p;
  });
  return { ports, d, lean };
}

// The manifold of a flat engine: the ports look at the road, short pipes run
// into one along the bank to the gearbox end and on to a turbine at `to`.
// Returns where it ends and the way it looks.
function lowManifold(k: Kit, layout: CarLayout, m: Mount, to: Vec3 | null, r: number): { p: Vec3; d: Vec3 } {
  const { ports } = portsOfBank(layout, m);
  const x0 = partOf(layout, "gearbox")!.center[0];
  const ex = Math.sign(x0 - m.engine.center[0]) || -1;
  const line = [...ports].sort((a, b) => (a[0] - b[0]) * ex);
  const y = Math.max(line[0]![1] - r * 2.4, layout.hull.profile.clearance + r + 0.02);
  const pitch = Math.abs(line[1]![0] - line[0]![0]);
  line.forEach((p, i) => {
    aim(k, add(p, [0, -1, 0], r * 0.2), [0, -1, 0], () => {
      const g = Math.min(pitch * 0.4, r * 1.55);
      k.finish(F.Iron).plate(band([[0, 0, r * 1.35], [g, r * 1.2, r * 0.42], [-g, -r * 1.2, r * 0.42]], 32), r * 0.42, "x", 0.001);
      for (const s of [1, -1]) k.with([r * 0.2, s * r * 1.2, s * g], () => k.finish(F.Copper).bolt(r * 0.24, "x"));
    }, [0, 0, 1]);
    k.finish(F.Heat);
    if (i) sweep(k, [add(p, [0, -1, 0], r * 0.3), [p[0], y, p[2]]], r * 0.96);
  });
  const [far, near] = [line[0]!, line[line.length - 1]!];
  const end: Vec3 = [near[0] + ex * 0.045, y, near[2]];
  const run: Vec3[] = [add(far, [0, -1, 0], r * 0.3), [far[0] + ex * r * 0.4, y, far[2]], end];
  if (to) {
    const z = to[2] - m.side[2] * 0.045;
    run.push([to[0], y + 0.01, z], [to[0], to[1] + 0.045, z], [to[0], to[1] + 0.05, to[2]], to);
  }
  sweep(k, smooth(run, r * 1.9, k.quality), r * 1.08);
  return { p: end, d: [ex, 0, 0] };
}

// The exhaust ports in the side of the cylinder head: one per coil.
function portsOf(layout: CarLayout, m: Mount): Vec3[] {
  const head = partOf(layout, "cylinder-head");
  if (!head) return [];
  const along = m.wide ? 2 : 0;
  const out = m.wide ? 0 : 2;
  return layout.parts.filter((p) => /^coil-\d+$/.test(p.id)).map((c) => {
    const p: Vec3 = [head.center[0], head.center[1] - head.size[1] * 0.12, head.center[2]];
    p[along] = c.center[along];
    p[out] = head.center[out] + m.side[out] * (head.size[out] / 2);
    return p;
  }).sort((a, b) => a[along] - b[along]);
}

function manifold(k: Kit, layout: CarLayout, m: Mount, to: Vec3, r: number): void {
  const bank = headsOf(layout).length > 1 ? portsOfBank(layout, m) : null;
  const ports = bank ? bank.ports : portsOf(layout, m);
  if (ports.length < 2) return;
  const way = bank ? bank.d : m.side;
  const axis: Vec3 = m.wide ? [0, 0, 1] : [1, 0, 0];
  const ai = m.wide ? 2 : 0;
  const reach = bank ? r * 2.2 : Math.max(0, m.engine.size[m.wide ? 0 : 2] / 2 - Math.abs(ports[0]![m.wide ? 0 : 2] - m.engine.center[m.wide ? 0 : 2])) + r * 1.75;
  const pitch = Math.abs(ports[1]![ai] - ports[0]![ai]);
  const zc = to[ai];
  ports.forEach((p, i) => {
    // The flange: an eye round each port, two studs, a bar to the next.
    aim(k, add(p, way, r * 0.2), way, () => {
      const g = Math.min(pitch * 0.4, r * 1.55);
      k.finish(F.Iron).plate(band([[0, 0, r * 1.35], [g, r * 1.2, r * 0.42], [-g, -r * 1.2, r * 0.42]], 32), r * 0.42, "x", 0.001);
      for (const s of [1, -1]) k.with([r * 0.2, s * r * 1.2, s * g], () => k.finish(F.Copper).bolt(r * 0.24, "x"));
    });
    if (i) aim(k, add(mix(ports[i - 1]!, p, 0.5), way, r * 0.2), way, () => k.finish(F.Iron).box(r * 0.36, r * 0.9, pitch * 0.5, 0.001));
    // The runner: out, down and in to the collector. The outer ones lie
    // over the inner ones, which keeps all four apart until they meet.
    const off = (p[ai] - zc) / (pitch * ports.length);
    const end = add(add(to, axis, clamp(off * 1.6, -0.55, 0.55) * r * 1.5), [0, r * 1.5, 0]);
    const out = add(p, way, reach);
    const low: Vec3 = add(add(end, axis, off * r * 3.2), [0, Math.max(r * 1.6, (p[1] - end[1]) * (0.3 + 0.3 * Math.abs(off))), 0]);
    k.finish(F.Heat);
    sweep(k, smooth([add(p, way, r * 0.3), out, low, end], r * 2.1, k.quality), r * 0.96);
  });
  // The collector, a cone on the flange.
  aim(k, to, [0, 1, 0], () => {
    k.finish(F.Heat).turn([[r * 0.35, 0], [r * 0.35, r * 1.15], [r * 0.8, r * 1.3], [r * 1.7, r * 1.75], [r * 2.6, r * 1.62], [r * 3.1, r * 1.1], [r * 3.2, 0]], "x");
  });
}

// A rubber hanger with the two steel rods it joins, over the pipe at p.
function hanger(k: Kit, p: Vec3, r: number, side = 1): void {
  k.with(p, () => {
    const z = side * (r + 0.03);
    k.finish(F.Steel).tube([[0, 0, side * r * 0.8], [0, 0, z], [0, 0.034, z], [0.03, 0.034, z]], 0.0042, 0.012);
    k.with([0.018, 0.049, z], () => {
      k.finish(F.Rubber).plate(band([[0, 0.017, 0.012], [0, -0.017, 0.012]], 24), 0.016, "x", 0.002);
      for (const y of [-0.015, 0.015]) k.with([0.0, y, 0], () => k.finish(F.Steel).cyl(0.0062, 0.021, "x"));
    });
    k.finish(F.Steel).tube([[0.034, 0.064, z], [0.0, 0.064, z], [-0.016, 0.064, z], [-0.016, 0.088, z]], 0.0042, 0.01);
    k.with([-0.016, 0.09, z], () => k.finish(F.Steel).box(0.036, 0.003, 0.022, 0));
  });
}

// A flexible section: braided steel between two collars, along x, centred.
function flexible(k: Kit, r: number, length: number): void {
  const n = Math.max(5, Math.round(length / (r * 0.3)));
  const profile: P2[] = [[-length / 2, r * 1.05]];
  for (let i = 0; i < n; i++) {
    const x = -length / 2 + (length * (i + 0.1)) / n;
    const w = length / n;
    profile.push([x, r * 1.22], [x + w * 0.25, r * 1.34], [x + w * 0.45, r * 1.36], [x + w * 0.65, r * 1.32], [x + w * 0.85, r * 1.22]);
  }
  profile.push([length / 2, r * 1.05]);
  k.finish(F.Steel).turn(profile, "x");
  for (const s of [1, -1]) k.with([(s * length) / 2, 0, 0], () => k.finish(F.Steel).ring(r * 1.42, r, r * 0.55, "x"));
}

// A sleeve clamp with two bolts where two pipes meet.
function sleeve(k: Kit, r: number): void {
  k.finish(F.Steel).ring(r * 1.14, r * 0.98, r * 2.2, "x");
  for (const s of [1, -1]) k.with([s * r * 0.55, r * 1.24, 0], () => {
    for (const q of [1, -1]) k.with([0, 0, q * r * 0.17], () => k.box(r * 0.8, r * 0.42, r * 0.1, 0));
    k.cyl(r * 0.09, r * 0.9, "z");
    k.with([0, 0, r * 0.24], () => k.bolt(r * 0.15, "z"));
  });
}

function carExhaust(k: Kit, tube: Tube, layout: CarLayout, m: Mount): void {
  const r = tube.radius;
  const cat = partOf(layout, "catalyst")!;
  const mid = partOf(layout, "middle-silencer");
  const rear = partOf(layout, "rear-silencer")!;
  const f = turboFrame(m);
  const inside = (p: Vec3) => clampInside(layout.hull, p, r + 0.008);
  const pipe = (points: Vec3[], bend = r * 2.6): Vec3[] => {
    const path = smooth(points, bend, k.quality);
    k.finish(F.Steel);
    sweep(k, path, r);
    return path;
  };
  // The manifold, down to the turbine or the front pipe.
  const e = m.side;
  let start: Vec3;
  let lead: Vec3[];
  const pr = r * 0.66;
  const floor = m.engine.center[1] - m.engine.size[1] / 2;
  const underneath = Math.min(cat.center[1], floor - r - 0.012);
  // Two banks: the other one has a manifold of its own.
  const second = tube.branches?.[0]?.[0];
  const low = !!second && portsOfBank(layout, m).lean > 1.2;
  if (f) {
    const t = turbineIn();
    if (low) lowManifold(k, layout, m, f.at(t.p), pr);
    else manifold(k, layout, m, f.at(t.p), pr);
    start = f.at([TURBINE.x - 0.046, 0, 0]);
    const away = f.way([-1, 0, 0]);
    aim(k, f.at([TURBINE.x - 0.0435, 0, 0]), away, () => vBand(k, 0.029 * f.q));
    lead = [start, add(start, away, r * 2.6)];
  } else if (low) {
    const { p, d } = lowManifold(k, layout, m, null, pr);
    start = p;
    lead = [start, add(start, d, 0.05)];
    aim(k, add(start, d, 0.01), d, () => pipeFlange(k, r, 3));
  } else {
    const p = tube.points[0]!;
    start = [p[0], p[1] - 0.02, p[2]];
    manifold(k, layout, m, start, pr);
    lead = [start, add(start, [0, -0.09, 0])];
    aim(k, add(start, [0, -0.02, 0]), [0, -1, 0], () => pipeFlange(k, r, 3));
  }
  const last = lead[lead.length - 1]!;
  const inX = cat.center[0] + cat.size[0] / 2;
  const back = -cat.size[0] / 2 + cat.center[0];
  // Down in front of or beside the engine, then under it to the catalyst.
  const ahead = last[0] > inX + 0.16;
  const from = ahead ? [[last[0] - e[0] * 0.0, underneath + 0.03, last[2] - (m.wide ? 0.02 : 0)], [last[0] - 0.09, underneath, last[2] * 0.7 + cat.center[2] * 0.3], [Math.max(inX + 0.07, last[0] - 0.42), cat.center[1], cat.center[2]]] as Vec3[]
    : [[last[0], underneath + 0.04, last[2]], [inX + 0.09, underneath, (last[2] + cat.center[2]) / 2], [inX + 0.09, cat.center[1], cat.center[2]]] as Vec3[];
  const front = pipe([...lead, ...from, [inX - 0.01, cat.center[1], cat.center[2]]].map((p, i) => (i < lead.length ? p : inside(p as Vec3)) as Vec3), r * 2);
  const straight = Math.max(0, front.length > 1 ? v(front[front.length - 1]!).distanceTo(v(front[front.length - 2]!)) : 0);
  if (straight > 0.17) aim(k, along(front, -Math.min(straight * 0.5, 0.13)).p, [1, 0, 0], () => flexible(k, r, Math.min(0.1, straight * 0.5)));
  aim(k, along(front, -0.022).p, along(front, -0.022).d, () => pipeFlange(k, r, 3, 0.5));
  if (second) {
    // Its pipe crosses under the engine and joins the first ahead of the
    // catalyst.
    const other: Mount = { ...m, side: [-e[0], 0, -e[2]], turbo: null };
    const join = along(front, -Math.min(0.12, lengthOf(front) * 0.3)).p;
    let from: Vec3;
    let out: Vec3;
    if (low) {
      const { p, d } = lowManifold(k, layout, other, null, pr);
      from = p;
      out = add(p, d, 0.05);
      aim(k, add(p, d, 0.01), d, () => pipeFlange(k, r, 3));
    } else {
      from = [second[0], second[1] - 0.02, second[2]];
      out = add(from, [0, -0.07, 0]);
      manifold(k, layout, other, from, pr);
      aim(k, add(from, [0, -0.02, 0]), [0, -1, 0], () => pipeFlange(k, r, 3));
    }
    const y = Math.min(underneath, join[1]);
    const x = clamp(out[0], join[0] - 0.2, join[0] + 0.1);
    pipe([from, out, inside([out[0], y, out[2]]), inside([(out[0] + x) / 2, y, out[2] * 0.6 + join[2] * 0.4]), join], r * 2);
  }
  // Catalyst to the rear silencer, past the middle one.
  const s = silencerShift(layout, rear);
  const box = add(rear.center, [s, 0, 0]);
  const [bx, by, bz] = silencerShape(rear);
  const inlet: Vec3 = [box[0] + bx - 0.008, box[1] + 0.012, box[2] + bz * 0.18];
  const route = tube.points;
  if (mid) {
    const a: Vec3 = [back + 0.01, cat.center[1], cat.center[2]];
    const b: Vec3 = [mid.center[0] + mid.size[0] / 2 - 0.01, mid.center[1], mid.center[2]];
    if (a[0] - b[0] > 0.02) {
      const p = pipe([a, b]);
      aim(k, along(p, 0.03).p, [-1, 0, 0], () => pipeFlange(k, r, 3, 0.5));
      if (lengthOf(p) > 0.7) aim(k, along(p, lengthOf(p) * 0.55).p, [1, 0, 0], () => sleeve(k, r));
      if (lengthOf(p) > 0.5) hanger(k, along(p, lengthOf(p) - 0.12).p, r);
    }
    const c: Vec3 = [mid.center[0] - mid.size[0] / 2 + 0.01, mid.center[1], mid.center[2]];
    const diff = partOf(layout, "rear-diff");
    let way: Vec3[];
    if (diff) {
      // Under the drive shafts, beside the differential.
      const z = diff.center[2] - diff.size[2] / 2 - r + 0.008;
      const y = Math.min(c[1], diff.center[1] - 0.045 - r - 0.03);
      way = [[Math.min(c[0] - 0.05, layout.rearAxle + 0.32), y, c[2] * 0.5 + z * 0.5], [layout.rearAxle + 0.15, y, z], [layout.rearAxle - 0.13, y, z]];
    } else {
      way = route.slice(-4, -2);
    }
    way = way.filter((p) => p[0] < c[0] - 0.02 && p[0] > inlet[0] + 0.03);
    const p = pipe([c, ...way.map(inside), [Math.min(inlet[0] + 0.07, (way[way.length - 1] ?? c)[0] - 0.02), inlet[1], inlet[2]], inlet], r * 3.2);
    aim(k, along(p, 0.04).p, along(p, 0.04).d, () => sleeve(k, r));
  } else {
    pipe([[back + 0.01, cat.center[1], cat.center[2]], [(back + inlet[0]) / 2, (cat.center[1] + inlet[1]) / 2, (cat.center[2] + inlet[2]) / 2], inlet], r * 2);
  }
  // The tail pipe with its polished end.
  const tip = route[route.length - 1]!;
  const from2: Vec3 = [box[0] - bx * 0.2, box[1] - by * 0.1, box[2] - bz + 0.012];
  const turn: Vec3 = [from2[0], from2[1], Math.min(from2[2] - 0.05, tip[2])];
  const tail = pipe([from2, turn, ...(tip[0] < turn[0] - 0.12 ? [[turn[0] - 0.09, tip[1], tip[2]] as Vec3] : []), [Math.min(tip[0], turn[0] - 0.05), tip[1], tip[2]]], r * 1.8);
  const end = along(tail, -0.001);
  aim(k, end.p, [-1, 0, 0], () => k.finish(F.Chrome).turn([[-0.085, r * 0.98], [-0.075, r * 1.26], [-0.066, r * 1.34], [0.042, r * 1.34], [0.047, r * 1.3], [0.047, r * 1.2], [0.036, r * 1.17], [-0.05, r * 1.15], [-0.05, 0]], "x", k.seg(r * 2)));
  hanger(k, along(tail, Math.min(0.05, lengthOf(tail) * 0.3)).p, r * 0.2, -1);
}

// The rear silencer sits on the catalyst in cars with the engine at the
// back: there it moves back as far as the body lets it.
function silencerShift(layout: CarLayout, rear: Part): number {
  const cat = partOf(layout, "catalyst");
  if (!cat || cat.shape !== "cylinder" || layout.heavy) return 0;
  const over = rear.center[0] + rear.size[1] / 2 - (cat.center[0] - cat.size[0] / 2);
  const room = rear.center[0] - rear.size[1] / 2 - layout.hull.rear - 0.09;
  return over > 0 && Math.abs(cat.center[0] - rear.center[0]) < 0.3 ? -clamp(over + 0.03, 0, Math.max(0, room)) : 0;
}
// Half extents of the oval shell.
const silencerShape = (p: Part): Vec3 => [p.size[1] * 0.5, p.size[1] * 0.37, p.size[0] / 2];

function truckExhaust(k: Kit, tube: Tube, layout: CarLayout, m: Mount): void {
  const r = tube.radius;
  const cat = partOf(layout, "catalyst")!;
  const f = turboFrame(m);
  const pts = tube.points;
  if (!f) return;
  manifold(k, layout, m, f.at(turbineIn().p), 0.03);
  const start = f.at([TURBINE.x - 0.046, 0, 0]);
  const away = f.way([-1, 0, 0]);
  aim(k, f.at([TURBINE.x - 0.0435, 0, 0]), away, () => vBand(k, 0.029 * f.q));
  // Into the front end of the box.
  const into: Vec3 = [cat.center[0] + cat.size[0] / 2 - 0.01, cat.center[1] + cat.size[1] * 0.12, cat.center[2]];
  const one = add(start, away, r * 1.8);
  const above = cat.center[1] > pts[0]![1];
  const path = smooth(above
    ? [start, one, [one[0], into[1], one[2] - 0.03], [into[0] + 0.12, into[1], into[2]], into]
    : [start, one, [Math.max(one[0], into[0] + 0.16), (one[1] + into[1]) / 2, (one[2] + into[2]) / 2], [into[0] + 0.14, into[1], into[2]], into], r * 2.2, k.quality);
  k.finish(F.Steel);
  sweep(k, path, (t) => r * Math.min(1, 0.72 + t * 3));
  aim(k, along(path, lengthOf(path) * 0.55).p, along(path, lengthOf(path) * 0.55).d, () => flexible(k, r, 0.14));
  aim(k, along(path, -0.03).p, along(path, -0.03).d, () => vBand(k, r * 1.05));
  const tip = pts[pts.length - 1]!;
  const out: Vec3 = [cat.center[0] - cat.size[0] / 2 + 0.01, cat.center[1] - cat.size[1] * 0.1, cat.center[2]];
  const tail = smooth([out, [Math.max(tip[0], out[0] - 0.12), out[1], out[2]], [Math.max(tip[0], out[0] - 0.13), (out[1] + tip[1]) / 2, tip[2]], tip], r * 1.8, k.quality);
  k.finish(F.Steel);
  sweep(k, tail, r);
  aim(k, along(tail, 0.03).p, along(tail, 0.03).d, () => vBand(k, r * 1.05));
  const e = along(tail, -0.001);
  aim(k, e.p, e.d, () => k.finish(F.Chrome).turn([[-0.09, r], [-0.08, r * 1.12], [0.01, r * 1.12], [0.01, r * 1.02], [-0.05, r], [-0.05, 0]], "x"));
}

function motoExhaust(k: Kit, tube: Tube): void {
  const r = tube.radius;
  const strands = [tube.points, ...(tube.branches ?? [])];
  strands.forEach((s, i) => {
    if (s.length < 2) return;
    const header = i === 0 || Math.abs(s[s.length - 1]![1] - s[0]![1]) > 0.15;
    const path = smooth(s, r * 3.2, k.quality);
    k.finish(header ? F.Heat : F.Steel);
    const split = i === 0 ? lengthOf(path) * 0.62 : lengthOf(path);
    sweep(k, i === 0 ? cut(path, 0, split) : path, r * 0.86);
    if (i === 0) {
      k.finish(F.Steel);
      sweep(k, cut(path, split, lengthOf(path)), r * 0.92);
      aim(k, along(path, split).p, along(path, split).d, () => sleeve(k, r * 0.9));
    }
    if (header) aim(k, along(path, 0.008).p, along(path, 0.008).d, () => pipeFlange(k, r * 0.92, 2, Math.PI / 2));
  });
}

// A catalytic converter along x, -x the way the gas goes.
function catalyst(k: Kit, part: Part, layout: CarLayout): void {
  if (part.shape === "box") return cleaner(k, part);
  const [L, D] = part.size;
  const R = D / 2;
  const h = L / 2;
  const small = Math.min(R * 0.72, layout.vehicle === "moto" ? 0.022 : 0.03);
  k.finish(F.Steel).turn([[-h, 0], [-h, small], [-h * 0.88, small * 1.02], [-h * 0.55, R * 0.9], [-h * 0.52, R * 0.93], [-h * 0.5, R * 0.93]], "x");
  k.finish(F.Steel).turn([[h * 0.5, R * 0.93], [h * 0.52, R * 0.93], [h * 0.55, R * 0.9], [h * 0.88, small * 1.02], [h, small], [h, 0]], "x");
  // The shell with its pressed beads and the welds to the cones.
  const profile: P2[] = [[-h * 0.52, R * 0.94]];
  for (let i = 0; i < 4; i++) {
    const x = h * (-0.38 + i * 0.2533);
    profile.push([x - h * 0.05, R * 0.94], [x - h * 0.025, R * 0.985], [x + h * 0.025, R * 0.985], [x + h * 0.05, R * 0.94]);
  }
  profile.push([h * 0.52, R * 0.94]);
  k.finish(F.Heat).turn(profile, "x", k.seg(R, 1.3));
  for (const s of [1, -1]) {
    k.with([s * h * 0.52, 0, 0], () => k.finish(F.Steel).torus(R * 0.93, R * 0.028));
    k.with([s * h * 0.87, 0, 0], () => k.finish(F.Steel).torus(small * 1.02, small * 0.07));
  }
  // The heat shield over it, on stand-off tabs.
  const arc = Math.PI * 0.86;
  const shield = (r: number, flip: boolean) => {
    const p: P2[] = [];
    for (let i = 0; i <= 6; i++) {
      const x = -h * 0.62 + (h * 1.24 * i) / 6;
      p.push([x - (i ? h * 0.03 : 0), r], [x, r + (i % 6 ? R * 0.035 : 0)], [x + (i < 6 ? h * 0.03 : 0), r]);
    }
    k.turn(flip ? p.reverse() : p, "x", undefined, arc, -arc / 2);
  };
  k.finish(F.Alu);
  shield(R * 1.035, false);
  k.finish(F.Alu);
  shield(R * 1.02, true);
  if (layout.vehicle === "moto") return;
  for (const s of [1, -1]) for (const q of [1, -1]) k.with([0, 0, 0], () => k.with([s * h * 0.45, R * 1.02, 0], () => k.finish(F.Steel).bolt(0.0036)), [(q * arc) / 2 - q * 0.16, 0, 0]);
  // Two lambda sensors in the cones, their cables to a plug.
  for (const s of [1, -1]) {
    k.with([s * h * 0.72, 0, 0], () => {
      k.with([0, R * 0.55, 0], () => {
        k.finish(F.Steel).cyl(0.012, 0.016, "y");
        k.with([0, 0.012, 0], () => k.turn([[0, 0], [0, 0.0125], [0.008, 0.0125], [0.008, 0]], "y", 6));
        k.with([0, 0.032, 0], () => k.turn([[-0.014, 0], [-0.014, 0.0078], [0.006, 0.0078], [0.009, 0.0062], [0.02, 0.0062], [0.02, 0]], "y"));
        k.with([0, 0.056, 0], () => k.finish(F.Rubber).turn([[-0.006, 0.0062], [0.004, 0.0058], [0.012, 0.0036], [0.012, 0]], "y"));
      });
      k.finish(F.Fabric).tube([[0, R * 0.55 + 0.066, 0], [0, R * 0.55 + 0.085, 0], [-0.02, R * 0.55 + 0.1, -0.02], [-0.075, R * 0.55 + 0.1, -0.02]], 0.0032, 0.014);
      k.with([-0.088, R * 0.55 + 0.1, -0.02], () => {
        k.finish(F.Black).box(0.032, 0.014, 0.018, 0.002);
        k.with([-0.004, 0.0085, 0], () => k.box(0.014, 0.004, 0.008, 0.001));
      });
    }, [1.25, 0, 0]);
  }
}

// The exhaust cleaning of a truck: particle filter and catalysts in one
// box with straps, pipe unions and the dosing unit.
function cleaner(k: Kit, part: Part): void {
  const [x, y, z] = part.size;
  const row = (px: number, g: number) => oval(z / 2 - g, y / 2 - g, 5.5, 56).map((p): Vec3 => [px, p[1], p[0]]);
  const h = x / 2;
  k.finish(F.Steel);
  const beads: Vec3[][] = [];
  for (const t of [-0.55, -0.18, 0.18, 0.55]) beads.push(row(h * (t - 0.05), 0.012), row(h * (t - 0.035), 0.006), row(h * (t + 0.035), 0.006), row(h * (t + 0.05), 0.012));
  skin(k, [row(-h, 0.07), row(-h + 0.012, 0.03), row(-h + 0.03, 0.014), row(-h + 0.031, 0.003), row(-h + 0.045, 0.003), row(-h + 0.046, 0.012), ...beads, row(h - 0.046, 0.012), row(h - 0.045, 0.003), row(h - 0.031, 0.003), row(h - 0.03, 0.014), row(h - 0.012, 0.03), row(h, 0.07)]);
  for (const s of [-0.37, 0.37]) {
    k.finish(F.Iron);
    skin(k, [row(s * x - 0.022, 0.011), row(s * x - 0.022, 0.004), row(s * x + 0.022, 0.004), row(s * x + 0.022, 0.011)]);
    k.with([s * x, y / 2 + 0.004, z * 0.1], () => {
      k.finish(F.Iron).box(0.05, 0.022, 0.05, 0.003);
      k.with([0, 0.01, 0], () => k.finish(F.Steel).bolt(0.009));
    });
    k.with([s * x, 0, z / 2 + 0.012], () => k.finish(F.Iron).box(0.06, y * 0.62, 0.03, 0.004));
  }
  // Filter covers on the ends, their clamps, the sensors and the injector.
  for (const [q, cy, cz] of [[1, -0.24, -0.2], [1, -0.24, 0.22], [-1, 0.2, 0.2], [-1, 0.2, -0.22]] as const) {
    k.with([q * h, cy * y, cz * z], () => {
      k.finish(F.Steel).turn([[-0.02, z * 0.17], [0.012, z * 0.17], [0.018, z * 0.15], [0.02, z * 0.08], [0.02, 0]], "x");
      k.with([0.002, 0, 0], () => vBand(k, z * 0.165));
    }, q > 0 ? [0, 0, 0] : [0, Math.PI, 0]);
  }
  k.with([-x * 0.1, y / 2 - 0.01, -z * 0.2], () => {
    k.finish(F.Alu).cyl(0.032, 0.05, "y");
    k.with([0, 0.045, 0], () => k.finish(F.Black).box(0.05, 0.045, 0.045, 0.006));
    k.with([0.035, 0.045, 0], () => k.finish(F.Black).cyl(0.012, 0.03, "x"));
  });
  for (const t of [0.12, 0.24]) k.with([x * t, y / 2 - 0.012, -z * 0.18], () => sensor(k, 1.3));
}

// A silencer that is a plain can along x: the middle one of a car, the one
// of a motorcycle (-x its open end).
function can(k: Kit, part: Part, moto: boolean): void {
  const [L, D] = part.size;
  const R = D / 2;
  const h = L / 2;
  const row = (x: number, g: number) => oval(R * g, R * g * (moto ? 1 : 0.86), 2, Math.max(32, k.seg(R))).map((p): Vec3 => [x, p[1], p[0]]);
  if (moto) {
    k.finish(F.Steel);
    skin(k, [row(h, 0.3), row(h, 0.42), row(h * 0.82, 0.62), row(h * 0.66, 0.93), row(h * 0.64, 0.93)], [true, false]);
    k.finish(F.Alu);
    skin(k, [row(h * 0.66, 0.96), row(-h * 0.8, 0.96)]);
    for (const x of [h * 0.62, -h * 0.74]) {
      k.finish(F.Steel);
      skin(k, [row(x - 0.008, 0.95), row(x - 0.007, 1), row(x + 0.007, 1), row(x + 0.008, 0.95)]);
      k.round(6, "x", () => k.with([x, R, 0], () => k.finish(F.Steel).cyl(0.0032, 0.004, "y")));
    }
    k.finish(F.Black);
    skin(k, [row(-h * 0.78, 0.97), row(-h * 0.9, 0.95), row(-h * 0.98, 0.8), row(-h, 0.62), row(-h, 0.5), row(-h * 0.86, 0.46)], [false, true]);
    k.with([-h * 0.96, 0, 0], () => k.finish(F.Steel).ring(R * 0.5, R * 0.42, h * 0.16));
    // The strap to the frame.
    k.with([-h * 0.1, 0, 0], () => {
      k.finish(F.Steel).ring(R * 1.0, R * 0.95, 0.02);
      k.with([0, R * 1.18, 0], () => k.plate(band([[0, R * 0.2, 0.011], [0, -R * 0.2, 0.014]], 24), 0.005, "z", 0.001));
      k.with([0, R * 1.18 + R * 0.2, 0.003], () => k.bolt(0.006, "z"));
    });
    return;
  }
  k.finish(F.Steel);
  const rows = [row(-h, 0.5), row(-h * 0.94, 0.56), row(-h * 0.86, 0.9), row(-h * 0.83, 0.95), row(-h * 0.825, 1), row(-h * 0.795, 1), row(-h * 0.79, 0.95)];
  for (const t of [-0.45, 0, 0.45]) rows.push(row(h * (t - 0.05), 0.95), row(h * (t - 0.02), 0.915), row(h * (t + 0.02), 0.915), row(h * (t + 0.05), 0.95));
  rows.push(row(h * 0.79, 0.95), row(h * 0.795, 1), row(h * 0.825, 1), row(h * 0.83, 0.95), row(h * 0.86, 0.9), row(h * 0.94, 0.56), row(h, 0.5));
  skin(k, rows);
  k.with([0, 0, -R * 0.93], () => k.finish(F.Steel).box(L * 0.74, 0.007, 0.004, 0.0015));
}

// The rear silencer across the car: an oval shell from two pressed halves,
// folded to its end plates.
function rearSilencer(k: Kit, part: Part, layout: CarLayout): void {
  const [bx, by, bz] = silencerShape(part);
  const n = k.quality > 0.7 ? 64 : 40;
  const row = (z: number, g: number) => oval(bx - g, by - g, 2.7, n).map((p): Vec3 => [p[0], p[1], z]);
  k.with([silencerShift(layout, part), 0, 0], () => {
    const rows: Vec3[][] = [row(-bz, 0.022), row(-bz + 0.004, 0.012), row(-bz + 0.0045, 0.0005), row(-bz + 0.014, 0.0005), row(-bz + 0.0145, 0.007)];
    for (const t of [-0.62, -0.31, 0, 0.31, 0.62]) rows.push(row(bz * t - 0.02, 0.007), row(bz * t - 0.012, 0.0112), row(bz * t + 0.012, 0.0112), row(bz * t + 0.02, 0.007));
    rows.push(row(bz - 0.0145, 0.007), row(bz - 0.014, 0.0005), row(bz - 0.0045, 0.0005), row(bz - 0.004, 0.012), row(bz, 0.022));
    k.finish(F.Steel);
    skin(k, rows);
    // The folded seam along the back, the pressed oval in each end.
    k.with([-bx + 0.006, 0, 0], () => k.finish(F.Steel).box(0.007, 0.009, bz * 1.9, 0.002));
    for (const s of [1, -1]) k.with([0, 0, s * (bz - 0.0005)], () => k.finish(F.Steel).plate(oval(bx * 0.6, by * 0.55, 2.4, 36), 0.006, "z", 0.0025));
    k.with([bx - 0.004, 0.012, bz * 0.18], () => k.finish(F.Steel).torus(0.03, 0.0035));
    k.with([-bx * 0.2, -by * 0.1, -bz - 0.001], () => k.finish(F.Steel).torus(0.03, 0.0035, "z"));
    // Hangers at both ends.
    for (const s of [1, -1]) k.with([bx * 0.15, by * 0.5, s * (bz - 0.006)], () => {
      k.finish(F.Steel).tube([[0, -0.02, 0], [0, -0.02, s * 0.018], [0, by * 0.5 + 0.02, s * 0.018], [0.03, by * 0.5 + 0.02, s * 0.018]], 0.0045, 0.012);
      k.with([0.018, by * 0.5 + 0.034, s * 0.018], () => {
        k.finish(F.Rubber).plate(band([[0, 0.016, 0.012], [0, -0.014, 0.012]], 24), 0.016, "x", 0.002);
        k.with([0, 0.016, 0], () => k.finish(F.Steel).cyl(0.0062, 0.021, "x"));
      });
    });
  });
}

// --- Shafts and differentials --------------------------------------------------------------

// The single-speed gear between an electric motor and its axle: the layout
// has no part for it, so it comes with the left shaft.
function reduction(k: Kit, layout: CarLayout, x: number, half: number, at: Vec3): void {
  const motor = layout.parts.filter((p) => p.id.startsWith("motor-")).find((p) => Math.abs(p.center[0] - x) < 0.5);
  if (!motor || motor.axis === "x") return;
  const [dx, dy] = [motor.center[0] - x, motor.center[1] - at[1]];
  const gap = Math.hypot(dx, dy);
  if (gap < 0.1) return;
  const R = motor.size[1] / 2;
  const reach = Math.max(0.05, gap - R * 0.7) / gap;
  const o = band([[0, 0, 0.074], [dx * reach, dy * reach, R * 0.72], [dx * reach * 0.5, dy * reach * 0.5 - 0.012, 0.082]], k.quality > 0.7 ? 64 : 36);
  const h = half - 0.004;
  k.with([x, at[1], 0], () => {
    const rows: Station[] = ([[-h, -0.026], [-h + 0.004, -0.014], [-h + 0.014, -0.004], [-h + 0.026, 0], [h - 0.026, 0], [h - 0.014, -0.004], [h - 0.004, -0.014], [h, -0.026]] as P2[]).map(([z, g]) => ({ z, o: grown(o, g) }));
    k.finish(F.Cast);
    casting(k, rows, "z");
    caseFlange(k, o, 0.004, 0.012, 12, 0.0046, "z", 1);
    lengthRibs(k, rows, "z", [0.12, 0.2, 0.28, 0.36, 0.62, 0.7, 0.78, 0.86], -h + 0.026, h - 0.026, 0.004, 0.0035);
    for (const z of [1, -1]) k.with([0, 0, z * h], () => {
      k.finish(F.Cast).ring(0.05, 0.03, 0.012, "z");
      k.finish(F.Rubber).ring(0.0365, 0.02, 0.0135, "z");
      k.round(5, "z", () => rib(k, [[0.047, 0, z * 0.003], [0.06, 0, -z * 0.003]], [[0.3, 0, z], [0.6, 0, z]], 0.004, 0.004), 0.3);
    });
    k.with([0, -0.0745, 0.03], () => k.finish(F.Steel).bolt(0.008), [Math.PI, 0, 0]);
  });
}

function driveShaft(k: Kit, tube: Tube, layout: CarLayout): void {
  const outer = tube.points[tube.points.length - 1]!;
  const side = Math.sign(outer[2]) || 1;
  const o = outputs(layout, outer[0]);
  let inner = side > 0 ? o.left : o.right;
  // The angle drive of a transverse four-wheel drive sits on the right output.
  const ptu = side < 0 && outer[0] > 0 ? angleDrive(layout) : null;
  if (ptu) inner = [inner[0], inner[1], ptu[2] - 0.075];
  if (side > 0 && !o.housed) reduction(k, layout, outer[0], (o.left[2] - o.right[2]) / 2, o.left);
  const total = v(outer).distanceTo(v(inner));
  const s = clamp(total / 0.36, 0.45, 1);
  const across: Vec3 = [0, 0, side];
  // Inner joint on its flange.
  const j0 = 0.058 * s;
  aim(k, inner, across, () => {
    k.finish(F.Steel).turn([[-0.02, 0], [-0.02, 0.021], [0.0, 0.021], [0.0, 0.0455], [0.009, 0.0455], [0.0095, 0.041], [j0 * 0.5, 0.0405], [j0 * 0.86, 0.039], [j0, 0.037], [j0, 0]], "x");
    k.round(6, "x", () => {
      k.with([0.0095, 0.0385, 0], () => k.finish(F.Steel).bolt(0.004, "x"));
      k.with([j0 * 0.55, 0.0375, 0], () => k.finish(F.Steel).box(j0 * 0.7, 0.009, 0.013, 0.003));
    });
  });
  const a = add(inner, across, j0);
  // Outer joint: the bell and the splined stub into the hub.
  const j1 = 0.05 * s;
  aim(k, outer, across, () => {
    k.finish(F.Steel).turn([[-j1, 0], [-j1, 0.038], [-j1 * 0.92, 0.0405], [-j1 * 0.3, 0.0425], [-j1 * 0.05, 0.036], [0, 0.025], [0.0, 0.0165], [0.012, 0.0145], [0.045, 0.0145], [0.047, 0.012], [0.06, 0.012], [0.062, 0.01], [0.062, 0]], "x");
    k.round(18, "x", () => k.with([0.028, 0.0145, 0], () => k.finish(F.Steel).box(0.03, 0.002, 0.0022, 0)));
    // The ring of the speed sensor.
    k.with([-j1 * 0.35, 0, 0], () => k.finish(F.Iron).plate(gear(0.0465, 0.0028, Math.round(40 * Math.max(0.6, k.quality))), 0.008, "x", 0));
  });
  const b = add(outer, across, -j1);
  const d = v(b).sub(v(a));
  const len = d.length();
  const w: Vec3 = [d.x, d.y, d.z];
  const bar = 0.0128;
  const fold = Math.min(0.08, len * 0.36);
  aim(k, a, w, () => {
    boot(k, 0.0375, bar, fold, 5);
    k.with([len, 0, 0], () => boot(k, 0.0385, bar, fold * 0.95, 5), [0, Math.PI, 0]);
    k.with([len / 2, 0, 0], () => k.finish(F.Steel).cyl(bar, len - fold * 1.2, "x"));
    // The long shaft carries a damper.
    if (len > 0.42) k.with([len * 0.52, 0, 0], () => {
      k.finish(F.Rubber).cyl(0.026, 0.07, "x", 0.026, 0.006);
      for (const q of [1, -1]) k.with([q * 0.041, 0, 0], () => k.finish(F.Steel).ring(0.0175, 0.012, 0.007));
    });
  });
}

// Where the prop shaft leaves the angle drive behind a transverse engine.
function angleDrive(layout: CarLayout): Vec3 | null {
  const box = partOf(layout, "gearbox");
  if (!box || box.axis !== "z" || !tubeOf(layout, "prop-shaft")) return null;
  const o = outputs(layout, layout.frontAxle);
  return [o.right[0] - 0.09, o.right[1], o.right[2] - 0.045];
}

// A disc of rubber between two three-armed flanges, along x.
function giubo(k: Kit, r: number): void {
  k.finish(F.Rubber).plate(band(Array.from({ length: 6 }, (_, i): [number, number, number] => [Math.cos((i / 6) * 2 * Math.PI) * r * 0.72, Math.sin((i / 6) * 2 * Math.PI) * r * 0.72, r * 0.3]), 48), r * 0.5, "x", r * 0.05);
  k.round(6, "x", (i) => k.with([(i % 2 ? 1 : -1) * r * 0.26, r * 0.72, 0], () => k.finish(F.Steel).bolt(r * 0.13, "x"), [0, i % 2 ? 0 : Math.PI, 0]));
}

function propShaft(k: Kit, tube: Tube, layout: CarLayout): void {
  const r = tube.radius * 0.92;
  const pts = tube.points.map((p): Vec3 => [...p]);
  const heavy = !!layout.heavy;
  const ptu = heavy ? null : angleDrive(layout);
  if (ptu) {
    // The angle drive: bevel gears in their own case on the gearbox.
    pts[0] = ptu;
    const c: Vec3 = [ptu[0] + 0.09, ptu[1], ptu[2]];
    k.with(c, () => {
      k.finish(F.Cast).turn([[-0.075, 0], [-0.075, 0.042], [-0.05, 0.05], [-0.045, 0.064], [0.012, 0.066], [0.022, 0.058], [0.04, 0.052], [0.045, 0]], "z");
      k.round(10, "z", () => k.with([0.06, 0, -0.046], () => k.finish(F.Steel).bolt(0.0042, "z"), [Math.PI, 0, 0]));
      k.finish(F.Cast).turn([[-0.088, 0], [-0.088, 0.034], [-0.07, 0.037], [-0.055, 0.046], [-0.02, 0.05], [-0.02, 0]], "x");
      k.finish(F.Cast).round(7, "z", () => rib(k, [[0.05, 0, 0.034], [0.066, 0, 0.012], [0.065, 0, -0.04]], [[1, 0, 1], [1, 0, 0.4], [1, 0, 0]], 0.004, 0.004));
    });
  }
  for (let i = 0; i + 1 < pts.length; i++) {
    const [a, b] = [pts[i]!, pts[i + 1]!];
    const d = v(b).sub(v(a));
    const L = d.length();
    if (L < r * 7) continue;
    aim(k, a, [d.x, d.y, d.z], () => {
      const soft = !heavy && i === 0;
      if (soft) k.with([r * 0.5, 0, 0], () => giubo(k, r * 1.75));
      else {
        k.with([r * 0.25, 0, 0], () => k.finish(F.Steel).cyl(r * 1.45, r * 0.45));
        k.round(8, "x", () => k.with([r * 0.45, r * 1.18, 0], () => k.finish(F.Steel).bolt(r * 0.14, "x")));
        k.with([r * 2, 0, 0], () => cross(k, r));
      }
      const from = soft ? r * 1.1 : r * 3.2;
      if (soft) {
        k.with([r * 1.2, 0, 0], () => k.finish(F.Steel).plate(band([0, 1, 2].map((q) => [Math.cos((q * 2 * Math.PI) / 3 + Math.PI / 3) * r * 1.26, Math.sin((q * 2 * Math.PI) / 3 + Math.PI / 3) * r * 1.26, r * 0.42]), 36), r * 0.34, "x", 0.001));
        k.finish(F.Steel).turn([[r * 1.1, 0], [r * 1.1, r * 0.8], [r * 2, r * 0.72], [r * 2.6, r]], "x");
      }
      const seam = (x: number) => k.with([x, 0, 0], () => k.finish(F.Steel).torus(r * 0.99, r * 0.055));
      const pipe = (x0: number, x1: number) => {
        k.finish(F.Iron).turn([[x0, 0], [x0, r * 0.94], [x0 + r * 0.2, r], [x1 - r * 0.2, r], [x1, r * 0.94], [x1, 0]], "x");
        seam(x0 + r * 0.3);
        seam(x1 - r * 0.3);
      };
      const end = L - r * 3.2;
      if (L > 0.95) {
        // In two halves: the centre bearing in its rubber and bracket, a
        // joint behind it.
        const m = L * (heavy ? 0.45 : 0.5);
        pipe(from, m - r * 1.6);
        k.with([m, 0, 0], () => {
          k.finish(F.Steel).turn([[-r * 1.7, 0], [-r * 1.7, r * 0.95], [-r * 1.2, r * 0.6], [r * 0.8, r * 0.6], [r * 0.8, 0]], "x");
          k.finish(F.Steel).ring(r * 1.05, r * 0.6, r * 0.5);
          k.finish(F.Rubber).turn([[-r * 0.32, r * 1.02], [-r * 0.2, r * 1.4], [-r * 0.3, r * 1.72], [r * 0.3, r * 1.72], [r * 0.2, r * 1.4], [r * 0.32, r * 1.02]], "x");
          k.finish(F.Iron).ring(r * 1.86, r * 1.7, r * 0.72);
          const up = Math.min(r * 2.1, 0.09);
          k.with([0, up, 0], () => k.finish(F.Iron).box(r * 0.8, r * 0.22, r * 6, r * 0.06));
          for (const q of [1, -1]) {
            k.with([0, up * 0.62, q * r * 1.75], () => k.finish(F.Iron).box(r * 0.7, up * 0.85, r * 0.2, r * 0.04), [q * -0.35, 0, 0]);
            k.with([0, up - r * 0.12, q * r * 2.6], () => k.finish(F.Steel).bolt(r * 0.2), [Math.PI, 0, 0]);
          }
        });
        k.with([m + r * 2.2, 0, 0], () => cross(k, r));
        pipe(m + r * 3.4, end);
      } else pipe(from, end);
      k.with([L - r * 2, 0, 0], () => cross(k, r));
      k.with([L - r * 0.25, 0, 0], () => k.finish(F.Steel).cyl(r * 1.45, r * 0.45));
      k.round(8, "x", () => k.with([L - r * 0.45, r * 1.18, 0], () => k.finish(F.Steel).bolt(r * 0.14, "x"), [0, Math.PI, 0]));
    });
  }
  // The slim shaft from the transfer case to the front axle.
  const split = heavy ? null : transferOf(layout);
  const front = partOf(layout, "front-diff");
  if (split && front) {
    const b = frontNose(front, split);
    const d = v(b).sub(v(split));
    const L = d.length();
    aim(k, split, [d.x, d.y, d.z], () => {
      k.with([0.004, 0, 0], () => k.finish(F.Steel).cyl(0.034, 0.01));
      k.round(6, "x", () => k.with([0.009, 0.026, 0], () => k.finish(F.Steel).bolt(0.0034, "x")));
      k.with([0.034, 0, 0], () => cross(k, 0.019));
      k.finish(F.Iron).turn([[0.055, 0], [0.055, 0.017], [0.06, 0.018], [L - 0.06, 0.018], [L - 0.055, 0.017], [L - 0.055, 0]], "x");
      k.with([L - 0.034, 0, 0], () => cross(k, 0.019));
      k.with([L - 0.004, 0, 0], () => k.finish(F.Steel).cyl(0.034, 0.01));
    });
  }
}
// The input of the front differential, beside the engine.
const frontNose = (front: Part, split: Vec3): Vec3 => [front.center[0] - 0.13, front.center[1] - 0.005, split[2]];

function differential(k: Kit, part: Part, layout: CarLayout): void {
  const front = part.id === "front-diff";
  const heavy = !!layout.heavy;
  const [X, Y, Z] = part.size;
  const s = Y / 0.22;
  const out = Z / 2;
  k.finish(F.Cast);
  // The case: a drum round the crown wheel, necks to both flanges.
  const R = Y * 0.44;
  const w = heavy ? Z * 0.36 : Z * 0.27;
  const neck = 0.043 * s;
  k.turn([[-out, 0], [-out, neck], [-out + 0.014 * s, neck * 1.02], [-w * 1.15, neck * 1.24], [-w, R * 0.82], [-w * 0.84, R * 0.96], [-w * 0.6, R], [w * 0.6, R], [w * 0.84, R * 0.96], [w, R * 0.82], [w * 1.15, neck * 1.24], [out - 0.014 * s, neck * 1.02], [out, neck], [out, 0]], "z", k.seg(R, 1.2));
  // Cooling ribs round the drum.
  for (const z of [-0.62, -0.31, 0, 0.31, 0.62]) {
    const n = Math.round(22 * Math.max(0.6, k.quality));
    const line = Array.from({ length: n + 1 }, (_, i) => {
      const a = Math.PI * (1.12 + (0.76 * i) / n);
      return [Math.cos(a), Math.sin(a)] as P2;
    });
    k.finish(F.Cast);
    rib(k, line.map(([c, q]): Vec3 => [c * R * 0.995, q * R * 0.995, z * w]), line.map(([c, q]): Vec3 => [c, q, 0]), 0.0075 * s, 0.0045 * s);
  }
  if (!heavy) for (const q of [1, -1]) k.with([0, 0, q * (out + 0.0005)], () => k.finish(F.Rubber).ring(neck * 0.85, neck * 0.5, 0.005, "z"));
  // The neck of the pinion.
  const split = front ? transferOf(layout) : null;
  if (split) {
    const nose = frontNose(part, split).map((q, i) => q - part.center[i]!) as Vec3;
    k.finish(F.Cast);
    skin(k, [0, 1].map((i) => band([[0, 0, 0.056 - i * 0.01], [0, 0.0, 0.05]], 40).map((p): Vec3 => [-0.045 - i * 0.012 + p[0] * 0.75, p[1] * 0.92 + nose[1] * i, 0.03 + i * (nose[2] - 0.012)])));
    k.with([0, nose[1], nose[2]], () => {
      k.finish(F.Cast).turn([[nose[0], 0], [nose[0], 0.03], [nose[0] + 0.022, 0.032], [nose[0] + 0.045, 0.047], [nose[0] + 0.1, 0.047], [nose[0] + 0.108, 0.04], [nose[0] + 0.108, 0]], "x");
      k.with([nose[0] - 0.002, 0, 0], () => k.finish(F.Rubber).ring(0.026, 0.012, 0.006));
    });
  } else {
    const dir = front ? -1 : layout.heavy && part.center[0] > (tubeOf(layout, "prop-shaft")?.points.slice(-1)[0]?.[0] ?? 1e9) ? -1 : 1;
    const tip = X / 2 + (heavy ? 0 : 0.03);
    k.with([0, heavy ? 0.02 : 0, 0], () => {
      k.finish(F.Cast).turn([[0, 0], [0, R * 0.94], [R * 0.72, R * 0.8], [R * 0.95, R * 0.62], [tip - 0.022 * s, neck * 1.0], [tip - 0.004 * s, neck * 0.92], [tip - 0.004 * s, 0]], "x");
      k.with([tip - 0.003 * s, 0, 0], () => k.finish(F.Steel).cyl(neck * 0.9, 0.007 * s));
      k.round(8, "x", () => {
        k.finish(F.Cast);
        rib(k, [[R * 0.8, R * 0.74, 0], [R * 0.95, R * 0.62, 0], [tip - 0.024 * s, neck, 0]], [[0.5, 1, 0], [0.4, 1, 0], [0.4, 1, 0]], 0.006 * s, 0.005 * s);
      }, 0.2);
    }, dir > 0 ? [0, 0, 0] : [0, Math.PI, 0]);
  }
  // The bolted cover at the back with its ribs and plugs.
  k.with([-R * 0.72, 0, 0], () => {
    const o = (g: number) => oval(w * 1.02 + g * s, R * 0.9 + g * s, 3.2, 44);
    const row = (x: number, g: number) => o(g).map((p): Vec3 => [x * s, p[1], p[0]]);
    k.finish(F.Cast);
    skin(k, [row(0.03, 0.0), row(-0.004, 0.0)]);
    k.finish(F.Alu);
    skin(k, [row(-0.0045, 0.004), row(-0.012, 0.004), row(-0.0125, -0.009), row(-0.024, -0.014), row(-0.032, -0.024), row(-0.034, -0.036)]);
    for (const { p } of spread(o(-0.002), 10, 0.5)) k.with([-0.012 * s, p[1], p[0]], () => k.finish(F.Steel).bolt(0.0045 * s, "x"), [0, Math.PI, 0]);
    k.finish(F.Alu).row(5, [0, R * 0.26, 0], () => k.with([-0.034 * s, 0, 0], () => k.box(0.012 * s, 0.0045 * s, w * 1.25, 0.001)));
    k.with([-0.033 * s, R * 0.13, w * 0.42], () => k.finish(F.Steel).bolt(0.0075 * s, "x"), [0, Math.PI, 0]);
  });
  if (heavy) return;
  // Ears for the mounts on top.
  for (const q of [1, -1]) k.with([q * R * 0.35, R * 0.92, 0], () => {
    k.finish(F.Cast).box(0.024, 0.03, 0.05, 0.005);
    k.with([0, 0.012, 0], () => {
      k.finish(F.Cast).ring(0.017, 0.012, 0.052, "z");
      k.finish(F.Rubber).ring(0.0125, 0.006, 0.05, "z");
      k.finish(F.Steel).ring(0.0065, 0.0035, 0.058, "z");
    });
  });
}

// The beam of a truck's front axle, or the housing of a driven rear axle.
function axle(k: Kit, tube: Tube, layout: CarLayout): void {
  const [a, b] = [tube.points[0]!, tube.points[tube.points.length - 1]!];
  const c = mix(a, b, 0.5);
  const half = Math.abs(a[2] - b[2]) / 2;
  const r = tube.radius;
  k.with(c, () => {
    if (tube.id === "front-axle") {
      // A forged I beam, dropped between the wheels.
      const at = (t: number): Vec3 => [0, t > 0.72 ? ((t - 0.72) / 0.28) * r * 0.9 : -r * 0.5, t * half];
      const ts = [-1, -0.93, -0.84, -0.74, -0.68, -0.4, 0, 0.4, 0.68, 0.74, 0.84, 0.93, 1];
      const line = ts.map((t): Vec3 => {
        const p = at(Math.abs(t));
        return [p[0], p[1], t * half];
      });
      const beam = (x: number, y: number, dy: number) => {
        k.finish(F.Iron);
        skin(k, line.map((p) => oval(x, y, 6, 20).map((q): Vec3 => [q[0], p[1] + dy + q[1], p[2]])));
      };
      beam(r * 0.75, r * 0.2, r * 0.7);
      beam(r * 0.75, r * 0.2, -r * 0.7);
      beam(r * 0.24, r * 0.7, 0);
      for (const q of [1, -1]) {
        k.with([0, r * 0.45, q * half], () => {
          k.finish(F.Iron).cyl(r * 0.85, r * 2.6, "y");
          for (const y of [1, -1]) k.with([0, y * r * 1.35, 0], () => k.finish(F.Steel).cyl(r * 0.5, r * 0.3, "y"));
        });
        k.with([0, r * 0.45, q * half * 0.55], () => {
          k.finish(F.Iron).box(r * 2.9, r * 0.35, r * 1.8, r * 0.08);
          for (const x of [1, -1]) for (const z of [1, -1]) k.with([x * r * 1.15, r * 0.17, z * r * 0.6], () => k.finish(F.Steel).bolt(r * 0.16));
        });
        // The arm to the track rod.
        k.finish(F.Iron).tube([[0, -r * 0.2, q * half], [-r * 2.4, -r * 0.7, q * (half - r * 0.6)]], r * 0.34, 0);
      }
      k.finish(F.Steel).tube([[-r * 2.4, -r * 0.8, half - r * 0.6], [-r * 2.4, -r * 0.8, -half + r * 0.6]], r * 0.26, 0);
      for (const q of [1, -1]) k.with([-r * 2.4, -r * 0.8, q * (half - r * 1.8)], () => k.finish(F.Steel).cyl(r * 0.36, r * 1.5, "z"));
      return;
    }
    // The housing swells round the differential.
    const diff = partOf(layout, tube.id.replace("rear-axle", "rear-diff"));
    const dz = diff ? diff.center[2] - c[2] : 0;
    const R = diff ? diff.size[1] * 0.46 : r * 1.1;
    const w = diff ? diff.size[2] * 0.42 : 0.1;
    const n = 28;
    const rows: Vec3[][] = [];
    for (let i = 0; i <= n; i++) {
      const z = -half + (2 * half * i) / n;
      const t = clamp(1 - (Math.abs(z - dz) - w * 0.5) / (w * 1.5), 0, 1);
      const q = t * t * (3 - 2 * t);
      rows.push(oval(r * 0.95 + (R * 0.62 - r * 0.95) * q, r * 0.95 + (R - r * 0.95) * q, 2.6, 40).map((p): Vec3 => [p[0], p[1], z]));
    }
    k.finish(F.Iron);
    skin(k, rows);
    for (const q of [1, -1]) {
      k.with([0, 0, q * (half - 0.012)], () => {
        k.finish(F.Iron).cyl(r * 1.75, 0.022, "z");
        k.round(12, "z", () => k.with([r * 1.45, 0, -q * 0.011], () => k.finish(F.Steel).bolt(0.008, "z"), [q > 0 ? Math.PI : 0, 0, 0]));
      });
      const z = q * half * 0.72;
      if (Math.abs(z - dz) > w * 1.4) k.with([0, r * 0.95, z], () => {
        k.finish(F.Iron).box(0.2, 0.03, 0.11, 0.005);
        for (const x of [1, -1]) {
          k.with([x * 0.07, -r * 0.95, 0], () => k.finish(F.Steel).tube([[0, r + 0.05, 0.044], [0, -r * 1.02, 0.044], [0, -r * 1.02, -0.044], [0, r + 0.05, -0.044]], 0.009, 0.03));
          for (const y of [1, -1]) k.with([x * 0.07, 0.016, y * 0.044], () => k.finish(F.Steel).bolt(0.012));
        }
      });
    }
  });
}

// --- Intake --------------------------------------------------------------------------------

function ductClamped(k: Kit, points: Vec3[], r: number, bend: number, finish: 1 | 2 | 5 | 6, folds: [number, number][]): void {
  // A duct whose rubber ends sit on its neighbours with a clamp each, with
  // folded stretches (shares of the length).
  const path = smooth(points, bend, k.quality);
  const L = lengthOf(path);
  const wall = 0.003 + r * 0.03;
  const hose = Math.min(0.045, L * 0.22);
  k.finish(finish);
  let from = 0;
  for (const [a, b] of [...folds, [1, 1] as [number, number]]) {
    if (a * L > from + 0.004) {
      k.finish(finish);
      sweep(k, cut(path, from, a * L), r);
    }
    if (b > a) {
      k.finish(F.Rubber);
      const piece = cut(path, a * L, b * L);
      const l = lengthOf(piece);
      const n = Math.max(3, Math.round(l / (r * 0.42)));
      const even = Array.from({ length: n * 6 + 1 }, (_, i) => along(piece, (l * i) / (n * 6)).p);
      sweep(k, even, (t) => r * (1.0 + 0.1 * (1 - Math.cos(t * n * Math.PI * 2))));
    }
    from = b * L;
  }
  for (const s of [0, 1]) {
    const piece = s ? cut(path, L - hose, L) : cut(path, 0, hose);
    k.finish(F.Rubber);
    sweep(k, piece, r + wall);
    for (const d of [0.22, 0.78]) {
      const q = along(piece, hose * d);
      aim(k, q.p, q.d, () => hoseClamp(k, r + wall));
    }
  }
}

function intakePipe(k: Kit, tube: Tube, layout: CarLayout): void {
  const r = tube.radius;
  const box = partOf(layout, "airbox");
  const throttle = partOf(layout, "throttle");
  const m = mountOf(layout);
  const f = m ? turboFrame(m) : null;
  const inside = (p: Vec3) => clampInside(layout.hull, p, r + 0.004);
  if (!m || !box) {
    ductClamped(k, tube.points, r, r * 2, 6, []);
    return;
  }
  const c = box.center;
  if (layout.heavy) {
    if (!f) return ductClamped(k, tube.points, r, r * 2, 5, []);
    // Over the engine's shoulder to the compressor; the charge air to the
    // cooler beside the radiator and back to the inlet manifold.
    const nose = f.at([COMPRESSOR.x + 0.03, 0, 0]);
    const tip = f.at([COMPRESSOR.x + 0.12, 0, 0]);
    const top = Math.max(c[1] + 0.05, (partOf(layout, "cylinder-head")?.center[1] ?? 1.4) + 0.08);
    const straight = Math.abs(c[2] - nose[2]) < 0.2;
    ductClamped(k, straight
      ? [c, [c[0], nose[1] + 0.3, nose[2]], [tip[0], nose[1] + 0.25, nose[2]], tip, nose]
      : [c, [c[0], top, c[2]], [c[0], top, nose[2] - 0.02], [tip[0], top, nose[2] - 0.02], tip, nose], r, r * 2.4, 5, [[0.3, 0.42], [0.72, 0.8]]);
    const rad = partOf(layout, "radiator");
    const manifold = partOf(layout, "intake-manifold");
    if (rad && manifold && rad.size[2] > rad.size[0] && rad.center[0] > m.engine.center[0]) {
      const o = compressorOut(f.wide);
      const p = f.at(o.p);
      const w = rad.size[2] / 2 - 0.09;
      const x = rad.center[0] - rad.size[0] / 2;
      const y = rad.center[1] - rad.size[1] * 0.2;
      const q = 0.034;
      ductClamped(k, [add(p, f.way(o.d), -0.02), add(p, f.way(o.d), 0.05), [p[0] + 0.2, p[1] - 0.03, -w], [x - 0.12, y, -w], [x + 0.005, y, -w]], q, q * 2.2, 1, [[0.62, 0.74]]);
      const e: Vec3 = [manifold.center[0] + manifold.size[0] / 2 - 0.01, manifold.center[1], manifold.center[2]];
      ductClamped(k, [[x + 0.005, y, w], [x - 0.12, y, w], [Math.min(x - 0.14, e[0] + 0.16), e[1], e[2]], e], q, q * 2.2, 1, []);
    }
    return;
  }
  if (!throttle) return ductClamped(k, tube.points, r, r * 2, 6, []);
  const ti = m.wide ? 2 : 0;
  // The open end of the throttle body looks away from the manifold.
  const mouth: Vec3 = [...throttle.center];
  const away: Vec3 = [0, 0, 0];
  away[ti] = Math.sign(throttle.center[ti] - m.engine.center[ti]) || 1;
  mouth[ti] += away[ti]! * (throttle.size[0] / 2 - 0.006);
  const bend = r * 2.1;
  // The way round the end of the head on its gearbox side (transverse) or
  // across its front (longitudinal).
  const head = headOn(layout, m.side)!;
  const end = head.center[ti] + away[ti]! * (head.size[ti] / 2);
  if (!f) {
    const lift = Math.max(c[1], mouth[1]);
    if (m.wide) {
      const z = (end + away[2]! * r * 1.7);
      ductClamped(k, [[c[0], c[1], c[2] - Math.sign(c[2]) * box.size[2] * 0.42], [mouth[0], lift, c[2] - Math.sign(c[2]) * (box.size[2] * 0.5 + 0.02)], [mouth[0], mouth[1], Math.abs(z - mouth[2]) > 0.05 ? mouth[2] + away[2]! * 0.06 : z], mouth].map((p, i) => (i === 3 ? p : inside(p as Vec3)) as Vec3), r, bend, 5, [[0.3, 0.55]]);
    } else {
      const x = Math.max(mouth[0] + 0.05, end + r * 1.6);
      ductClamped(k, [[c[0] + box.size[0] * 0.44, c[1], c[2]], [x, c[1], c[2]], [x, mouth[1], c[2] * 0.4], [x, mouth[1], mouth[2]], mouth].map((p, i) => (i === 4 ? p : inside(p as Vec3)) as Vec3), r, bend, 5, [[0.2, 0.36]]);
    }
    return;
  }
  const rr = r * 0.88;
  const nose = f.at([COMPRESSOR.x + 0.03, 0, 0]);
  const tip = f.at([COMPRESSOR.x + 0.085, 0, 0]);
  const o = compressorOut(f.wide);
  const p = f.at(o.p);
  const w = f.way(o.d);
  const cr = r * 0.68;
  if (m.wide) {
    const e = m.side[0];
    const near = Math.sign(tip[2] - nose[2]) || 1;
    const same = Math.sign(c[2]) === near;
    // Out of the air box towards the turbo, down into the compressor.
    const fresh: Vec3[] = same
      ? [[c[0] + e * box.size[0] * 0.44, c[1], c[2]], [nose[0], c[1] - 0.02, c[2] - near * 0.03], [nose[0], nose[1], Math.max(near * tip[2], near * c[2] - 0.07) * near], tip, nose]
      : [[c[0] + e * box.size[0] * 0.44, c[1], c[2]], [nose[0] + e * 0.02, c[1], c[2]], [nose[0] + e * 0.02, c[1], tip[2]], tip, nose];
    ductClamped(k, fresh.map((q, i) => (i > 2 ? q : inside(q as Vec3)) as Vec3), rr, bend, 5, [[0.34, 0.52]]);
    // The charge pipe past the head to the throttle.
    const z = end + away[2]! * (cr + 0.045);
    const charge: Vec3[] = [add(p, w, -0.012), add(p, w, 0.04), [head.center[0] + e * (head.size[0] / 2 + 0.03), mouth[1] - 0.075, z], [mouth[0], mouth[1] - 0.045, z + away[2]! * 0.02], [mouth[0], mouth[1], z + away[2]! * 0.02], mouth];
    ductClamped(k, charge.map((q, i) => (i < 2 || i > 4 ? q : inside(q as Vec3)) as Vec3), cr, cr * 2.2, 1, []);
  } else {
    ductClamped(k, [[clamp(tip[0] + 0.01, c[0] - 0.1, c[0] + 0.1), c[1] - box.size[1] * 0.4, c[2]], [clamp(tip[0] + 0.01, c[0] - 0.1, c[0] + 0.1), nose[1] + 0.045, c[2] * 0.6 + nose[2] * 0.4], tip, nose], rr, bend * 0.8, 6, []);
    const x = Math.max(mouth[0] + 0.045, end + cr + 0.075);
    const y = mouth[1];
    const out = Math.min(p[2] - 0.03, c[2]);
    ductClamped(k, [add(p, w, -0.012), [p[0], p[1], out - 0.02], [x - 0.05, p[1] + 0.01, out - 0.01], [x, y - 0.06, c[2] - 0.02], [x, y, c[2] * 0.55], [x, y, mouth[2]], mouth].map((q, i) => (i === 0 || i === 6 ? q : inside(q as Vec3)) as Vec3), cr, cr * 2.4, 1, []);
  }
}

// --- Motorcycles: chain, belt, sprockets, shaft drive --------------------------------------

function sprocket(k: Kit, part: Part): void {
  const [w, D] = part.size;
  const R = D / 2;
  const belt = w > 0.03;
  const teeth = Math.max(11, Math.round((Math.PI * D) / 0.0159));
  const small = part.id === "sprocket-front";
  if (belt) {
    k.finish(F.Alu).plate(gear(R, 0.004, Math.round((Math.PI * D) / 0.013)), w * 0.8, "z", 0.0005, small ? [] : Array.from({ length: 5 }, (_, i) => oval(R * 0.17, R * 0.17, 2, 16, Math.cos((i / 5) * 2 * Math.PI) * R * 0.62, Math.sin((i / 5) * 2 * Math.PI) * R * 0.62)));
    for (const s of [1, -1]) k.with([0, 0, s * w * 0.44], () => k.finish(F.Alu).ring(R + 0.003, R * 0.86, 0.0025, "z"));
  } else {
    const holes = small ? [] : Array.from({ length: 6 }, (_, i) => oval(R * 0.15, R * 0.15, 2, 18, Math.cos(((i + 0.5) / 6) * 2 * Math.PI) * R * 0.7, Math.sin(((i + 0.5) / 6) * 2 * Math.PI) * R * 0.7));
    k.finish(small ? F.Iron : F.Steel).plate(gear(R, 0.0075, teeth), w * 0.6, "z", 0.0008, holes);
  }
  if (small) {
    k.finish(F.Steel).cyl(R * 0.42, w * 1.3, "z");
    k.with([0, 0, w * 0.6], () => k.finish(F.Steel).bolt(R * 0.3, "z"));
  } else {
    k.finish(F.Alu).cyl(R * 0.42, w * 1.5 + 0.006, "z");
    k.round(6, "z", () => k.with([R * 0.36, 0, w * 0.75 + 0.003], () => k.finish(F.Steel).bolt(0.005, "z")), 0.2);
    k.finish(F.Steel).cyl(R * 0.14, w * 2 + 0.02, "z");
  }
}

function chain(k: Kit, tube: Tube): void {
  const path = tube.points;
  const closed = [...path];
  if (v(path[0]!).distanceTo(v(path[path.length - 1]!)) > 1e-4) closed.push(path[0]!);
  const L = lengthOf(closed);
  if (tube.id === "belt") {
    // A toothed belt: a flat band, the teeth on its inside.
    const n = Math.max(24, Math.round(L / 0.03));
    const rows = Array.from({ length: n + 1 }, (_, i) => along(closed, (L * (i % n)) / n));
    const c = rows.slice(0, n).reduce((s, q) => add(s, q.p, 1 / n), [0, 0, 0] as Vec3);
    k.finish(F.Rubber);
    const out = rows.map(({ p, d }): Vec3 => {
      const o: Vec3 = [d[1], -d[0], 0];
      return (p[0] - c[0]) * o[0] + (p[1] - c[1]) * o[1] < 0 ? [-o[0], -o[1], 0] : o;
    });
    rib(k, rows.map((q, i) => add(q.p, out[i]!, 0.0)), out, 0.0035, 0.028);
    rib(k, rows.map((q, i) => add(q.p, out[i]!, 0.0)), out.map((o): Vec3 => [-o[0], -o[1], 0]), 0.001, 0.028);
    const teeth = Math.round(L / 0.013);
    for (let i = 0; i < teeth; i++) {
      const { p, d } = along(closed, (L * i) / teeth);
      aim(k, p, d, () => k.box(0.006, 0.007, 0.024, 0));
    }
    return;
  }
  const n = Math.round(L / 0.0159 / 2) * 2;
  const step = L / n;
  const joints = Array.from({ length: n }, (_, i) => along(closed, step * i).p);
  joints.forEach((p, i) => {
    const q = joints[(i + 1) % n]!;
    const d: Vec3 = add(q, p, -1);
    const outer = i % 2 === 0;
    const l = Math.hypot(...d);
    aim(k, mix(p, q, 0.5), d, () => {
      for (const s of [1, -1]) k.with([0, 0, s * (outer ? 0.0072 : 0.0054)], () => {
        k.finish(outer ? F.Brass : F.Steel).plate(band([[l / 2, 0, 0.0062], [-l / 2, 0, 0.0062], [0, 0, 0.0046]], k.quality > 0.7 ? 12 : 8), 0.0016, "z", 0);
      });
    });
    k.with(p, () => {
      k.finish(F.Steel).turn([[-0.0047, 0.0048], [0.0047, 0.0048]], "z", 8);
      k.turn([[-0.009, 0], [-0.009, 0.0024], [0.009, 0.0024], [0.009, 0]], "z", 6);
    });
  });
}

function finalDriveMoto(k: Kit, part: Part): void {
  const [x, y, z] = part.size;
  const R = Math.min(x, y) / 2;
  k.finish(F.Cast).turn([[-z / 2, 0], [-z / 2, R * 0.72], [-z * 0.36, R * 0.92], [-z * 0.1, R], [z * 0.14, R], [z * 0.32, R * 0.9], [z * 0.42, R * 0.7], [z * 0.5, R * 0.5], [z * 0.5, 0]], "z");
  k.round(10, "z", () => {
    k.with([R * 0.8, 0, z * 0.36], () => k.finish(F.Steel).bolt(0.0042, "z"));
    k.finish(F.Cast);
    rib(k, [[R * 0.99, 0, -z * 0.2], [R, 0, z * 0.1]], [[1, 0, 0], [1, 0, 0]], 0.004, 0.004);
  });
  k.with([0, 0, z * 0.5], () => k.finish(F.Alu).turn([[-0.002, R * 0.4], [0.004, R * 0.36], [0.004, 0]], "z"));
  k.finish(F.Cast).turn([[0, 0], [0, R * 0.7], [R * 0.9, R * 0.62], [R * 1.25, R * 0.45], [R * 1.25, 0]], "x");
}

// --- The entries ------------------------------------------------------------------------------

// Builds a part round the origin (its centre), within its size. False for a
// part this file does not know.
export function buildDriveline(k: Kit, part: Part, layout: CarLayout): boolean {
  const id = part.id;
  if (id === "gearbox") {
    if (layout.vehicle === "moto") gearboxMoto(k, part, layout);
    else if (!partOf(layout, "engine")) return false;
    else if (part.axis === "x") gearboxAlong(k, part, layout, false);
    else if (finalDrive(layout, part).inline) gearboxAlong(k, part, layout, true);
    else gearboxAcross(k, part, layout);
    return true;
  }
  if (id === "turbo") {
    const m = mountOf(layout);
    if (!m) return false;
    turbo(k, m);
    return true;
  }
  if (id === "catalyst") return catalyst(k, part, layout), true;
  if (id === "middle-silencer") return can(k, part, false), true;
  if (id === "silencer" || id === "silencer-2") return can(k, part, true), true;
  if (id === "rear-silencer") return rearSilencer(k, part, layout), true;
  if (id === "front-diff" || /^rear-diff(-\d+)?$/.test(id)) return differential(k, part, layout), true;
  if (id === "sprocket-front" || id === "sprocket-rear") return sprocket(k, part), true;
  if (id === "final-drive") return finalDriveMoto(k, part), true;
  if (id === "shaft") {
    const [L, D] = part.size;
    const r = D / 2;
    k.finish(F.Cast).turn([[-L / 2, r * 0.9], [-L * 0.42, r], [L * 0.3, r * 0.92], [L * 0.32, r * 0.92]], "x");
    k.with([L * 0.31, 0, 0], () => boot(k, r * 0.95, r * 0.62, L * 0.19, 4));
    return true;
  }
  return false;
}

// Builds a pipe or cable at its place in the car.
export function buildDrivelineTube(k: Kit, tube: Tube, layout: CarLayout): boolean {
  const id = tube.id;
  if (id === "exhaust") {
    const m = mountOf(layout);
    if (layout.vehicle === "moto") motoExhaust(k, tube);
    else if (!m) return false;
    else if (layout.heavy) truckExhaust(k, tube, layout, m);
    else carExhaust(k, tube, layout, m);
    return true;
  }
  if (id === "intake-pipe") return intakePipe(k, tube, layout), true;
  if (/^shaft-(front|rear)-/.test(id)) return driveShaft(k, tube, layout), true;
  if (id === "prop-shaft") return propShaft(k, tube, layout), true;
  if (id === "chain" || id === "belt") return chain(k, tube), true;
  if (id === "front-axle" || /^rear-axle-/.test(id)) return axle(k, tube, layout), true;
  return false;
}

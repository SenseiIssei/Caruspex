// The engine by its layout: in line, V, flat or electric, for cars, trucks
// and motorcycles.
// Own work from general knowledge of how such parts are built; no drawing,
// scan or model of a maker went into it.
//
// A car's or truck's engine is built in a frame of its own, whichever way it
// stands in the vehicle: x along the crankshaft towards the free end (belt
// drive), y up, z towards the intake side. engineOf() reads that frame, the
// cylinders and the banks off the parts of the layout, so the block, the
// head, the coils and the manifold agree about where a cylinder is.
import * as THREE from "three";
import { crossways, cylindersAlong, type CarLayout, type Part, type Tube, type Vec3 } from "../layout";
import { belt, circle, F, gear, type Axis, type Finish, type Kit, type P2 } from "./kit";

// Builds a part round the origin (its centre), within its size. False for a
// part this file does not know.
export function buildEngine(k: Kit, part: Part, layout: CarLayout): boolean {
  const id = part.id;
  const is = (name: string) => id === name || id.startsWith(`${name}-`);
  if (is("motor")) return driveMotor(k, part), true;
  if (is("inverter")) return inverter(k, part, layout), true;
  if (layout.vehicle === "moto") return motoPart(k, part, layout);
  const e = engineOf(layout);
  if (!e) return false;
  const at = (build: () => void) => stand(k, e, build);
  if (id === "engine") at(() => block(k, e, layout));
  else if (is("cylinder-head")) at(() => head(k, e, part));
  else if (is("coil")) at(() => inWell(k, e, part, layout));
  else if (is("intake-manifold")) at(() => intakeManifold(k, e, part, layout));
  else if (is("fuel-rail")) at(() => fuelRail(k, e, part, layout));
  else if (is("throttle")) at(() => throttle(k, e, part, layout));
  else if (id === "airbox") airbox(k, part, layout);
  else if (id === "alternator") at(() => alternator(k, e, part));
  else if (id === "starter") at(() => starter(k, e, part));
  else return false;
  return true;
}

// Builds a pipe or cable at its place in the car. The engine has none of its
// own: hoses, pipes and the harness belong to the other files.
export function buildEngineTube(k: Kit, tube: Tube, layout: CarLayout): boolean {
  void k;
  void tube;
  void layout;
  return false;
}

// --- The frame of the engine ----------------------------------------------------

interface Bank {
  // Lean from the vertical about the crankshaft (0 in line, 1.57 flat).
  lean: number;
  // From the crankshaft to the face the head sits on.
  deck: number;
  // Half the width of that face.
  half: number;
  // The cylinders along the crankshaft.
  xs: number[];
}

interface Engine {
  at: Vec3;
  // Length along the crankshaft, height, width.
  A: number;
  H: number;
  B: number;
  axis: "x" | "z";
  free: number;
  intake: number;
  heavy: boolean;
  // Cooled by a fan: finned cylinders, no water.
  air: boolean;
  banks: Bank[];
  // Height of the crankshaft, and where along it the belt runs.
  crank: number;
  belt: number;
  // Scale of the small things (bolts, ribs, plugs): 1 for a car.
  s: number;
}

function engineOf(layout: CarLayout): Engine | null {
  const part = layout.parts.find((p) => p.id === "engine");
  if (!part) return null;
  const heavy = layout.heavy !== null;
  const axis = crossways(part) ? "z" : "x";
  const along = axis === "x" ? 0 : 2;
  const cross = axis === "x" ? 2 : 0;
  const find = (id: string) => layout.parts.find((p) => p.id === id);
  const off = (id: string, i: number) => (find(id)?.center[i] ?? part.center[i]!) - part.center[i]!;
  // The gearbox tells the ends apart, or the alternator when the gearbox
  // lies beside the engine.
  const gearbox = off("gearbox", along);
  const free = Math.abs(gearbox) > 0.1 ? -Math.sign(gearbox) : Math.sign(off("alternator", along)) || 1;
  const e: Engine = {
    at: part.center,
    A: part.size[along]!,
    H: part.size[1],
    B: part.size[cross]!,
    axis,
    free,
    intake: Math.sign(off("intake-manifold", cross)) || 1,
    heavy,
    air: part.engine?.air ?? false,
    banks: [],
    crank: -part.size[1] * 0.25,
    belt: part.size[along]! / 2 - 0.012,
    s: Math.max(0.6, Math.min(1.6, part.size[1] / 0.42)),
  };
  // The belt runs through the pulley of the alternator, which sits on the
  // end of the alternator nearer to the free end of the block.
  const alt = find("alternator");
  if (alt) {
    const x = local(e, alt.center)[0];
    const ends = [x - alt.size[0] / 2 + 0.011, x + alt.size[0] / 2 - 0.011];
    const near = Math.abs(ends[0]! - e.belt) < Math.abs(ends[1]! - e.belt) ? ends[0]! : ends[1]!;
    e.belt = Math.max(e.A / 2 - 0.04, Math.min(e.A / 2 + 0.004, near));
  }
  const heads = layout.parts.filter((p) => p.id === "cylinder-head" || p.id.startsWith("cylinder-head-"));
  const coils = layout.parts.filter((p) => p.id.startsWith("coil-")).map((p) => local(e, p.center));
  for (const h of heads) {
    const c = local(e, h.center);
    const a = Math.atan2(c[2], c[1] - e.crank);
    const lean = Math.abs(a) < 0.12 ? 0 : a;
    const mine = coils.filter((q) => heads.length < 2 || Math.abs(Math.atan2(q[2], q[1] - e.crank) - a) < 0.35);
    e.banks.push({
      lean,
      deck: Math.hypot(c[2] * (lean ? 1 : 0), c[1] - e.crank) - h.size[1] / 2,
      half: h.size[cross]! / 2,
      xs: mine.map((q) => q[0]).sort((p, q) => p - q),
    });
  }
  if (e.banks.length === 0) e.banks.push({ lean: 0, deck: e.H / 2 - e.crank, half: e.B * 0.4, xs: [] });
  // Without coils on the heads the kind of engine tells the cylinders.
  if (part.engine && coils.length === 0) heads.forEach((h, i) => {
    e.banks[i]!.xs = cylindersAlong(layout, h).map((x) => (x - part.center[along]!) * free).sort((p, q) => p - q);
  });
  for (const b of e.banks) if (b.xs.length === 0) b.xs = [-1.5, -0.5, 0.5, 1.5].map((q) => q * e.A * 0.2);
  return e;
}

// A point of the car in the frame of the engine.
function local(e: Engine, p: Vec3): Vec3 {
  const d: Vec3 = [p[0] - e.at[0], p[1] - e.at[1], p[2] - e.at[2]];
  return e.axis === "x" ? [d[0] * e.free, d[1], d[2] * e.intake] : [d[2] * e.free, d[1], d[0] * e.intake];
}

function stand(k: Kit, e: Engine, build: () => void): void {
  k.with([0, 0, 0], build, e.axis === "x" ? [0, 0, 0] : [0, Math.PI / 2, 0], [e.axis === "x" ? e.free : -e.free, 1, e.intake]);
}

// Size of a box part in the engine's frame.
function sizeIn(e: Engine, part: Part): Vec3 {
  return e.axis === "x" ? part.size : [part.size[2], part.size[1], part.size[0]];
}

function bankOf(e: Engine, part: Part): Bank {
  const c = local(e, part.center);
  const a = Math.atan2(c[2], c[1] - e.crank);
  return e.banks.reduce((p, q) => (Math.abs(q.lean - a) < Math.abs(p.lean - a) ? q : p));
}

function leanOf(e: Engine, part: Part): number {
  return bankOf(e, part).lean;
}

// --- Forms the kit does not have ---------------------------------------------------

// A closed mesh from points and triangles: turned outwards, with soft
// normals where faces meet at less than `angle` and crisp edges elsewhere.
// Large faces count more, so that flat walls stay flat beside a fillet.
function solid(k: Kit, pos: number[], idx: number[], angle = 0.6): void {
  const n = idx.length / 3;
  const face = new Float64Array(idx.length);
  const unit = new Float64Array(idx.length);
  const at: number[][] = Array.from({ length: pos.length / 3 }, () => []);
  let volume = 0;
  for (let f = 0; f < n; f++) {
    const [a, b, c] = [idx[f * 3]! * 3, idx[f * 3 + 1]! * 3, idx[f * 3 + 2]! * 3];
    const [ax, ay, az] = [pos[a]!, pos[a + 1]!, pos[a + 2]!];
    const [ux, uy, uz] = [pos[b]! - ax, pos[b + 1]! - ay, pos[b + 2]! - az];
    const [vx, vy, vz] = [pos[c]! - ax, pos[c + 1]! - ay, pos[c + 2]! - az];
    const q = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    const l = Math.hypot(q[0]!, q[1]!, q[2]!);
    volume += ax * q[0]! + ay * q[1]! + az * q[2]!;
    for (let i = 0; i < 3; i++) {
      face[f * 3 + i] = q[i]!;
      unit[f * 3 + i] = l > 1e-14 ? q[i]! / l : 0;
      if (l > 1e-14) at[idx[f * 3 + i]!]!.push(f);
    }
  }
  const side = volume < 0 ? -1 : 1;
  const limit = Math.cos(angle);
  const outPos: number[] = [];
  const outNor: number[] = [];
  const outIdx: number[] = [];
  const made: number[][] = at.map(() => []);
  for (let f = 0; f < n; f++) {
    const o = f * 3;
    if (unit[o] === 0 && unit[o + 1] === 0 && unit[o + 2] === 0) continue;
    const corner: number[] = [];
    for (let i = 0; i < 3; i++) {
      const v = idx[o + i]!;
      let [x, y, z] = [0, 0, 0];
      for (const g of at[v]!) {
        const q = g * 3;
        if (unit[o]! * unit[q]! + unit[o + 1]! * unit[q + 1]! + unit[o + 2]! * unit[q + 2]! < limit) continue;
        x += face[q]!;
        y += face[q + 1]!;
        z += face[q + 2]!;
      }
      const l = (Math.hypot(x, y, z) || 1) * side;
      const nor = [x / l, y / l, z / l];
      const w = made[v]!.find((q) => outNor[q * 3]! * nor[0]! + outNor[q * 3 + 1]! * nor[1]! + outNor[q * 3 + 2]! * nor[2]! > 0.9997) ?? outPos.length / 3;
      if (w * 3 === outPos.length) {
        made[v]!.push(w);
        outPos.push(pos[v * 3]!, pos[v * 3 + 1]!, pos[v * 3 + 2]!);
        outNor.push(...nor);
      }
      corner.push(w);
    }
    if (side > 0) outIdx.push(corner[0]!, corner[1]!, corner[2]!);
    else outIdx.push(corner[0]!, corner[2]!, corner[1]!);
  }
  k.mesh(outPos, outNor, outIdx);
}

const lift = (axis: Axis, a: number, p: P2): Vec3 => (axis === "x" ? [a, p[1], p[0]] : axis === "y" ? [p[0], a, p[1]] : [p[0], p[1], a]);

// Closed rings of the same number of points joined to a body, its ends shut.
function skin(k: Kit, rings: Vec3[][], first: P2[], last: P2[], angle: number): void {
  const n = first.length;
  const pos = rings.flat(2);
  const idx: number[] = [];
  for (let r = 0; r + 1 < rings.length; r++) {
    for (let i = 0; i < n; i++) {
      const [a, b] = [r * n + i, r * n + ((i + 1) % n)];
      idx.push(a, b, b + n, a, b + n, a + n);
    }
  }
  const cap = (outline: P2[], base: number, out: boolean) => {
    const flat = outline.map((p) => new THREE.Vector2(...p));
    // The triangulation keeps the sense of the outline or turns it round.
    const area = THREE.ShapeUtils.area(flat);
    for (const t of THREE.ShapeUtils.triangulateShape(flat, [])) {
      const [a, b, c] = t as [number, number, number];
      const s = (flat[b]!.x - flat[a]!.x) * (flat[c]!.y - flat[a]!.y) - (flat[b]!.y - flat[a]!.y) * (flat[c]!.x - flat[a]!.x);
      const same = s > 0 === area > 0;
      if (same === out) idx.push(base + a, base + b, base + c);
      else idx.push(base + a, base + c, base + b);
    }
  };
  cap(first, 0, false);
  cap(last, (rings.length - 1) * n, true);
  solid(k, pos, idx, angle);
}

// A body through cross-sections [place on the axis, outline], the outlines
// as for Kit.plate and all with the same number of points.
function loft(k: Kit, axis: Axis, sections: [number, P2[]][], angle = 0.6): void {
  skin(k, sections.map(([a, pts]) => pts.map((p) => lift(axis, a, p))), sections[0]![1], sections[sections.length - 1]![1], angle);
}

// A casting between two places on an axis, its rims rounded.
function cast(k: Kit, axis: Axis, from: number, to: number, outline: P2[], round = 0.005): void {
  const r = Math.min(round, (to - from) * 0.45);
  const ring = (d: number): P2[] => inset(outline, d);
  loft(k, axis, [[from, ring(r)], [from + r * 0.3, ring(r * 0.3)], [from + r, outline], [to - r, outline], [to - r * 0.3, ring(r * 0.3)], [to, ring(r)]], 0.9);
}

// A profile swept along a path; the profile is (across, out): `side` is the
// direction across, out is square to it and to the path.
function sweep(k: Kit, path: Vec3[], profile: P2[], side: Vec3, scale?: (t: number) => P2): void {
  const u = new THREE.Vector3(...side).normalize();
  const rings = path.map((p, i): Vec3[] => {
    const a = path[Math.max(0, i - 1)]!;
    const b = path[Math.min(path.length - 1, i + 1)]!;
    const t = new THREE.Vector3(b[0] - a[0], b[1] - a[1], b[2] - a[2]).normalize();
    const o = new THREE.Vector3().crossVectors(t, u).normalize();
    const s = scale?.(i / (path.length - 1)) ?? [1, 1];
    return profile.map((q): Vec3 => {
      const [c, d] = [q[0] * s[0], q[1] * s[1]];
      return [p[0] + u.x * c + o.x * d, p[1] + u.y * c + o.y * d, p[2] + u.z * c + o.z * d];
    });
  });
  skin(k, rings, profile, profile, 0.7);
}

// The corners of a path rounded with radius r.
function bend(points: Vec3[], r: number, n = 5): Vec3[] {
  const out: Vec3[] = [points[0]!];
  for (let i = 1; i + 1 < points.length; i++) {
    const p = new THREE.Vector3(...points[i]!);
    const a = new THREE.Vector3(...points[i - 1]!).sub(p);
    const b = new THREE.Vector3(...points[i + 1]!).sub(p);
    const cut = Math.min(r, a.length() * 0.48, b.length() * 0.48);
    a.setLength(cut).add(p);
    b.setLength(cut).add(p);
    for (let j = 0; j <= n; j++) {
      const t = j / n;
      const q = a.clone().multiplyScalar((1 - t) * (1 - t)).addScaledVector(p, 2 * t * (1 - t)).addScaledVector(b, t * t);
      out.push([q.x, q.y, q.z]);
    }
  }
  out.push(points[points.length - 1]!);
  return out;
}

// The corners of an outline rounded with radius r (one, or one per corner).
function fillet(points: P2[], r: number | number[], n = 4): P2[] {
  const out: P2[] = [];
  points.forEach((p, i) => {
    const a = points[(i + points.length - 1) % points.length]!;
    const b = points[(i + 1) % points.length]!;
    const la = Math.hypot(a[0] - p[0], a[1] - p[1]);
    const lb = Math.hypot(b[0] - p[0], b[1] - p[1]);
    const cut = Math.min(typeof r === "number" ? r : r[i]!, la * 0.49, lb * 0.49);
    const s: P2 = [p[0] + ((a[0] - p[0]) / la) * cut, p[1] + ((a[1] - p[1]) / la) * cut];
    const e: P2 = [p[0] + ((b[0] - p[0]) / lb) * cut, p[1] + ((b[1] - p[1]) / lb) * cut];
    for (let j = 0; j <= n; j++) {
      const t = j / n;
      out.push([(1 - t) * (1 - t) * s[0] + 2 * t * (1 - t) * p[0] + t * t * e[0], (1 - t) * (1 - t) * s[1] + 2 * t * (1 - t) * p[1] + t * t * e[1]]);
    }
  });
  return out;
}

function rect(w: number, h: number, r: number, cx = 0, cy = 0, n = 4): P2[] {
  return fillet([[cx + w / 2, cy - h / 2], [cx + w / 2, cy + h / 2], [cx - w / 2, cy + h / 2], [cx - w / 2, cy - h / 2]], r, n);
}

// An outline moved inwards by d (outwards when negative).
function inset(points: P2[], d: number): P2[] {
  let area = 0;
  points.forEach((p, i) => {
    const q = points[(i + 1) % points.length]!;
    area += p[0] * q[1] - q[0] * p[1];
  });
  const s = area > 0 ? d : -d;
  return points.map((p, i): P2 => {
    const a = points[(i + points.length - 1) % points.length]!;
    const b = points[(i + 1) % points.length]!;
    const la = Math.hypot(p[0] - a[0], p[1] - a[1]) || 1;
    const lb = Math.hypot(b[0] - p[0], b[1] - p[1]) || 1;
    const n: P2 = [-(p[1] - a[1]) / la - (b[1] - p[1]) / lb, (p[0] - a[0]) / la + (b[0] - p[0]) / lb];
    const l = Math.hypot(...n) || 1;
    const miter = Math.min(1.6, 2 / Math.max(0.4, l));
    return [p[0] + (n[0] / l) * s * miter, p[1] + (n[1] / l) * s * miter];
  });
}

// The plain profile of a strip, for sweep().
const strip = (w: number, h: number): P2[] => [[w / 2, -h / 2], [w / 2, h / 2], [-w / 2, h / 2], [-w / 2, -h / 2]];

// n points spaced evenly round an outline.
function spaced(points: P2[], n: number, start = 0): P2[] {
  const at: number[] = [0];
  points.forEach((p, i) => {
    const q = points[(i + 1) % points.length]!;
    at.push(at[i]! + Math.hypot(q[0] - p[0], q[1] - p[1]));
  });
  const total = at[points.length]!;
  return Array.from({ length: n }, (_, j): P2 => {
    const d = (((j + start) / n) * total) % total;
    let i = 0;
    while (i + 1 < points.length && at[i + 1]! < d) i++;
    const p = points[i]!;
    const q = points[(i + 1) % points.length]!;
    const t = (d - at[i]!) / (at[i + 1]! - at[i]! || 1);
    return [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
  });
}

// The smallest convex outline round points.
function hull(points: P2[]): P2[] {
  const p = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const half = (list: P2[]) => {
    const out: P2[] = [];
    for (const q of list) {
      while (out.length > 1) {
        const [a, b] = [out[out.length - 2]!, out[out.length - 1]!];
        if ((b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) > 1e-9) break;
        out.pop();
      }
      out.push(q);
    }
    return out.slice(0, -1);
  };
  return [...half(p), ...half(p.reverse())];
}

// Builds with x along `dir` and y as near to `up` as it goes.
function aim(k: Kit, at: Vec3, dir: Vec3, build: () => void, up: Vec3 = [0, 1, 0]): void {
  const x = new THREE.Vector3(...dir).normalize();
  const u = new THREE.Vector3(...up);
  if (Math.abs(x.dot(u)) > 0.98 * u.length()) u.set(x.y, x.z, x.x);
  const z = new THREE.Vector3().crossVectors(x, u).normalize();
  const y = new THREE.Vector3().crossVectors(z, x);
  const r = new THREE.Euler().setFromRotationMatrix(new THREE.Matrix4().makeBasis(x, y, z));
  k.with(at, build, [r.x, r.y, r.z]);
}

// --- Small things found all over an engine -------------------------------------------

function bolts(k: Kit, at: Vec3[], dir: Vec3, size: number, finish: Finish = F.Steel): void {
  for (const p of at) aim(k, p, dir, () => k.finish(finish).bolt(size, "x"));
}

// A wiring plug sticking out along +x from its socket at the origin, with
// its lock and the start of the cable.
function plug(k: Kit, s = 1, cable = true, lock: Finish = F.Light): void {
  k.finish(F.Black).with([0.007 * s, 0, 0], () => k.box(0.014 * s, 0.017 * s, 0.024 * s, 0.002 * s));
  k.with([0.022 * s, 0, 0], () => k.box(0.02 * s, 0.014 * s, 0.021 * s, 0.003 * s));
  k.finish(lock).with([0.02 * s, 0.0085 * s, 0], () => k.box(0.013 * s, 0.004 * s, 0.009 * s, 0.001 * s));
  if (cable) k.finish(F.Rubber).tube([[0.03 * s, 0, 0], [0.043 * s, 0, 0], [0.05 * s, -0.016 * s, 0]], 0.0042 * s, 0.01 * s);
}

// A pipe end for a hose along +x, with its bead.
function neck(k: Kit, r: number, length: number, finish: Finish = F.Cast): void {
  const b = r * 0.12;
  k.finish(finish).turn([[0, 0], [0, r * 1.18], [length * 0.12, r * 1.18], [length * 0.2, r], [length * 0.7, r], [length * 0.78, r + b], [length * 0.88, r + b], [length, r * 0.92], [length, r * 0.78], [length * 0.4, r * 0.78], [length * 0.4, 0]], "x");
}

// A worm-drive clamp round a hose along the axis x.
function clamp(k: Kit, r: number, width = 0.009): void {
  k.finish(F.Steel).ring(r + 0.0014, r - 0.001, width, "x", 0.0003);
  k.with([0, r + 0.004, 0], () => {
    k.box(width * 1.15, 0.007, 0.018, 0.0015);
    k.with([0, 0.001, 0.013], () => k.cyl(0.0035, 0.009, "z"));
  });
}

// A hexagon sensor screwed in along -x, its plug along +x.
function sensor(k: Kit, s = 1): void {
  k.finish(F.Brass).turn([[-0.004 * s, 0], [-0.004 * s, 0.012 * s], [0.007 * s, 0.012 * s], [0.007 * s, 0]], "x", 6);
  k.finish(F.Black).with([0.013 * s, 0, 0], () => k.cyl(0.0085 * s, 0.014 * s, "x"));
  k.with([0.016 * s, 0, 0], () => plug(k, s * 0.8));
}

// A pressed core plug in its boss, facing +x.
function corePlug(k: Kit, r: number): void {
  k.finish(F.Cast).turn([[-0.008, r * 1.3], [0.0025, r * 1.24], [0.004, r * 1.14], [0.004, r]], "x");
  k.finish(F.Steel).turn([[-0.002, 0], [-0.002, r * 0.72], [0.0036, r * 0.88], [0.0036, r * 1.01], [-0.008, r * 1.01]], "x");
}

// A raised bar lying along x on a surface below it, its edges broken.
function bar(k: Kit, x: number, y: number, z: number): void {
  rib(k, [-x / 2, 0, 0], [x / 2, 0, 0], [0, 1, 0], z, y / 2);
}

// The mouth of a threaded or coolant hole, facing +y.
function dot(k: Kit, r: number): void {
  k.turn([[-0.001, r], [0.0003, r], [0.0003, 0]], "y", 10);
}

// A strip standing on a surface from a to b, `out` away from the surface.
function rib(k: Kit, a: Vec3, b: Vec3, out: Vec3, width: number, height: number): void {
  const d: Vec3 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
  const l = Math.hypot(...d) / 2;
  const [w, c] = [width / 2, Math.min(width, height) * 0.3];
  // Drawn in towards its back, the edges broken.
  const profile: P2[] = [[w, -height], [w * 0.86, height - c], [w * 0.86 - c, height], [c - w * 0.86, height], [-w * 0.86, height - c], [-w, -height]];
  aim(k, [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2], d, () => loft(k, "x", [[-l, profile], [l, profile]], 0.3), out);
}

// --- The block -----------------------------------------------------------------------

// Cylinders lying to both sides: the sides of the block are the decks.
function isFlat(e: Engine): boolean {
  return e.banks.length > 1 && e.banks.every((b) => Math.abs(b.lean) > 1.2);
}

function block(k: Kit, e: Engine, layout: CarLayout): void {
  if (e.air) return airBlock(k, e, layout);
  const { A, B, s } = e;
  const yc = e.crank;
  const metal: Finish = e.heavy ? F.Iron : F.Cast;
  const hb = B * 0.475;
  const rear = -A / 2 + 0.013 * s;
  const front = e.belt - 0.034 * s;
  const mid = (rear + front) / 2;
  const one = e.banks.length === 1;
  const D = Math.max(...e.banks.map((b) => b.deck));
  const wd = Math.max(...e.banks.map((b) => b.half));
  const flat = isFlat(e);

  // The banks: the water jacket swells round every cylinder.
  for (const b of e.banks) {
    k.finish(metal).with([0, yc, 0], () => bankBody(k, b, rear, front, hb, s, metal), [b.lean, 0, 0]);
  }
  // The crankcase, wide at the pan and drawn in below the cylinders.
  const top = one ? 0.42 : 0.5;
  const neckW = one ? wd * 0.84 : hb * 0.6;
  const side: P2[] = [[hb * 0.965, yc], [hb, yc + D * 0.05], [hb * 0.985, yc + D * 0.18], [hb * 0.9, yc + D * 0.27], [neckW, yc + D * top]];
  const caseLine = fillet([...side, ...[...side].reverse().map(([z, y]): P2 => [-z, y])], [0.002, 0.02 * s, 0.03 * s, 0.03 * s, 0.01, 0.01, 0.03 * s, 0.03 * s, 0.02 * s, 0.002]);
  k.finish(metal);
  cast(k, "x", rear, front, caseLine, 0.004);
  // Its webs, over the main bearings, and a long rib across them.
  const xs = one ? e.banks[0]!.xs : [...new Set(e.banks.flatMap((b) => b.xs))].sort((p, q) => p - q);
  const pitch = xs.length > 1 ? (xs[xs.length - 1]! - xs[0]!) / (xs.length - 1) : A * 0.4;
  const webs = [xs[0]! - pitch / 2, ...xs.map((x) => x + pitch / 2)].map((x) => Math.max(rear + 0.01, Math.min(front - 0.008, x)));
  for (const z of [1, -1]) {
    for (const x of webs) {
      rib(k, [x, yc + 0.004, z * hb * 0.97], [x, yc + D * 0.17, z * hb * 0.985], [0, 0, z], 0.007 * s, 0.007 * s);
      rib(k, [x, yc + D * 0.17, z * hb * 0.985], [x, yc + D * 0.27, z * hb * 0.895], [0, 0.4, z], 0.007 * s, 0.007 * s);
      if (one) rib(k, [x, yc + D * 0.27, z * hb * 0.895], [x, yc + D * 0.44, z * wd * 0.86], [0, 0.6, z], 0.007 * s, 0.006 * s);
    }
    rib(k, [rear, yc + D * 0.135, z * hb * 0.985], [front, yc + D * 0.135, z * hb * 0.985], [0, 0, z], 0.006 * s, 0.006 * s);
  }
  const necks = coolantNecks(k, e, layout, wd, hb);
  const free = (x: number, z: number) => necks.every((p) => Math.sign(p[2]) !== z || Math.abs(p[0] - x) > 0.045 * s);
  // Core plugs: all on the exhaust side, two where the intake side is free.
  for (const b of e.banks) {
    k.with([0, yc, 0], () => {
      const r = Math.min(0.019 * s, pitch * 0.24);
      b.xs.forEach((x, i) => {
        const wall = b.half * 0.965;
        if (free(x, -1)) aim(k, [x, b.deck * 0.63, -wall], [0, 0, -1], () => corePlug(k, r));
        if (i % 2 === 0 && free(x, 1)) aim(k, [x, b.deck * 0.63, wall], [0, 0, 1], () => corePlug(k, r));
      });
    }, [b.lean, 0, 0]);
    // The end towards the gearbox: two plugs of the coolant jacket, ribs.
    k.with([0, yc, 0], () => {
      for (const z of [-0.5, 0.5]) aim(k, [rear, b.deck * 0.8, z * b.half], [-1, 0, 0], () => corePlug(k, 0.013 * s));
      k.finish(metal);
      for (const z of [-0.78, 0, 0.78]) rib(k, [rear, b.deck * 0.42, z * b.half], [rear, b.deck * 0.92, z * b.half], [-1, 0, 0], 0.007 * s, 0.006 * s);
      rib(k, [rear, b.deck * 0.64, -b.half * 0.84], [rear, b.deck * 0.64, b.half * 0.84], [-1, 0, 0], 0.007 * s, 0.006 * s);
    }, [b.lean, 0, 0]);
  }

  bellFlange(k, e, metal);
  oilPan(k, e, layout, rear, front);
  frontEnd(k, e, layout, front);

  // Intake side: oil filter housing with its cooler, knock sensors, the
  // sensor of the crankshaft.
  const zi = hb;
  if (one || !e.heavy) oilFilter(k, [front - 0.055 * s, yc + D * 0.1, zi - 0.024 * s], s);
  if (!flat) {
    const cool = front - 0.135 * s;
    k.finish(F.Cast).with([cool, yc + D * 0.17, zi - 0.004], () => k.box(0.07 * s, 0.09 * s, 0.024 * s, 0.006 * s));
    for (let i = 0; i < 6; i++) k.finish(F.Alu).with([cool, yc + D * 0.17, zi + (0.009 + i * 0.0042) * s], () => k.box(0.064 * s, 0.084 * s, 0.0032 * s, 0.0014 * s));
    bolts(k, [[cool - 0.024 * s, yc + D * 0.17 + 0.034 * s, zi + 0.0325 * s], [cool + 0.024 * s, yc + D * 0.17 - 0.034 * s, zi + 0.0325 * s]], [0, 0, 1], 0.0045 * s);
  }
  if (one) {
    const b = e.banks[0]!;
    const knock = [mid - pitch * 0.06, ...(xs.length > 4 ? [xs[1]! - pitch / 2, xs[xs.length - 2]! + pitch / 2] : [])];
    for (const x of knock) {
      aim(k, [x, yc + D * 0.57, b.half * 0.9], [0, 0, 1], () => {
        k.finish(metal).with([0.004, 0, 0], () => k.cyl(0.014 * s, 0.014, "x"));
        k.finish(F.Black).with([0.018 * s, 0, 0], () => k.ring(0.0135 * s, 0.005 * s, 0.016 * s, "x"));
        k.finish(F.Steel).with([0.026 * s, 0, 0], () => k.bolt(0.0058 * s, "x"));
        k.with([0.018 * s, 0.004, 0.012 * s], () => plug(k, 0.7 * s), [0, -Math.PI / 2, 0]);
      });
    }
  }
  if (!flat) aim(k, [rear + 0.03 * s, yc + D * 0.1, zi], [0, 0.2, 1], () => {
    k.finish(F.Black).with([0.006, 0, 0], () => k.cyl(0.011 * s, 0.02 * s, "x"));
    k.with([0.012 * s, 0, 0], () => plug(k, 0.75 * s));
  });
  // Exhaust side: the machined pad for the engine number, oil pressure
  // switch, dipstick.
  k.finish(F.Alu).with([rear + 0.05 * s, yc + D * 0.46, -(one ? wd * 0.86 : hb * 0.7)], () => k.box(0.05 * s, 0.022 * s, 0.012, 0.0015));
  if (!flat) aim(k, [xs[0]! + pitch * 0.25, yc + D * 0.08, -hb], [0, 0, -1], () => sensor(k, 0.9 * s));
  if (one) {
    const zd = -(hb + 0.004);
    const yt = yc + D + 0.05 * s;
    k.finish(F.Steel).tube([[front - 0.022 * s, yc + 0.02, zd + 0.012], [front - 0.018 * s, yc + D * 0.35, zd - 0.004], [front - 0.012 * s, yt, zd - 0.004]], 0.0045 * s, 0.03);
    k.finish(F.Red).with([front - 0.012 * s, yt + 0.004, zd - 0.004], () => {
      k.cyl(0.0068 * s, 0.018 * s, "y");
      k.with([0, 0.02 * s, 0], () => k.torus(0.0095 * s, 0.0028 * s, "x"));
    });
    k.finish(F.Steel).with([front - 0.014 * s, yc + D * 0.8, -(hb + wd * 0.93) / 2], () => k.box(0.012 * s, 0.003, hb - wd * 0.93 + 0.02, 0.0008));
  }
  mounts(k, e, metal, hb, D);
}

function bankBody(k: Kit, b: Bank, rear: number, front: number, hb: number, s: number, metal: Finish): void {
  const { deck: D, half: w, xs } = b;
  const pitch = xs.length > 1 ? (xs[xs.length - 1]! - xs[0]!) / (xs.length - 1) : (front - rear) * 0.7;
  const steps = k.quality > 0.7 ? [-1, -0.93, -0.75, -0.4, 0, 0.4, 0.75, 0.93, 1] : [-1, -0.85, -0.45, 0, 0.45, 0.85, 1];
  const places = [...new Set([rear, front, ...xs.flatMap((x) => steps.map((q) => x + (q * pitch) / 2))].filter((x) => x >= rear && x <= front).map((x) => Math.round(x * 1e5) / 1e5))].sort((p, q) => p - q);
  const bulge = (x: number) => {
    const d = Math.min(...xs.map((c) => Math.abs(x - c))) / (pitch / 2);
    return d >= 1 ? 0 : Math.sqrt(1 - d * d);
  };
  const lean = Math.abs(b.lean) > 0.05;
  const outline = (x: number): P2[] => {
    const j = w * (0.86 + 0.095 * bulge(x));
    const half: P2[] = [[lean ? Math.min(w * 0.86, hb * 0.6) : w * 0.84, D * (lean ? 0.16 : 0.3)], [w * 0.86, D * 0.42], [j, D * 0.49], [j, D * 0.78], [w * 0.87, D * 0.85], [w * 0.985, D * 0.905], [w * 0.985, D]];
    const r = [0.002, 0.008 * s, 0.012 * s, 0.012 * s, 0.006 * s, 0.006 * s, 0.002];
    return fillet([...half, ...[...half].reverse().map(([z, y]): P2 => [-z, y])], [...r, ...[...r].reverse()], 2);
  };
  loft(k, "x", places.map((x) => [x, outline(x).map(([z, y]): P2 => [z, Math.min(y, D - 0.03 * s)])]), 0.75);
  // The deck with its bores, the pistons standing at different heights, the
  // threads of the head bolts and the coolant passages.
  const bore = pitch * 0.42;
  const edge = w * 0.985;
  const deck = rect(front - rear, edge * 2, 0.004 * s, (front + rear) / 2, 0, 2);
  const cut = k.quality > 0.7 ? 36 : 20;
  k.with([0, D - 0.0155 * s, 0], () => k.plate(deck, 0.031 * s, "y", 0.001, xs.map((x) => circle(bore, cut, x, 0))));
  xs.forEach((x, i) => {
    k.finish(F.Steel).with([x, D - 0.0157 * s, 0], () => k.ring(bore + 0.0006, bore - 0.002 * s, 0.0312 * s, "y", 0.0003));
    k.finish(F.Alu).with([x, D - (i % 3 === 0 ? 0.008 : 0.021) * s, 0], () => {
      k.turn([[-0.012 * s, 0], [-0.012 * s, bore - 0.0026 * s], [-0.0008, bore - 0.0026 * s], [0, bore - 0.0034 * s], [0, bore * 0.62], [-0.003 * s, bore * 0.5], [-0.003 * s, 0]], "y");
    });
    k.finish(F.Black);
    for (const z of [1, -1]) for (const q of [-0.3, 0, 0.3]) k.with([x + q * pitch, D + 0.0001, z * (bore + (edge - bore) * (q ? 0.3 : 0.42))], () => dot(k, 0.0038 * s));
  });
  // The bosses of the head bolts between the cylinders.
  const between = [xs[0]! - pitch / 2, ...xs.map((x) => x + pitch / 2)].filter((x) => x > rear + 0.004 && x < front - 0.004);
  k.finish(F.Black);
  for (const x of between) for (const z of [1, -1]) k.with([x, D + 0.0001, z * w * 0.82], () => dot(k, 0.0062 * s));
  k.finish(metal);
  for (const x of between) for (const z of [1, -1]) k.with([x, D * 0.66, z * w * 0.86], () => k.cyl(0.0105 * s, D * 0.5, "y", 0.0105 * s, 0.003));
}

// The flange towards the gearbox with its bolts, the flywheel in it.
function bellFlange(k: Kit, e: Engine, metal: Finish): void {
  const { A, B, H, s } = e;
  const yc = e.crank;
  const R = Math.min(B / 2 - 0.004, H * 0.36);
  const n = 9;
  const start = Math.PI / 2 + Math.PI / n;
  const outline: P2[] = [];
  const turns = 99;
  for (let i = 0; i < turns; i++) {
    const a = (i / turns) * Math.PI * 2;
    const d = Math.abs(((((a - start) / (Math.PI * 2)) * n) % 1 + 1.5) % 1 - 0.5);
    const lug = Math.max(0, 1 - (d * 5.5) ** 2);
    const r = R - 0.011 * s + 0.011 * s * Math.sqrt(lug);
    outline.push([Math.cos(a) * r, yc + Math.sin(a) * r]);
  }
  const hole = circle(R - 0.03 * s, 48, 0, yc);
  const x = -A / 2 + 0.0085 * s;
  k.finish(metal).with([x, 0, 0], () => k.plate(outline, 0.017 * s, "x", 0.0022 * s, [hole]));
  for (let i = 0; i < n; i++) {
    const a = start + (i / n) * Math.PI * 2;
    const at: P2 = [Math.cos(a) * (R - 0.01 * s), yc + Math.sin(a) * (R - 0.01 * s)];
    aim(k, [x + 0.0085 * s, at[1], at[0]], [1, 0, 0], () => k.finish(F.Steel).bolt(0.0072 * s, "x"));
  }
  // Two dowels, and the flywheel with the ring gear for the starter.
  for (const a of [0.12, Math.PI - 0.12]) k.finish(F.Steel).with([-A / 2 + 0.001, yc + Math.sin(a) * (R - 0.014 * s), Math.cos(a) * (R - 0.014 * s)], () => k.ring(0.006 * s, 0.004 * s, 0.012 * s, "x"));
  const rf = R - 0.033 * s;
  k.finish(F.Steel).with([-A / 2 + 0.008 * s, yc, 0], () => {
    k.plate(gear(rf, 0.004 * s, k.quality > 0.7 ? 56 : 36), 0.009 * s, "x", 0.0006);
    k.finish(F.Iron).turn([[-0.008 * s, 0.016 * s], [-0.008 * s, rf * 0.62], [-0.0055 * s, rf * 0.66], [-0.0055 * s, rf * 0.9], [-0.002 * s, rf * 0.93], [0.004, rf * 0.93]], "x");
    k.finish(F.Steel).with([-0.009 * s, 0, 0], () => k.round(8, "x", () => k.with([0, 0.03 * s, 0], () => k.cyl(0.0055 * s, 0.006 * s, "x"))));
    k.finish(F.Alu).ring(0.017 * s, 0.011 * s, 0.019 * s, "x");
  });
}

// The oil pan: a flange with its bolts all round, a shallow part and the
// deep sump, away from the starter where that lies under the crankcase.
function oilPan(k: Kit, e: Engine, layout: CarLayout, rear: number, front: number): void {
  const { B, H, s } = e;
  const yc = e.crank;
  const hb = B * 0.475;
  const bottom = -H / 2;
  const a = rear + 0.006 * s;
  const b = front + 0.012 * s;
  const mid = (a + b) / 2;
  const w = hb * 1.93;
  const flange = rect(b - a, w, 0.016 * s, mid, 0);
  k.finish(F.Cast).with([0, yc - 0.003 * s, 0], () => k.plate(flange, 0.006 * s, "y", 0.001));
  k.finish(F.Black).with([0, yc + 0.0008, 0], () => k.plate(inset(flange, -0.0012), 0.0016, "y", 0));
  k.finish(F.Alu).with([0, yc - 0.0085 * s, 0], () => k.plate(inset(flange, 0.0015), 0.006 * s, "y", 0.0012));
  // The interval of the deep part.
  let from = a + 0.012 * s;
  let to = b - 0.012 * s;
  const st = layout.parts.find((p) => p.id === "starter");
  if (st) {
    const c = local(e, st.center);
    const [x0, x1] = [c[0] - st.size[0] / 2 - 0.012, c[0] + st.size[0] / 2 + 0.012];
    if (Math.abs(c[2]) < hb && x1 > from && x0 < to) {
      if (x0 - from > to - x1) to = x0;
      else from = x1;
    }
  }
  const len = Math.max(0.05, to - from);
  const cx = (from + to) / 2;
  const y0 = yc - 0.011 * s;
  const shell = (l: number, d: number, r: number): P2[] => rect(l, d, r * s, cx, 0, 5);
  const depth = y0 - bottom;
  const deepW = w - 0.034 * s;
  k.finish(F.Iron);
  loft(k, "y", [
    [y0, shell(len, deepW, 0.03)],
    [y0 - depth * 0.12, shell(len - 0.004, deepW - 0.004, 0.03)],
    [y0 - depth * 0.3, shell(len - 0.01, deepW - 0.02 * s, 0.03)],
    [y0 - depth * 0.42, shell(len - 0.022 * s, deepW * 0.8, 0.028)],
    [y0 - depth * 0.86, shell(len - 0.034 * s, deepW * 0.74, 0.026)],
    [y0 - depth * 0.95, shell(len - 0.044 * s, deepW * 0.7, 0.024)],
    [bottom, shell(len - 0.064 * s, deepW * 0.63, 0.018)],
  ], 0.8);
  // Beads pressed into the floor and the sides.
  const beads = Math.max(2, Math.round(len / (0.05 * s)));
  for (let i = 0; i < beads; i++) {
    const x = cx + ((i + 0.5) / beads - 0.5) * (len - 0.09 * s);
    k.with([x, bottom + 0.0005, 0], () => k.box(0.012 * s, 0.006, deepW * 0.46, 0.0025));
    for (const z of [1, -1]) rib(k, [x, y0 - depth * 0.5, z * deepW * 0.394], [x, y0 - depth * 0.84, z * deepW * 0.372], [0, 0, z], 0.012 * s, 0.003);
  }
  const ring = spaced(inset(flange, 0.0085 * s), Math.round(((b - a) + w) / (0.066 * s)) * 2, 0.5);
  bolts(k, ring.map(([x, z]): Vec3 => [x, yc - 0.0115 * s, z]), [0, -1, 0], 0.0046 * s);
  // Drain plug and the oil level sensor.
  const drain = from + 0.03 * s;
  aim(k, [drain, y0 - depth * 0.72, -deepW * 0.375], [0, -0.35, -1], () => {
    k.finish(F.Iron).with([-0.002, 0, 0], () => k.cyl(0.018 * s, 0.012 * s, "x"));
    k.finish(F.Copper).with([0.005 * s, 0, 0], () => k.cyl(0.0135 * s, 0.002, "x", 0.0135 * s, 0.0003));
    k.finish(F.Steel).with([0.006 * s, 0, 0], () => k.bolt(0.0095 * s, "x"));
  });
  aim(k, [cx + len * 0.2, y0 - depth * 0.66, deepW * 0.385], [0, -0.1, 1], () => {
    k.finish(F.Black).with([0.003 * s, 0, 0], () => k.cyl(0.02 * s, 0.01 * s, "x"));
    bolts(k, [[0.007 * s, 0.013 * s, 0.006 * s], [0.007 * s, -0.013 * s, 0.006 * s], [0.007 * s, 0, -0.014 * s]], [1, 0, 0], 0.003 * s);
    k.with([0.006 * s, 0, 0], () => plug(k, 0.7 * s));
  });
}

// A cartridge filter: the cast housing on the block, the black cap with its
// hexagon on top.
function oilFilter(k: Kit, at: Vec3, s: number): void {
  k.with(at, () => {
    const r = 0.034 * s;
    k.finish(F.Cast).turn([[-0.026 * s, 0], [-0.026 * s, r * 0.55], [-0.014 * s, r * 0.95], [0.04 * s, r], [0.044 * s, r * 1.1], [0.052 * s, r * 1.1], [0.052 * s, 0]], "y");
    k.with([0, 0.012 * s, -0.016 * s], () => k.box(0.05 * s, 0.062 * s, 0.04 * s, 0.006 * s));
    for (const x of [-1, 1]) k.with([x * 0.03 * s, 0.03 * s, -0.008 * s], () => {
      k.cyl(0.0085 * s, 0.02 * s, "z");
      k.with([0, 0, 0.01 * s], () => k.finish(F.Steel).bolt(0.005 * s, "z"));
    });
    k.finish(F.Black).turn([[0.052 * s, 0], [0.052 * s, r * 1.03], [0.06 * s, r * 1.03], [0.063 * s, r * 0.95], [0.098 * s, r * 0.9], [0.108 * s, r * 0.72], [0.108 * s, 0]], "y");
    k.round(12, "y", () => k.with([0, 0.079 * s, r * 0.92], () => k.box(0.0045 * s, 0.03 * s, 0.006 * s, 0.001)));
    k.finish(F.Own).turn([[0.106 * s, 0], [0.106 * s, r * 0.46], [0.12 * s, r * 0.46], [0.122 * s, r * 0.4], [0.122 * s, 0]], "y", 6);
  });
}

// Timing cover, crankshaft pulley with its damper and the belt drive.
function frontEnd(k: Kit, e: Engine, layout: CarLayout, front: number): void {
  const { B, H, A, s } = e;
  const yc = e.crank;
  const hb = B * 0.475;
  const x1 = e.belt - 0.0135 * s;
  const one = e.banks.length === 1;
  const b = e.banks[0]!;
  const low = yc - Math.min(0.07 * s, (yc + H / 2) * 0.62);
  let outline: P2[];
  if (one) {
    const [w, t, D] = [b.half * 0.95, yc + b.deck, b.deck];
    const half: P2[] = [[hb * 0.45, low], [hb * 0.82, yc - 0.012 * s], [hb * 0.86, yc + D * 0.16], [w * 0.88, yc + D * 0.42], [w * 0.9, t - 0.05 * s], [w, t - 0.03 * s], [w, t]];
    outline = fillet([...half, ...[...half].reverse().map(([z, y]): P2 => [-z, y])], [0.03, 0.03, 0.03, 0.03, 0.02, 0.012, 0.006, 0.006, 0.012, 0.02, 0.03, 0.03, 0.03, 0.03].map((r) => r * s));
  } else {
    const at: P2[] = circle(hb * 0.75, 24, 0, yc).map(([z, y]): P2 => [z, Math.max(low, y)]);
    for (const q of e.banks) {
      const [c, n] = [Math.cos(q.lean), Math.sin(q.lean)];
      for (const [z, y] of [[q.half * 0.9, q.deck], [-q.half * 0.9, q.deck], [q.half * 0.9, q.deck * 0.5], [-q.half * 0.9, q.deck * 0.5]] as P2[]) at.push([z * c + y * n, yc + y * c - z * n]);
    }
    outline = fillet(hull(at), 0.012 * s);
  }
  const cover: Finish = e.axis === "z" ? F.Black : e.heavy ? F.Iron : F.Alu;
  k.finish(cover);
  cast(k, "x", front, front + (x1 - front) * 0.55, outline, 0.003);
  cast(k, "x", front + 0.004, x1 - 0.004 * s, inset(outline, 0.0165 * s), 0.006 * s);
  // Ribs running out from the seal of the crankshaft.
  k.with([x1 - 0.005 * s, yc, 0], () => {
    for (const a of one ? [0.62, 1.12, 1.57, 2.02, 2.52] : [0.3, 0.8, 1.57, 2.34, 2.84]) {
      const reach = one ? (a === 1.57 ? b.deck * 0.86 : a === 1.12 || a === 2.02 ? b.deck * 0.72 : hb * 0.78) : b.deck * 0.62;
      rib(k, [0, Math.sin(a) * 0.05 * s, Math.cos(a) * 0.05 * s], [0, Math.sin(a) * reach, Math.cos(a) * reach], [1, 0, 0], 0.005 * s, 0.0035 * s);
    }
    k.ring(0.05 * s, 0.03 * s, 0.01 * s, "x");
    k.finish(F.Rubber).ring(0.031 * s, 0.018 * s, 0.008 * s, "x");
  });
  const n = Math.round(((one ? b.deck * 2 : b.deck * 3.4) + hb * 3) / (0.062 * s));
  bolts(k, spaced(inset(outline, 0.0085 * s), n, 0.4).map(([z, y]): Vec3 => [front + (x1 - front) * 0.55, y, z]), [1, 0, 0], 0.0046 * s);

  // The pulleys, all turned by one ribbed belt.
  const width = (e.heavy ? 0.026 : 0.02) * Math.min(1.2, s);
  const alt = layout.parts.find((p) => p.id === "alternator");
  const altAt = alt ? local(e, alt.center) : [0, 0.05 * H, B * 0.4];
  const rc = Math.min(0.062 * s, yc + H / 2 - 0.004);
  const ra = alt ? alt.size[1] * 0.215 : 0.028;
  const central = Math.abs(altAt[2]!) < 0.1 * s;
  const far = Math.sign(altAt[2]!) || 1;
  const pump: [number, number, number] = central ? [0.098 * s, altAt[1]! - 0.035 * s, 0.037 * s] : [far * 0.028 * s, altAt[1]! + 0.055 * s, 0.047 * s];
  if (!central) pump[1] = Math.min(pump[1], Math.max(...outline.map((p) => p[1])) - pump[2] * 0.7);
  const tight: [number, number, number] = central ? [-0.092 * s, altAt[1]! - 0.052 * s, 0.026 * s] : [-far * 0.105 * s, yc + 0.075 * s, 0.03 * s];
  const wheels: [number, number, number][] = [[0, yc, rc], pump, [altAt[2]!, altAt[1]!, ra], tight];
  const mz = wheels.reduce((q, p) => q + p[0], 0) / 4;
  const my = wheels.reduce((q, p) => q + p[1], 0) / 4;
  wheels.sort((p, q) => Math.atan2(p[1] - my, p[0] - mz) - Math.atan2(q[1] - my, q[0] - mz));
  const thick = 0.0042 * Math.min(1.3, s);
  const outer = belt(wheels.map(([z, y, r]) => [z, y, r + thick]), 26);
  const inner = belt(wheels.map(([z, y, r]) => [z, y, r + 0.0002]), 26);
  k.finish(F.Rubber).with([e.belt, 0, 0], () => k.plate(outer, width * 0.86, "x", 0.0006, [inner]));

  // The crankshaft pulley: hub, rubber and the ring of the damper.
  k.with([e.belt, yc, 0], () => {
    k.finish(F.Iron);
    grooved(k, rc, rc * 0.76, width, 5);
    k.finish(F.Rubber).ring(rc * 0.77, rc * 0.69, width * 0.8, "x", 0.0006);
    const h = width / 2;
    k.finish(F.Steel).turn([[-h * 1.3, 0], [-h * 1.3, rc * 0.4], [-h * 0.4, rc * 0.42], [-h * 0.4, rc * 0.7], [h * 0.45, rc * 0.7], [h * 0.45, rc * 0.62], [h * 0.05, rc * 0.56], [h * 0.05, rc * 0.4], [h * 0.8, rc * 0.36], [h * 0.8, 0]], "x");
    k.round(4, "x", () => k.finish(F.Black).with([h * 0.06, rc * 0.48, 0], () => k.cyl(rc * 0.06, 0.002, "x", rc * 0.06, 0.0002)));
    k.finish(F.Steel).with([h * 0.8, 0, 0], () => k.bolt(0.0125 * s, "x"));
  });
  // The coolant pump behind its pulley.
  k.with([e.belt, pump[1], pump[0]], () => {
    const h = width / 2;
    k.finish(F.Cast).with([-(width / 2 + 0.008 * s), 0, 0], () => k.cyl(pump[2] * 0.82, 0.016 * s, "x"));
    k.finish(F.Steel);
    grooved(k, pump[2], pump[2] * 0.86, width, 5);
    k.turn([[-h * 0.2, 0], [-h * 0.2, pump[2] * 0.87], [h * 0.1, pump[2] * 0.87], [h * 0.1, pump[2] * 0.5], [h * 0.55, pump[2] * 0.42], [h * 0.55, 0]], "x");
    k.round(4, "x", () => k.finish(F.Iron).with([h * 0.12, pump[2] * 0.66, 0], () => k.cyl(pump[2] * 0.12, 0.002, "x", pump[2] * 0.12, 0.0002)));
    k.round(3, "x", () => k.with([h * 0.55, pump[2] * 0.24, 0], () => k.finish(F.Steel).bolt(0.0035 * s, "x")));
  });
  // The tensioner: a smooth roller on a sprung arm.
  k.with([e.belt, tight[1], tight[0]], () => {
    const r = tight[2];
    const h = width / 2;
    k.finish(F.Black).turn([[-h, r * 0.55], [-h, r], [h, r], [h, r * 0.8], [h * 0.5, r * 0.72], [h * 0.5, r * 0.5], [-h, r * 0.55]], "x");
    k.finish(F.Steel).with([h * 0.3, 0, 0], () => k.cyl(r * 0.52, h, "x"));
    k.with([h * 0.8, 0, 0], () => k.bolt(0.0058 * s, "x"));
    const body: P2 = central ? [-0.012 * s, 0.048 * s] : [-far * -0.012 * s, 0.056 * s];
    k.finish(F.Alu).with([-(h + 0.005 * s), 0, 0], () => k.plate(hull([...circle(r * 0.62, 16), ...circle(0.021 * s, 20, body[0], body[1])]), 0.008 * s, "x", 0.0015));
    k.finish(F.Cast).with([-h * 0.4, body[1], body[0]], () => {
      k.cyl(0.02 * s, 0.024 * s, "x");
      k.with([0.012 * s, 0, 0], () => k.finish(F.Steel).bolt(0.0055 * s, "x"));
    });
  });
  if (alt && e.axis === "z") return;
  void A;
}

// The ribbed running face of a belt pulley, open in the middle.
function grooved(k: Kit, r: number, inner: number, width: number, ribs: number): void {
  const h = width / 2;
  const d = Math.min(0.0022, r * 0.06);
  const line: P2[] = [[-h, inner], [-h, r + d], [-h * 0.86, r + d], [-h * 0.84, r]];
  const step = (h * 1.6) / ribs;
  for (let i = 0; i < ribs; i++) {
    const a = -h * 0.8 + i * step;
    line.push([a, r], [a + step * 0.5, r - d * 1.1], [a + step, r]);
  }
  line.push([h * 0.86, r + d], [h, r + d], [h, inner], [-h, inner]);
  k.turn(line, "x");
}

// Pipe ends where the coolant hoses of the layout reach the block.
// Returns where they are.
function coolantNecks(k: Kit, e: Engine, layout: CarLayout, wd: number, hb: number): Vec3[] {
  const at: Vec3[] = [];
  for (const id of ["hose-upper", "hose-lower"]) {
    const tube = layout.tubes.find((t) => t.id === id);
    if (!tube || tube.points.length < 2) continue;
    const end = local(e, tube.points[tube.points.length - 1]!);
    const prev = local(e, tube.points[tube.points.length - 2]!);
    const d: Vec3 = [prev[0] - end[0], prev[1] - end[1], prev[2] - end[2]];
    const l = Math.hypot(...d) || 1;
    // Where the hose leaves the wall of the block.
    const wall = (y: number) => (y > e.crank + 0.12 * e.s ? wd * 0.94 : hb);
    let t = 0;
    for (; t < 1; t += 0.01) {
      const p: Vec3 = [end[0] + d[0] * t, end[1] + d[1] * t, end[2] + d[2] * t];
      if (Math.abs(p[2]) > wall(p[1]) || p[0] > e.A / 2 - 0.03 || p[1] > e.H / 2) break;
    }
    const p: Vec3 = [end[0] + d[0] * t, end[1] + d[1] * t, end[2] + d[2] * t];
    if (t < 1 && p[1] > e.H / 2 - 0.01) {
      // Straight up in front of the head: the thermostat housing stands there.
      k.with([Math.min(p[0] + 0.02 * e.s, e.A / 2 - 0.035 * e.s), e.H / 2 + 0.012 * e.s, p[2]], () => {
        k.finish(F.Alu).box(0.075 * e.s, 0.07 * e.s, 0.12 * e.s, 0.012 * e.s);
        bolts(k, [[0.0375 * e.s, 0.02 * e.s, 0.045 * e.s], [0.0375 * e.s, 0.02 * e.s, -0.045 * e.s], [0.0375 * e.s, -0.012 * e.s, 0]], [1, 0, 0], 0.006 * e.s);
        k.with([0, 0.03 * e.s, 0], () => k.finish(F.Alu).cyl(tube.radius * 1.25, 0.04 * e.s, "y"));
      });
      continue;
    }
    if (t >= 1) continue;
    // The hose is pushed on where its line leaves the box of the block.
    let u = t;
    for (; u < 1; u += 0.01) if (Math.abs(end[0] + d[0] * u) > e.A * 0.485 || Math.abs(end[1] + d[1] * u) > e.H / 2 || Math.abs(end[2] + d[2] * u) > e.B * 0.485) break;
    const reach = (u - t) * l + 0.045;
    const r = tube.radius * 0.92;
    const out: Vec3 = Math.abs(p[2]) > wall(p[1]) - 0.004 ? [0, 0, Math.sign(p[2])] : [1, 0, 0];
    // Its flange on the wall; a hose that arrives beside the oil pan meets a
    // cast elbow coming down from the crankcase.
    const base: Vec3 = p[1] < e.crank + 0.03 ? [Math.max(-e.A / 2 + 0.07, Math.min(e.belt - 0.08, p[0])), e.crank + 0.05 * e.s, p[2]] : p;
    if (base !== p) {
      const lead = 0.5 * r;
      k.finish(F.Cast).tube([[p[0] + (d[0] / l) * lead, p[1] + (d[1] / l) * lead, p[2] + (d[2] / l) * lead], [p[0], p[1], p[2] + out[2] * 0.006], [base[0], base[1], p[2] + out[2] * 0.006], [base[0], base[1], base[2] - out[2] * 0.03]], r * 1.16, r * 1.5);
    } else k.finish(F.Cast).with(p, () => k.sphere(r * 1.22));
    aim(k, base, out, () => {
      k.finish(F.Cast).plate(hull([...circle(r * 1.35, 20), ...circle(0.011 * e.s, 10, r * 1.85, 0), ...circle(0.011 * e.s, 10, -r * 1.85, 0)]), 0.014, "x", 0.002);
      for (const z of [1, -1]) k.with([0.007, 0, z * r * 1.85], () => k.finish(F.Steel).bolt(0.005 * e.s, "x"));
    });
    aim(k, p, d, () => neck(k, r, Math.min(reach, l * 0.7)));
    if (base === p) at.push(p);
  }
  return at;
}

// The engine mounts: at the free end of an engine across the car, on both
// sides of one along it.
function mounts(k: Kit, e: Engine, metal: Finish, hb: number, D: number): void {
  const { s, A } = e;
  const rubber = (r: number) => {
    k.finish(F.Cast).turn([[-0.03 * s, 0], [-0.03 * s, r * 0.94], [-0.016 * s, r], [-0.013 * s, r * 0.95], [-0.013 * s, 0]], "y");
    k.finish(F.Rubber).turn([[-0.014 * s, 0], [-0.014 * s, r * 0.9], [0, r * 0.82], [0.012 * s, r * 0.55], [0.012 * s, 0]], "y");
    k.finish(F.Steel).turn([[0.011 * s, 0], [0.011 * s, r * 0.62], [0.017 * s, r * 0.62], [0.017 * s, 0]], "y");
  };
  if (e.axis === "z" && e.banks.length === 1) {
    // Above the alternator, clear of the belt.
    const y = e.crank + D * 0.86;
    const x = e.belt - 0.012 * s;
    const arm = A / 2 + 0.012 * s;
    k.finish(F.Alu).with([x + 0.004 * s, 0, 0], () => k.plate(fillet([[-0.07 * s, y - 0.055 * s], [0.07 * s, y - 0.055 * s], [0.045 * s, y + 0.03 * s], [-0.045 * s, y + 0.03 * s]], 0.014 * s), 0.011 * s, "x", 0.002));
    bolts(k, [[x + 0.0095 * s, y - 0.041 * s, -0.054 * s], [x + 0.0095 * s, y - 0.041 * s, 0.054 * s], [x + 0.0095 * s, y + 0.018 * s, 0]], [1, 0, 0], 0.0072 * s);
    for (const z of [-0.026, 0.026]) rib(k, [x + 0.006 * s, y - 0.045 * s, z * s], [arm, y - 0.004 * s, z * 0.6 * s], [0, 1, 0], 0.006 * s, 0.008 * s);
    k.finish(F.Alu).with([(x + arm) / 2, y, 0], () => k.box(arm - x, 0.011 * s, 0.056 * s, 0.003 * s));
    k.with([arm + 0.012 * s, y, 0], () => {
      k.finish(F.Alu).cyl(0.026 * s, 0.013 * s, "y");
      k.with([0, 0.0065 * s, 0], () => k.finish(F.Steel).bolt(0.008 * s, "y"));
    });
    return;
  }
  const x = -A * 0.02;
  if (isFlat(e)) {
    // Standing under the cylinders.
    const under = e.crank - e.banks[0]!.half * 0.95;
    for (const z of [1, -1]) {
      k.with([x, under - 0.006 * s, z * hb * 0.72], () => {
        k.finish(F.Alu).box(0.075 * s, 0.014 * s, 0.06 * s, 0.003 * s);
        bolts(k, [[0.03 * s, 0, 0.034 * s * z], [-0.03 * s, 0, 0.034 * s * z]], [0, -1, 0], 0.006 * s);
        k.with([0, -0.022 * s, 0], () => rubber(0.026 * s));
      });
    }
    return;
  }
  const y = e.crank + D * 0.2;
  for (const z of [1, -1]) {
    k.with([x, y, 0], () => {
      const out = e.B / 2 + 0.02 * s;
      const drop = -0.012 * s;
      k.finish(metal === F.Iron ? F.Iron : F.Alu).with([0, 0, hb + 0.004], () => k.box(0.085 * s, 0.07 * s, 0.011 * s, 0.003 * s));
      bolts(k, [[-0.032 * s, 0.024 * s, hb + 0.0095], [0.032 * s, 0.024 * s, hb + 0.0095], [-0.032 * s, -0.024 * s, hb + 0.0095], [0.032 * s, -0.024 * s, hb + 0.0095]], [0, 0, 1], 0.0066 * s);
      k.with([0, drop, (hb + out) / 2 + 0.008 * s], () => k.box(0.05 * s, 0.012 * s, out - hb + 0.034 * s, 0.003 * s));
      for (const q of [-0.02, 0.02]) rib(k, [q * s, 0.026 * s, hb + 0.006], [q * s, drop + 0.004, out + 0.01 * s], [0, 1, 0.4], 0.006 * s, 0.004 * s);
      k.with([0, drop - 0.024 * s, out + 0.008 * s], () => rubber(0.03 * s));
      k.with([0, drop + 0.006 * s, out + 0.008 * s], () => k.finish(F.Steel).bolt(0.007 * s, "y"));
    }, [0, 0, 0], [1, 1, z]);
  }
}

// A flat engine cooled by air: a narrow case, a finned barrel per cylinder
// under sheet metal, the fan round the alternator that turns it.
function airBlock(k: Kit, e: Engine, layout: CarLayout): void {
  const { A, H, s } = e;
  const yc = e.crank;
  const rear = -A / 2 + 0.013 * s;
  const front = e.belt - 0.024 * s;
  const D = e.banks[0]!.deck;
  const half = e.banks[0]!.half;
  const hb = D * 0.5;
  const low = Math.max(-H / 2 + 0.012 * s, yc - 0.085 * s);
  // The case with its seam, webs over the bearings, the ribbed sump.
  const line = fillet([[-hb * 0.8, low], [hb * 0.8, low], [hb, yc - 0.03 * s], [hb, yc + 0.055 * s], [hb * 0.62, yc + 0.1 * s], [-hb * 0.62, yc + 0.1 * s], [-hb, yc + 0.055 * s], [-hb, yc - 0.03 * s]], 0.022 * s);
  k.finish(F.Cast);
  cast(k, "x", rear, front, line, 0.005 * s);
  cast(k, "x", rear, front, rect(0.022 * s, 0.018 * s, 0.003 * s, 0, yc + 0.103 * s, 2), 0.002);
  const bolted: Vec3[] = [];
  for (let x = rear + 0.03 * s; x < front - 0.01; x += 0.052 * s) bolted.push([x, yc + 0.112 * s, 0]);
  bolts(k, bolted, [0, 1, 0], 0.0048 * s);
  k.finish(F.Cast);
  for (let i = -3; i <= 3; i++) k.with([(rear + front) / 2, low - 0.004 * s, i * hb * 0.19], () => k.box((front - rear) * 0.86, 0.014 * s, 0.005 * s, 0.001));
  for (const b of e.banks) {
    const pitch = b.xs.length > 1 ? (b.xs[b.xs.length - 1]! - b.xs[0]!) / (b.xs.length - 1) : 0.1;
    const r = Math.min(pitch * 0.485, half * 0.62);
    k.with([0, yc, 0], () => {
      for (const x of b.xs) k.with([x, 0, 0], () => {
        // One profile for the barrel and its fins.
        const [y0, y1] = [hb * 0.94, D];
        const n = Math.max(6, Math.round((y1 - y0) / (0.0105 * s)));
        const fins: P2[] = [[y0 - 0.01, 0], [y0 - 0.01, r * 0.86]];
        for (let i = 0; i < n; i++) {
          const y = y0 + ((y1 - y0) * (i + 0.25)) / n;
          fins.push([y, r * 0.8], [y + 0.0006, r], [y + 0.0032 * s, r], [y + 0.0038 * s, r * 0.8]);
        }
        k.finish(F.Iron).turn([...fins, [y1, r * 0.8], [y1, 0]], "y");
      });
      // The tubes of the pushrods or the oil on the lower side.
      const under = b.lean > 0 ? 1 : -1;
      for (const x of b.xs) for (const q of [-0.2, 0.2]) k.finish(F.Steel).with([x + q * pitch, (hb + D) / 2, under * (r + 0.012 * s)], () => k.cyl(0.0085 * s, D - hb + 0.01, "y"));
      // Sheet metal over the barrels, its edge turned down.
      const [xa, xb] = [b.xs[0]! - pitch * 0.56, b.xs[b.xs.length - 1]! + pitch * 0.56];
      k.finish(F.Black).with([(xa + xb) / 2, (hb + D) / 2 + 0.004, -under * (r + 0.006 * s)], () => k.box(xb - xa, D - hb + 0.01, 0.0026, 0.001));
      for (const x of [xa, xb]) k.with([x, (hb + D) / 2 + 0.004, -under * (r - 0.012 * s)], () => k.box(0.0026, D - hb + 0.01, 0.038 * s, 0.001));
    }, [b.lean, 0, 0]);
  }
  coolantNecks(k, e, layout, hb, hb);
  bellFlange(k, e, F.Cast);

  // The fan round the alternator, a duct down to each bank.
  const alt = layout.parts.find((p) => p.id === "alternator");
  const at: Vec3 = alt ? local(e, alt.center) : [A / 2 + 0.05, 0.16, 0];
  const Ra = alt ? alt.size[1] / 2 : 0.065;
  const R = Ra * 1.72;
  const from = e.belt + 0.014 * s;
  const x = from + 0.032 * s;
  k.with([x, at[1], at[2]], () => {
    k.finish(F.Black).turn([[-0.032 * s, R * 0.99], [-0.032 * s, R * 1.03], [0.026 * s, R * 1.03], [0.034 * s, R * 1.09], [0.036 * s, R * 1.08], [0.03 * s, R], [-0.032 * s, R * 0.99]], "x", k.seg(R));
    k.finish(F.Alu).ring(Ra * 1.12, Ra * 1.02, 0.03 * s, "x");
    k.round(11, "x", () => k.with([0, (R + Ra) * 0.515, 0], () => k.finish(F.Alu).box(0.034 * s, R - Ra * 1.06, 0.0034 * s, 0.001), [0, 0.7, 0]));
    // Guide vanes hold the ring.
    k.round(5, "x", () => k.with([-0.026 * s, (R + Ra) * 0.515, 0], () => k.finish(F.Black).box(0.008 * s, R - Ra * 1.02, 0.012 * s, 0.001)), 0.3);
  });
  for (const b of e.banks) {
    const z = Math.sign(b.lean) || 1;
    const end = b.xs[b.xs.length - 1]!;
    const top = yc + half * 0.62 + 0.03 * s;
    k.finish(F.Black).tube([[x, at[1] - R * 0.35, at[2] + z * R * 0.93], [x, at[1] - R * 0.7, at[2] + z * R * 1.35], [x - 0.01, top + 0.008, z * (hb + D) * 0.5], [end + 0.02, top - 0.006, z * (hb + D) * 0.5]], 0.03 * s, 0.05);
  }
  // Two pulleys and a V-belt.
  const width = 0.014 * s;
  const rc = Math.min(0.066 * s, yc + H / 2 - 0.004);
  const ra = Ra * 0.62;
  const ring = (g: number) => belt([[0, yc, rc + g], [at[2], at[1], ra + g]], 32);
  k.finish(F.Rubber).with([e.belt, 0, 0], () => k.plate(ring(0.003), width * 0.8, "x", 0.0008, [ring(-0.006)]));
  for (const [y, z, r] of [[yc, 0, rc], [at[1], at[2], ra]] as const) k.with([e.belt, y, z], () => {
    const h = width / 2;
    k.finish(F.Steel).turn([[-h * 1.4, 0], [-h * 1.4, r + 0.004], [-h, r + 0.004], [-h * 0.3, r - 0.008], [h * 0.3, r - 0.008], [h, r + 0.004], [h * 1.4, r + 0.004], [h * 1.4, r * 0.8], [h * 0.4, r * 0.7], [h * 0.4, r * 0.3], [h * 1.2, r * 0.26], [h * 1.2, 0]], "x");
    k.with([h * 1.2, 0, 0], () => k.bolt(0.01 * s, "x"));
  });
}

// --- The cylinder head --------------------------------------------------------------

// The head of an air-cooled bank: fins between the ports, a pressed valve
// cover held by a wire, the plugs with their leads. Ports as in headBody.
function airHead(k: Kit, A: number, h: number, w: number, xs: number[], s: number): void {
  const y0 = -h / 2;
  const at = (f: number) => y0 + h * f;
  k.finish(F.Alu).with([0, at(0.32), 0], () => k.box(A - 0.03 * s, h * 0.62, w * 0.76, 0.006 * s));
  const n = 7;
  for (let i = 0; i < n; i++) k.with([0, at(0.03 + (0.56 * i) / (n - 1)), 0], () => k.box(A - 0.006, 0.0036 * s, w * 0.93, 0.0012));
  const pitch = xs.length > 1 ? (xs[xs.length - 1]! - xs[0]!) / (xs.length - 1) : A * 0.7;
  const pw = Math.min(pitch * 0.4, 0.046 * s);
  for (const x of xs) for (const z of [1, -1]) {
    const port = rect(pw * 0.82, 0.029 * s, 0.012 * s, x, at(0.38), 4);
    k.finish(F.Cast).with([0, 0, z * w * 0.44], () => k.plate(rect(pw * 1.5, 0.05 * s, 0.01 * s, x, at(0.38), 3), w * 0.12, "z", 0.002, [port]));
    k.finish(F.Black).with([0, 0, z * w * 0.44], () => k.plate(port, 0.003, "z", 0));
  }
  // The cover with its rim, the wire over it.
  const c = w * 0.74;
  k.finish(F.Alu).with([0, at(0.645), 0], () => k.plate(rect(A * 0.95, c * 1.06, 0.02 * s), h * 0.05, "y", 0.0015));
  k.finish(F.Black);
  const lid = (g: number, y: number): [number, P2[]] => [y, rect(A * 0.93 - g, c - g, 0.022 * s, 0, 0, 5)];
  loft(k, "y", [lid(0, at(0.67)), lid(0.002, at(0.82)), lid(0.008 * s, at(0.93)), lid(0.022 * s, at(0.985)), lid(0.05 * s, at(1))], 0.9);
  for (const q of [-0.5, 0.5]) k.with([q * A * 0.3, at(1), 0], () => k.box(A * 0.22, 0.004 * s, c * 0.4, 0.002));
  k.finish(F.Steel).tube([[-A * 0.2, at(0.6), c * 0.55], [-A * 0.17, at(1.02), c * 0.3], [0, at(1.03), 0], [-A * 0.17, at(1.02), -c * 0.3], [-A * 0.2, at(0.6), -c * 0.55]], 0.0024 * s, 0.02);
  // Spark plugs between the intake ports, a cap and a lead on each.
  for (const x of xs) {
    const from: Vec3 = [x + pitch * 0.34, at(0.3), w * 0.47];
    aim(k, from, [0, 0.25, 1], () => {
      k.finish(F.Cast).cyl(0.012 * s, 0.02 * s, "x");
      k.finish(F.Rubber).turn([[0.006 * s, 0], [0.006 * s, 0.0115 * s], [0.026 * s, 0.0105 * s], [0.03 * s, 0.0075 * s], [0.04 * s, 0.007 * s], [0.04 * s, 0]], "x");
    });
    k.finish(F.Black).tube([[from[0], from[1] + 0.009 * s, from[2] + 0.036 * s], [from[0], from[1] - 0.02 * s, from[2] + 0.075 * s], [xs[0]! + 0.02 * s, at(-0.35), from[2] + 0.07 * s], [xs[0]! + 0.02 * s, at(-0.9), from[2] + 0.05 * s]], 0.0036 * s, 0.03);
  }
}

function head(k: Kit, e: Engine, part: Part): void {
  const b = bankOf(e, part);
  const [A, h, w] = sizeIn(e, part);
  const cx = local(e, part.center)[0];
  const xs = b.xs.map((x) => x - cx);
  const s = Math.min(1.5, h / 0.14);
  // The outer side of a leaning bank is the exhaust side.
  const flip = b.lean > 0.12 ? -1 : 1;
  k.with([0, 0, 0], () => k.with([0, 0, 0], () => (e.air ? airHead(k, A, h, w, xs, s) : headBody(k, A, h, w, xs, s, e.heavy, Math.abs(b.lean) < 1.2)), [0, 0, 0], [1, 1, flip]), [b.lean, 0, 0]);
}

function headBody(k: Kit, A: number, h: number, w: number, xs: number[], s: number, heavy: boolean, upright: boolean): void {
  const y0 = -h / 2;
  const at = (f: number) => y0 + h * f;
  const pitch = xs.length > 1 ? (xs[xs.length - 1]! - xs[0]!) / (xs.length - 1) : A * 0.7;
  const metal: Finish = heavy ? F.Iron : F.Cast;
  // The gasket: a thin steel line, a little wider than the joint.
  const plan = rect(A, w, 0.012 * s);
  k.finish(F.Steel).with([0, y0 + 0.0014, 0], () => k.plate(inset(plan, -0.0015), 0.0028, "y", 0.0004));
  k.finish(F.Black).with([0, y0 + 0.0034, 0], () => k.plate(inset(plan, 0.002), 0.0016, "y", 0));
  // The casting: a deck rim, pockets above it.
  const wall: P2[] = [[w * 0.485, y0 + 0.004], [w * 0.485, at(0.12)], [w * 0.435, at(0.17)], [w * 0.425, at(0.44)], [w * 0.465, at(0.49)], [w * 0.465, at(0.54)]];
  k.finish(metal);
  cast(k, "x", -A / 2 + 0.002, A / 2 - 0.002, fillet([...wall, ...[...wall].reverse().map(([z, y]): P2 => [-z, y])], [0.002, 0.004, 0.006, 0.006, 0.004, 0.002, 0.002, 0.004, 0.006, 0.006, 0.004, 0.002].map((r) => r * s), 3), 0.003);
  const between = [xs[0]! - pitch / 2, ...xs.map((x) => x + pitch / 2)].map((x) => Math.max(-A / 2 + 0.014 * s, Math.min(A / 2 - 0.014 * s, x)));
  for (const x of between) for (const z of [1, -1]) k.with([x, at(0.31), z * w * 0.437], () => k.cyl(0.0105 * s, h * 0.42, "y", 0.0105 * s, 0.002));

  // Exhaust side: an own flange per port, studs and nuts ready for the
  // manifold. Intake side: one machined face for all runners.
  const pw = Math.min(pitch * 0.4, 0.046 * s);
  const ph = 0.034 * s;
  const py = at(0.38);
  for (const x of xs) {
    const port = rect(pw * 0.82, ph * 0.86, ph * 0.4, x, py, 4);
    const lugs = hull([...rect(pw * 1.12, ph * 1.32, 0.012 * s, x, py), ...circle(0.0095 * s, 12, x - pw * 0.78, py + ph * 0.42), ...circle(0.0095 * s, 12, x + pw * 0.78, py - ph * 0.42)]);
    const from = w * 0.42;
    const to = w * 0.5;
    k.finish(metal).with([0, 0, -(from + to) / 2], () => k.plate(lugs, to - from, "z", 0.0018, [port]));
    k.finish(F.Black).with([0, 0, -w * 0.4385], () => k.plate(inset(port, -0.001), 0.003, "z", 0));
    for (const q of [-1, 1]) {
      const p: Vec3 = [x + q * pw * 0.78, py - q * ph * 0.42, -w * 0.5];
      k.finish(F.Steel).with([p[0], p[1], p[2] - 0.009 * s], () => k.cyl(0.0032 * s, 0.018 * s, "z", 0.0032 * s, 0.0008));
    }
  }
  const [xa, xb] = [xs[0]! - pw * 0.95, xs[xs.length - 1]! + pw * 0.95];
  const ports = xs.map((x) => rect(pw * 0.94, ph * 0.72, ph * 0.33, x, py, 4));
  k.finish(F.Alu).with([0, 0, w * 0.46], () => k.plate(rect(Math.min(A - 0.004, xb - xa), ph * 1.5, 0.01 * s, (xa + xb) / 2, py), w * 0.08, "z", 0.0015, ports));
  k.finish(F.Black);
  for (const p of ports) k.with([0, 0, w * 0.4385], () => k.plate(inset(p, -0.001), 0.003, "z", 0));
  // Bosses of the injectors under the intake ports.
  if (!heavy) for (const x of xs) aim(k, [x, at(0.1), w * 0.46], [0, -0.7, 1], () => k.finish(metal).cyl(0.0125 * s, 0.03 * s, "x"));

  // The carrier of the camshafts with its bolts.
  k.finish(F.Alu);
  cast(k, "x", -A / 2 + 0.003, A / 2 - 0.003, rect(w * 0.95, h * 0.135, 0.004 * s, 0, at(0.615), 3), 0.003);
  k.finish(F.Black).with([0, at(0.6855), 0], () => k.box(A - 0.012, 0.002, w * 0.93, 0));
  for (const x of between) for (const z of [1, -1]) k.finish(F.Alu).with([x, at(0.6), z * w * 0.468], () => k.cyl(0.0085 * s, h * 0.16, "y", 0.0085 * s, 0.0015));

  // The valve cover: a hump over each camshaft, the valley with the wells
  // between them.
  const y1 = at(0.69);
  const cover: Finish = heavy ? F.Alu : F.Black;
  const line: P2[] = [[w * 0.445, y1], [w * 0.43, at(0.86)], [w * 0.365, at(0.985)], [w * 0.17, at(0.985)], [w * 0.115, at(0.875)]];
  const section = fillet([...line, ...[...line].reverse().map(([z, y]): P2 => [-z, y])], [0.001, 0.012, 0.016, 0.01, 0.008, 0.008, 0.01, 0.016, 0.012, 0.001].map((r) => r * s), 5);
  const shrink = (d: number) => inset(section, d).map(([z, y]): P2 => [z, Math.max(y1, y)]);
  const L = A * 0.965;
  const r = 0.012 * s;
  k.finish(cover);
  loft(k, "x", [
    [-L / 2, shrink(r)], [-L / 2 + r * 0.08, shrink(r * 0.62)], [-L / 2 + r * 0.3, shrink(r * 0.29)], [-L / 2 + r * 0.62, shrink(r * 0.08)], [-L / 2 + r, section],
    [L / 2 - r, section], [L / 2 - r * 0.62, shrink(r * 0.08)], [L / 2 - r * 0.3, shrink(r * 0.29)], [L / 2 - r * 0.08, shrink(r * 0.62)], [L / 2, shrink(r)],
  ], 0.9);
  const rim = rect(A * 0.985, w * 0.945, 0.014 * s);
  k.with([0, at(0.715), 0], () => k.plate(rim, h * 0.045, "y", 0.0015));
  const seats = [...between.flatMap((x): P2[] => [[x, w * 0.452], [x, -w * 0.452]]), [A * 0.478, 0], [-A * 0.478, 0]] as P2[];
  for (const [x, z] of seats) {
    k.finish(cover).with([x, at(0.74), z], () => k.cyl(0.0088 * s, h * 0.1, "y", 0.008 * s, 0.001));
    k.with([x, at(0.79), z], () => k.finish(F.Steel).bolt(0.0046 * s, "y"));
  }
  // Fine ribs along the humps, cross ribs in the valley between the wells.
  k.finish(cover);
  for (const z of [1, -1]) {
    for (const q of [0.215, 0.265, 0.315]) k.with([0, at(0.985), z * w * q], () => bar(k, L - 0.07 * s, 0.0036 * s, 0.0036 * s));
  }
  for (const x of between.slice(1, -1)) k.with([x, at(0.89), 0], () => k.box(0.005 * s, h * 0.12, w * 0.27, 0.0015));
  // The wells of the coils (of a diesel's injectors), with the boss the
  // coil is screwed to.
  for (const x of xs) {
    k.finish(cover).with([x, at(0.895), 0], () => k.ring(0.0235 * s, 0.0125 * s, h * 0.06, "y", 0.0015));
    k.finish(F.Rubber).with([x, at(0.905), 0], () => k.ring(0.0165 * s, 0.0115 * s, h * 0.06, "y", 0.001));
  }

  // Front end: the housings of the cam phasers with their valves, the oil
  // filler cap; rear end: vacuum pump, camshaft sensors, breather.
  for (const z of [1, -1]) {
    const c: Vec3 = [A / 2 - 0.004, at(0.7), z * w * 0.255];
    k.finish(F.Alu).with(c, () => {
      k.turn([[-0.004, 0], [-0.004, 0.037 * s], [0.004 * s, 0.037 * s], [0.007 * s, 0.033 * s], [0.007 * s, 0.016 * s], [0.012 * s, 0.014 * s], [0.012 * s, 0]], "x");
      k.round(5, "x", () => k.with([0.0045 * s, 0.0315 * s, 0], () => k.finish(F.Steel).bolt(0.0034 * s, "x")), 0.3);
      k.finish(F.Black).with([0.011 * s, 0, 0], () => k.cyl(0.0105 * s, 0.012 * s, "x"));
      k.with([0.014 * s, 0, 0], () => plug(k, 0.62 * s, false));
    });
    k.finish(F.Black).with([-A / 2 + 0.045 * s, at(0.985), z * w * 0.265], () => {
      k.finish(cover).box(0.034 * s, 0.008 * s, 0.03 * s, 0.002);
      k.finish(F.Black).with([-0.002 * s, 0.008 * s, 0], () => k.cyl(0.0095 * s, 0.014 * s, "y"));
      k.with([0.004 * s, 0.011 * s, 0], () => plug(k, 0.62 * s, false), [0, 0, 0]);
      k.with([-0.0125 * s, 0.004 * s, 0], () => k.finish(F.Steel).bolt(0.003 * s, "y"));
    });
  }
  k.with([A / 2 - 0.085 * s, at(0.985), w * 0.265], () => {
    k.finish(cover).turn([[-0.006, 0], [-0.006, 0.026 * s], [0.004 * s, 0.024 * s], [0.004 * s, 0]], "y");
    k.finish(F.Black).turn([[0.004 * s, 0], [0.004 * s, 0.0235 * s], [0.013 * s, 0.0235 * s], [0.0155 * s, 0.0205 * s], [0.0155 * s, 0]], "y");
    k.round(16, "y", () => k.with([0, 0.009 * s, 0.0235 * s], () => k.box(0.003 * s, 0.0085 * s, 0.0024 * s, 0.0008)));
    k.finish(F.Own).with([0, 0.018 * s, 0], () => k.box(0.034 * s, 0.009 * s, 0.0075 * s, 0.002 * s));
  });
  k.with([-A / 2 + 0.002, at(0.66), -w * 0.255], () => {
    k.finish(F.Cast).turn([[-0.026 * s, 0], [-0.026 * s, 0.021 * s], [-0.022 * s, 0.026 * s], [-0.006 * s, 0.028 * s], [-0.005 * s, 0.034 * s], [0.002, 0.034 * s], [0.002, 0]], "x");
    k.round(3, "x", () => k.with([-0.005 * s, 0.029 * s, 0], () => k.finish(F.Steel).with([0, 0, 0], () => k.bolt(0.0036 * s, "x"), [0, Math.PI, 0])), 0.5);
    aim(k, [-0.016 * s, 0.016 * s, 0], [0, 1, -0.5], () => neck(k, 0.006 * s, 0.03 * s, F.Black));
  });
  k.finish(F.Alu).with([-A / 2 + 0.002, at(0.66), w * 0.255], () => k.turn([[-0.005 * s, 0], [-0.005 * s, 0.024 * s], [-0.003 * s, 0.027 * s], [0.002, 0.027 * s], [0.002, 0]], "x"));
  // The crankcase breather with its oil separator, and an eye to lift the
  // engine by.
  k.finish(cover).with([-A / 2 + 0.11 * s, at(0.99), w * 0.265], () => {
    k.box(0.06 * s, 0.014 * s, 0.045 * s, 0.004 * s);
    for (const q of [-0.018, -0.006, 0.006, 0.018]) k.with([q * s, 0.0075 * s, 0], () => k.box(0.004 * s, 0.004 * s, 0.036 * s, 0.001));
    aim(k, [0.005 * s, 0, 0.02 * s], [0, 0.15, 1], () => neck(k, 0.0085 * s, 0.028 * s, F.Black));
  });
  if (upright) k.finish(F.Steel).with([A / 2 - 0.03 * s, at(0.64), -w * 0.492], () => {
    k.plate(fillet([[-0.014 * s, -0.022 * s], [0.014 * s, -0.022 * s], [0.012 * s, 0.05 * s], [-0.012 * s, 0.05 * s]], 0.01 * s), 0.0045 * s, "z", 0.0008, [circle(0.0065 * s, 14, 0, 0.037 * s)]);
    k.with([0, -0.01 * s, -0.002 * s], () => k.with([0, 0, 0], () => k.bolt(0.0052 * s, "z"), [Math.PI, 0, 0]));
  });
}

// --- Coils and injectors in the head ---------------------------------------------------

// The coil (a truck's injector) in its well. Its place follows the head: under
// a low bonnet the layout moves the two by different amounts.
function inWell(k: Kit, e: Engine, part: Part, layout: CarLayout): void {
  const lean = leanOf(e, part);
  const heads = layout.parts.filter((p) => p.id === "cylinder-head" || p.id.startsWith("cylinder-head-"));
  const h = heads.find((p) => leanOf(e, p) === lean);
  const along = (p: Part) => {
    const c = local(e, p.center);
    return (c[1] - e.crank) * Math.cos(lean) + c[2] * Math.sin(lean);
  };
  k.with([0, 0, 0], () => {
    const build = () => (e.heavy ? injectorTop(k, part) : coil(k, part));
    if (!h) return void build();
    const seat = along(h) + h.size[1] * 0.425 - along(part);
    k.with([0, seat + part.size[0] * (e.heavy ? 0.5 : 0.45), 0], build);
  }, [lean, 0, 0]);
}

// A coil on its plug: the black body screwed to the cover, its connector
// towards the intake side, the boot down in the well.
function coil(k: Kit, part: Part): void {
  const [len, d] = part.size;
  k.with([0, 0, 0], () => {
    const y = -len * 0.45;
    // The base with the ear for its screw.
    k.finish(F.Black).with([0, y + len * 0.035, 0], () => k.plate(hull([...rect(d * 0.86, d * 0.86, d * 0.2), ...circle(d * 0.2, 12, d * 0.62, -d * 0.28)]), len * 0.07, "y", 0.0012));
    k.with([d * 0.62, y + len * 0.07, -d * 0.28], () => {
      k.finish(F.Brass).ring(d * 0.15, d * 0.09, len * 0.03, "y");
      k.with([0, len * 0.012, 0], () => k.finish(F.Steel).bolt(d * 0.115, "y"));
    });
    // The body with the core of the coil showing as a band.
    k.finish(F.Black).with([0, y + len * 0.235, 0], () => k.box(d * 0.8, len * 0.35, d * 0.74, d * 0.12));
    k.finish(F.Steel).with([0, y + len * 0.27, 0], () => k.box(d * 0.85, len * 0.13, d * 0.6, d * 0.05));
    k.finish(F.Black).with([0, y + len * 0.44, 0], () => k.box(d * 0.62, len * 0.09, d * 0.56, d * 0.06));
    for (const q of [-0.16, 0, 0.16]) k.with([q * d, y + len * 0.49, 0], () => k.box(d * 0.07, len * 0.03, d * 0.44, 0.0008));
    // The connector: socket, plug, the lock in the colour of the group.
    k.with([0, y + len * 0.26, d * 0.35], () => plug(k, (d / 0.045) * 0.92, true, F.Own), [0, -Math.PI / 2, 0]);
    // The stem and the rubber boot.
    k.finish(F.Black).turn([[y - len * 0.22, 0], [y - len * 0.22, d * 0.2], [y - len * 0.02, d * 0.24], [y, d * 0.24], [y, 0]], "y");
    const w = d * 0.235;
    const line: P2[] = [[y - len * 0.62, 0], [y - len * 0.62, w * 0.86], [y - len * 0.6, w * 0.95]];
    for (let i = 0; i < 4; i++) line.push([y - len * (0.56 - i * 0.075), w], [y - len * (0.54 - i * 0.075), w * 0.84], [y - len * (0.51 - i * 0.075), w * 0.84]);
    line.push([y - len * 0.26, w * 1.08], [y - len * 0.2, w * 1.08], [y - len * 0.19, 0]);
    k.finish(F.Rubber).turn(line, "y");
  });
}

// The head of a truck's injector: the hexagon body in its clamp, the
// solenoid, the plug and the fuel pipe.
function injectorTop(k: Kit, part: Part): void {
  const [len, d] = part.size;
  const y = -len * 0.5;
  k.finish(F.Steel).turn([[y - len * 0.5, 0], [y - len * 0.5, d * 0.12], [y - len * 0.3, d * 0.22], [y + len * 0.1, d * 0.27], [y + len * 0.1, d * 0.36], [y + len * 0.3, d * 0.36], [y + len * 0.3, 0]], "y");
  k.finish(F.Alu).turn([[y + len * 0.3, 0], [y + len * 0.3, d * 0.42], [y + len * 0.46, d * 0.42], [y + len * 0.46, 0]], "y", 6);
  k.finish(F.Black).turn([[y + len * 0.46, 0], [y + len * 0.46, d * 0.4], [y + len * 0.72, d * 0.4], [y + len * 0.8, d * 0.3], [y + len * 0.8, 0]], "y");
  k.with([0, y + len * 0.6, d * 0.32], () => plug(k, d / 0.05, true, F.Own), [0, -Math.PI / 2, 0]);
  // The clamp, held by one bolt.
  k.finish(F.Iron).with([-d * 0.55, y + len * 0.14, 0], () => k.box(d * 1.5, len * 0.1, d * 0.5, d * 0.06));
  k.with([-d * 0.98, y + len * 0.19, 0], () => k.finish(F.Steel).bolt(d * 0.17, "y"));
  k.finish(F.Steel).tube([[0, y + len * 0.36, -d * 0.3], [0, y + len * 0.36, -d * 0.95], [0, y + len * 0.05, -d * 1.25]], d * 0.08, d * 0.3);
  k.with([0, y + len * 0.36, -d * 0.52], () => k.turn([[-d * 0.14, 0], [-d * 0.14, d * 0.17], [d * 0.14, d * 0.17], [d * 0.14, 0]], "z", 6));
}

// --- Intake -------------------------------------------------------------------------

// A plenum along the engine, one runner per cylinder wound round it and over
// to the flange on the head.
function intakeManifold(k: Kit, e: Engine, part: Part, layout: CarLayout): void {
  const [A, H, W] = sizeIn(e, part);
  const c = local(e, part.center);
  const s = Math.min(1.4, H / 0.16);
  const heads = layout.parts.filter((p) => p.id === "cylinder-head" || p.id.startsWith("cylinder-head-"));
  const tb = layout.parts.find((p) => p.id === "throttle");
  const t = tb ? local(e, tb.center) : null;
  const end = t ? Math.sign(t[0] - c[0]) || 1 : 1;
  const metal: Finish = e.heavy || e.axis === "x" ? F.Cast : F.Black;
  // Between the banks of a V, runners go out to both sides.
  const valley = e.banks.length > 1 && Math.abs(c[2]) < W * 0.3;
  const rz = valley ? W * 0.26 : W * 0.3;
  const ry = H * 0.3;
  const pz = valley ? 0 : W * 0.03;
  const py = valley ? H * 0.12 : -H * 0.04;
  // The plenum stops short of the throttle and closes in on its bore.
  const stop = t ? Math.min(A / 2, Math.abs(t[0] - c[0]) - tb!.size[0] / 2 - 0.004) : A / 2;
  const bore: P2 = t ? [t[2] - c[2], t[1] - c[1]] : [pz, py];
  const br = tb ? tb.size[1] * 0.4 : 0.034;
  const oval = (a: number, b: number, z: number, y: number): P2[] => Array.from({ length: 28 }, (_, i): P2 => {
    const q = (i / 28) * Math.PI * 2;
    const [m, n] = [Math.cos(q), Math.sin(q)];
    return [z + a * Math.sign(m) * Math.abs(m) ** 0.8, y + b * Math.sign(n) * Math.abs(n) ** 0.8];
  });
  const far = -A / 2 + 0.002;
  const reach = Math.max(0.02, stop);
  k.finish(metal).with([0, 0, 0], () => {
    loft(k, "x", [
      [far, oval(rz * 0.6, ry * 0.7, pz, py)], [far + 0.003 * s, oval(rz * 0.82, ry * 0.86, pz, py)], [far + 0.01 * s, oval(rz * 0.96, ry * 0.97, pz, py)], [far + 0.02 * s, oval(rz, ry, pz, py)],
      [reach - 0.06 * s, oval(rz, ry, pz, py)], [reach - 0.03 * s, oval((rz + br) / 2, (ry + br) / 2, (pz + bore[0]) / 2, (py + bore[1]) / 2)], [reach - 0.008, oval(br, br, bore[0], bore[1])], [reach, oval(br, br, bore[0], bore[1])],
    ], 0.8);
    if (t) {
      const q = tb!.size[1] * 0.46;
      k.finish(e.heavy ? F.Cast : F.Black).with([reach - 0.005, bore[1], bore[0]], () => k.plate(rect(q * 2, q * 2, 0.014 * s), 0.01, "x", 0.0015));
    }
  }, [0, 0, 0], [end, 1, 1]);

  // The runners.
  const thick = Math.min(W * 0.2, 0.021 * s);
  for (const h of heads) {
    const b = bankOf(e, h);
    const hc = local(e, h.center);
    const hs = sizeIn(e, h);
    const out = valley ? Math.sign(b.lean) || 1 : 1;
    // The port face of this head, seen from the manifold.
    const [m, n] = [Math.cos(b.lean), Math.sin(b.lean)];
    const pv: P2 = [(valley ? -out : 1) * hs[2] * 0.5, hs[1] * (0.38 - 0.5)];
    const port: P2 = [hc[2] - c[2] + pv[0] * m + pv[1] * n, hc[1] - c[1] + pv[1] * m - pv[0] * n];
    const face: P2 = [(valley ? -out : 1) * m, -(valley ? -out : 1) * n];
    const pitch = b.xs.length > 1 ? (b.xs[b.xs.length - 1]! - b.xs[0]!) / (b.xs.length - 1) : A * 0.4;
    const width = Math.min(pitch * 0.46, 0.046 * s);
    const flangeT = 0.011 * s;
    // Across the port and the engine, also where the port looks straight up.
    const across: Vec3 = face[0] < 0 ? [0, -face[0], face[1]] : [0, face[0], -face[1]];
    const start = (d: number): P2 => [port[0] + face[0] * d, port[1] + face[1] * d];
    for (const x0 of b.xs) {
      const x = x0 - c[0];
      let path: P2[];
      if (valley) {
        const a = start(0.004);
        const q = start(0.05 * s);
        path = [[pz + out * rz * 0.3, py + ry * 0.9], [pz + out * rz * 1.4, py + ry * 1.05], [q[0], q[1] + 0.01], a];
        path = bend(path.map(([z, y]): Vec3 => [0, y, z]), 0.04 * s, 7).map((p): P2 => [p[2], p[1]]);
      } else {
        // Round the plenum from below over its outer side to the top.
        const [oz, oy] = [rz + thick * 0.42, ry + thick * 0.42];
        path = [];
        for (let i = 0; i <= 15; i++) {
          const q = -2.0 + (i / 15) * 3.75;
          path.push([pz + Math.cos(q) * oz, py + Math.sin(q) * oy]);
        }
        const a = start(0.004);
        const q = start(0.032 * s);
        const last = path[path.length - 1]!;
        const line = bend([last, [last[0] - 0.02 * s, last[1] + 0.001], [q[0], q[1] + 0.004 * s], a].map(([z, y]): Vec3 => [0, y, z]), 0.03 * s, 5).map((p): P2 => [p[2], p[1]]);
        path.push(...line.slice(1));
      }
      const pts = path.map(([z, y]): Vec3 => [x, y, z]);
      k.finish(metal);
      sweep(k, pts, rect(width, thick, thick * 0.46, 0, 0, 3), [1, 0, 0], (q) => (q > 0.85 ? [1, 1 + (q - 0.85) * 1.6] : [1, 1]));
      // A rib along the back of each runner.
      const back = pts.slice(3, Math.floor(pts.length * 0.8));
      sweep(k, back, strip(0.0035 * s, thick + 0.0075 * s), [1, 0, 0]);
      // Its flange on the head.
      aim(k, [x, ...([start(flangeT / 2)[1], start(flangeT / 2)[0]] as P2)], [0, face[1], face[0]], () => {
        const w2 = width / 2;
        k.finish(metal).plate(hull([...rect(width * 1.16, thick * 2.05, 0.007 * s, 0, 0, 2), ...circle(0.0085 * s, 12, w2 * 1.5, thick * 0.5), ...circle(0.0085 * s, 12, -w2 * 1.5, thick * 0.5)]), flangeT, "x", 0.0014);
        k.finish(F.Own).with([-flangeT / 2, 0, 0], () => k.plate(rect(width * 0.98, thick * 1.24, thick * 0.5, 0, 0, 3), 0.0022, "x", 0.0004));
        k.finish(F.Black).with([-flangeT / 2 - 0.0006, 0, 0], () => k.plate(rect(width * 0.84, thick * 0.92, thick * 0.4, 0, 0, 3), 0.0022, "x", 0));
        for (const z of [1, -1]) k.with([flangeT / 2, thick * 0.5, z * w2 * 1.5], () => {
          k.finish(F.Brass).ring(0.006 * s, 0.0035 * s, 0.002, "x", 0.0003);
          k.finish(F.Steel).bolt(0.0046 * s, "x");
        });
      }, across);
    }
    // The strip that joins the flanges.
    const f = start(flangeT * 0.42);
    const [xa, xb] = [b.xs[0]! - c[0], b.xs[b.xs.length - 1]! - c[0]];
    aim(k, [(xa + xb) / 2, f[1], f[0]], [0, face[1], face[0]], () => k.finish(metal).box(flangeT * 0.7, thick * 0.8, xb - xa, 0.002), across);
  }

  // The pressure sensor on top, the pod that moves the flaps at the far end,
  // the purge valve's pipe.
  const xs = runnersAt(e, c[0]);
  const gap = xs.length > 1 ? (xs[0]! + xs[1]!) / 2 : 0;
  k.with([gap, py + ry - 0.001, pz], () => {
    k.finish(metal).box(0.03 * s, 0.01 * s, 0.024 * s, 0.002);
    k.finish(F.Black).with([0, 0.01 * s, 0], () => k.box(0.022 * s, 0.012 * s, 0.019 * s, 0.002));
    k.with([0.004 * s, 0.013 * s, 0], () => k.with([0, 0, 0], () => plug(k, 0.72 * s), [0, 0.0, 0]));
    k.with([-0.018 * s, 0.004 * s, 0], () => k.finish(F.Steel).bolt(0.0034 * s, "y"));
  });
  if (!e.heavy) {
    k.with([-end * (A / 2 - 0.004), py - ry * 0.1, pz], () => {
      k.finish(F.Black).turn([[0, 0], [0, 0.021 * s], [0.007 * s, 0.024 * s], [0.012 * s, 0.024 * s], [0.02 * s, 0.018 * s], [0.02 * s, 0]], "x");
      k.finish(F.Steel).ring(0.0248 * s, 0.022 * s, 0.003 * s, "x", 0.0006);
      aim(k, [0.018 * s, 0.006 * s, 0], [1, 0, 0], () => neck(k, 0.0035 * s, 0.016 * s, F.Black));
    }, [0, end > 0 ? Math.PI : 0, 0]);
    // A bracket down to the block.
    const x = xs.length > 2 ? (xs[1]! + xs[2]!) / 2 : 0;
    if (!valley) {
      const wall = e.banks[0]!.half * 0.95 - c[2];
      k.finish(F.Steel);
      sweep(k, bend([[x, py - ry * 0.9, pz - 0.004], [x, -H * 0.5, pz - 0.006], [x, -H * 0.62, wall + 0.004], [x, -H * 0.82, wall + 0.002]], 0.012 * s), strip(0.018 * s, 0.003 * s), [1, 0, 0]);
      bolts(k, [[x, -H * 0.76, wall + 0.0035]], [0, 0, 1], 0.005 * s);
    }
  }
}

function runnersAt(e: Engine, cx: number): number[] {
  return e.banks[0]!.xs.map((x) => x - cx);
}

// The rail with its injectors reaching up into the head.
function fuelRail(k: Kit, e: Engine, part: Part, layout: CarLayout): void {
  const [len, d] = part.size;
  const c = local(e, part.center);
  const s = Math.min(1.4, d / 0.03);
  const r = d * 0.36;
  const away = (p: Part) => Math.hypot(local(e, p.center)[1] - c[1], local(e, p.center)[2] - c[2]);
  const at = layout.parts.filter((p) => p.id === "cylinder-head" || p.id.startsWith("cylinder-head-")).sort((p, q) => away(p) - away(q))[0];
  const xs = ((at ? bankOf(e, at) : e.banks[0]!).xs.map((x) => x - c[0])).filter((x) => Math.abs(x) < len / 2 + 0.002);
  k.finish(F.Steel).turn([[-len / 2, 0], [-len / 2, r * 0.7], [-len / 2 + 0.003, r], [len / 2 - 0.003, r], [len / 2, r * 0.7], [len / 2, 0]], "x");
  // End plug, pressure sensor, inlet.
  for (const q of [1, -1]) k.with([q * (len / 2 - 0.012), 0, 0], () => k.finish(F.Alu).cyl(r * 1.22, 0.02, "x"));
  k.with([len / 2 - 0.004, 0, 0], () => {
    k.finish(F.Steel).turn([[0, 0], [0, r * 1.15], [0.01 * s, r * 1.15], [0.01 * s, 0]], "x", 6);
    k.finish(F.Black).with([0.014 * s, 0, 0], () => k.cyl(r * 0.85, 0.012 * s, "x"));
    k.with([0.018 * s, 0, 0], () => plug(k, 0.68 * s));
  });
  const mids = xs.slice(1).map((x, i) => (x + xs[i]!) / 2);
  // The clamps that hold the rail.
  for (const x of mids) {
    k.finish(F.Alu).with([x, 0, 0], () => k.ring(r * 1.35, r * 0.98, 0.016 * s, "x"));
    k.finish(F.Alu).with([x, -r * 0.2, -r * 1.7], () => k.box(0.015 * s, r * 0.9, r * 1.7, 0.002));
    bolts(k, [[x, r * 0.25, -r * 1.9]], [0, 1, 0], 0.0042 * s);
  }
  if (mids.length > 0) {
    // The inlet with its union nut, the end of the pipe from the pump.
    aim(k, [mids[Math.floor(mids.length / 2)]! + 0.022 * s, 0, 0], [0, 0.2, 1], () => {
      k.finish(F.Alu).with([0.006, 0, 0], () => k.cyl(r * 0.8, 0.018 * s, "x"));
      k.finish(F.Steel).with([0.017 * s, 0, 0], () => k.turn([[0, 0], [0, r * 0.95], [0.012 * s, r * 0.95], [0.012 * s, 0]], "x", 6));
    });
  }
  if (!at) return;
  const h = local(e, at.center);
  const hs = sizeIn(e, at);
  // In a truck the pipes run on up to the injectors in the cover.
  // On a leaning bank the intake side is the one towards the other bank.
  const lean = leanOf(e, at);
  const [m, n] = [Math.cos(lean), Math.sin(lean)];
  const [down, over] = [-hs[1] * 0.4, (lean > 0 ? -1 : 1) * hs[2] * 0.46];
  const to: Vec3 = e.heavy ? [0, h[1] + hs[1] * 0.02 - c[1], h[2] + hs[2] * 0.47 - c[2]] : lean ? [0, h[1] + down * m - over * n - c[1], h[2] + down * n + over * m - c[2]] : [0, h[1] - hs[1] * 0.4 - c[1], h[2] + hs[2] * 0.46 - c[2]];
  const l = Math.hypot(to[1], to[2]);
  for (const x of xs) {
    if (e.heavy) {
      k.finish(F.Steel).with([x, r, 0], () => k.turn([[-0.002, 0], [-0.002, r * 0.85], [0.016 * s, r * 0.85], [0.016 * s, 0]], "y", 6));
      k.tube([[x, r, 0], [x, to[1] * 0.45, 0.006], [x, to[1], to[2] * 0.3], [x, to[1], to[2]]], 0.0042 * s, 0.03);
      k.finish(F.Alu).with([x, to[1], to[2] + 0.004], () => k.turn([[-0.004, 0], [-0.004, r * 0.8], [0.012 * s, r * 0.8], [0.012 * s, 0]], "z", 6));
      continue;
    }
    aim(k, [x, 0, 0], to, () => {
      const q = Math.min(1, l / 0.09);
      k.finish(F.Alu).turn([[0, 0], [0, 0.0105 * s], [r + 0.016 * q, 0.0105 * s], [r + 0.016 * q, 0]], "x");
      k.finish(F.Own).turn([[r + 0.016 * q, 0], [r + 0.016 * q, 0.0085 * s], [r + 0.0195 * q, 0.0085 * s], [r + 0.0195 * q, 0]], "x");
      k.finish(F.Black).turn([[r + 0.0195 * q, 0], [r + 0.0195 * q, 0.0092 * s], [r + 0.04 * q, 0.0092 * s], [r + 0.043 * q, 0.0078 * s], [r + 0.043 * q, 0]], "x");
      k.finish(F.Steel).turn([[r + 0.043 * q, 0], [r + 0.043 * q, 0.0072 * s], [l - 0.012, 0.0072 * s], [l - 0.01, 0.005 * s], [l, 0.005 * s], [l, 0]], "x");
      k.with([r + 0.03 * q, 0.007 * s, 0], () => plug(k, 0.62 * s, false), [0, 0, Math.PI / 2 - 0.35]);
    }, [0, 0.2, 1]);
  }
}

// The throttle body: flange, bore with the plate on its shaft, the motor
// that turns it.
function throttle(k: Kit, e: Engine, part: Part, layout: CarLayout): void {
  const [len, d] = part.size;
  const c = local(e, part.center);
  const m = layout.parts.find((p) => p.id === "intake-manifold");
  const to = m ? Math.sign(local(e, m.center)[0] - c[0]) || 1 : 1;
  const r = d * 0.345;
  const R = d * 0.42;
  const h = len / 2;
  // x here points from the manifold to the pipe.
  k.with([0, 0, 0], () => {
    k.finish(F.Alu).turn([[-h, r], [-h, R], [-h * 0.2, R], [h * 0.3, R], [h * 0.42, R * 0.98], [h * 0.8, R * 0.95], [h * 0.84, R * 1.02], [h * 0.95, R * 1.02], [h, R * 0.96], [h, r * 1.02], [h * 0.1, r], [-h, r]], "x", k.seg(R, 1.2));
    const q = d * 0.46;
    k.finish(F.Cast).with([-h + 0.006, 0, 0], () => k.plate(rect(q * 2, q * 2, 0.014), 0.012, "x", 0.0018, [circle(R * 0.98, 40)]));
    for (const y of [-1, 1]) for (const z of [-1, 1]) {
      k.finish(F.Cast).with([-h * 0.5, y * q * 0.8, z * q * 0.8], () => k.cyl(0.0078, h * 0.9, "x"));
      k.with([-h * 0.06, y * q * 0.8, z * q * 0.8], () => k.finish(F.Steel).bolt(0.0052, "x"));
    }
    k.finish(F.Rubber).with([-h + 0.0008, 0, 0], () => k.torus(r * 1.1, 0.0016, "x"));
    // The plate, a little open.
    k.finish(F.Brass).with([0, 0, 0], () => k.cyl(r * 0.985, 0.0026, "x", r * 0.985, 0.0004), [0, 0.32, 0]);
    k.finish(F.Steel).cyl(0.0042, r * 2.1, "y");
    for (const y of [-0.45, 0.45]) k.with([0.003, y * r, 0.001], () => k.bolt(0.0026, "x"), [0, 0.32, 0]);
    // Gear housing on one end of the shaft, the motor beside the bore.
    const z = R + 0.006;
    k.finish(F.Cast).with([0, 0, z * 0.86], () => k.box(len * 0.62, d * 0.62, 0.02, 0.005));
    k.finish(F.Black).with([0, -d * 0.04, z + 0.009], () => k.plate(hull([...circle(d * 0.22, 20, 0, d * 0.16), ...circle(d * 0.27, 20, 0, -d * 0.16)]), 0.017, "z", 0.004));
    for (const [x, y] of [[-0.2, 0.3], [0.2, 0.3], [-0.24, -0.32], [0.24, -0.32]] as const) k.with([x * d, y * d - d * 0.02, z + 0.0165], () => k.finish(F.Steel).bolt(0.0034, "z"));
    k.finish(F.Cast).with([0, -R - d * 0.1, z * 0.18], () => k.cyl(d * 0.17, d * 0.72, "z"));
    k.with([d * 0.02, -d * 0.24, z + 0.014], () => plug(k, 0.85), [0, -Math.PI / 2, 0]);
  }, [0, to > 0 ? Math.PI : 0, 0]);
}

// Where the pipe leaves a box: the face it goes through, and the point.
function exitOf(part: Part, layout: CarLayout, half: Vec3): { at: Vec3; dir: Vec3; r: number } | null {
  const pipe = layout.tubes.find((t) => t.id === "intake-pipe");
  if (!pipe || pipe.points.length < 2) return null;
  const [a, b] = [pipe.points[0]!, pipe.points[1]!];
  const d: Vec3 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
  void part;
  let axis = 0;
  let t = Infinity;
  for (let i = 0; i < 3; i++) {
    const q = Math.abs(d[i]!) > 1e-6 ? half[i]! / Math.abs(d[i]!) : Infinity;
    if (q < t) [t, axis] = [q, i];
  }
  if (!Number.isFinite(t)) return null;
  const dir: Vec3 = [0, 0, 0];
  dir[axis] = Math.sign(d[axis]!);
  return { at: [d[0] * t, d[1] * t, d[2] * t], dir, r: pipe.radius };
}

function airbox(k: Kit, part: Part, layout: CarLayout): void {
  if (part.shape === "cylinder") return canister(k, part, layout);
  const [X, Y, Z] = part.size;
  const seam = Y * 0.06;
  const plan = (l: number, w: number, r = 0.026): P2[] => rect(l, w, r, 0, 0, 5);
  const [x, z] = [X * 0.94, Z * 0.93];
  // The lower half with its ribs, the lid, the seam between them.
  k.finish(F.Black);
  loft(k, "y", [[-Y / 2, plan(x - 0.036, z - 0.036, 0.018)], [-Y / 2 + 0.003, plan(x - 0.026, z - 0.026, 0.02)], [-Y / 2 + 0.01, plan(x - 0.02, z - 0.02, 0.022)], [seam - 0.006, plan(x - 0.006, z - 0.006)]], 0.8);
  k.with([0, seam - 0.0045, 0], () => k.plate(plan(X, Z, 0.03), 0.007, "y", 0.0015));
  k.finish(F.Rubber).with([0, seam, 0], () => k.plate(plan(X - 0.006, Z - 0.006, 0.028), 0.003, "y", 0));
  k.finish(F.Black).with([0, seam + 0.0045, 0], () => k.plate(plan(X, Z, 0.03), 0.007, "y", 0.0015));
  const top = Y / 2 - 0.005;
  loft(k, "y", [[seam + 0.006, plan(x - 0.008, z - 0.008)], [top - 0.022, plan(x - 0.014, z - 0.014)], [top - 0.01, plan(x - 0.022, z - 0.022, 0.024)], [top - 0.003, plan(x - 0.036, z - 0.036, 0.02)], [top, plan(x - 0.052, z - 0.052, 0.014)]], 0.9);
  const nx = Math.max(4, Math.round(X / 0.034));
  for (let i = 0; i < nx; i++) {
    const at = ((i + 0.5) / nx - 0.5) * (x - 0.075);
    k.with([at, top, 0], () => k.box(0.005, 0.008, z - 0.07, 0.0018));
    for (const q of [1, -1]) k.with([at, (seam - Y / 2) / 2, q * (z / 2 - 0.0055)], () => k.box(0.0045, (seam + Y / 2) * 0.72, 0.008, 0.0015), [q * 0.1, 0, 0]);
  }
  for (const q of [1, -1]) k.with([0, top + 0.0005, q * (z / 2 - 0.034)], () => k.box(x - 0.07, 0.007, 0.005, 0.0018));
  // Spring clips over the seam.
  const clip = () => {
    k.finish(F.Steel);
    sweep(k, bend([[0.001, -0.02, 0], [0.008, -0.014, 0], [0.0095, 0.004, 0], [0.007, 0.016, 0], [0.0005, 0.02, 0], [-0.004, 0.015, 0]], 0.005, 3), strip(0.016, 0.0016), [0, 0, 1]);
    k.with([0.001, -0.02, 0], () => k.cyl(0.0024, 0.024, "z"));
    k.finish(F.Black).with([-0.002, -0.021, 0], () => k.box(0.006, 0.01, 0.028, 0.0015));
  };
  // With a turbo the clean air goes to the compressor: straight out of the
  // side towards it, or down and out below on an engine along the car.
  const block = layout.parts.find((p) => p.id === "engine");
  const turbo = layout.parts.find((p) => p.id === "turbo");
  const across = !!block && crossways(block);
  const e = turbo && block ? Math.sign(turbo.center[0] - block.center[0]) || 1 : 1;
  const below = !!turbo && !across;
  const out = turbo && across ? { at: [(e * X) / 2, 0, 0] as Vec3, dir: [e, 0, 0] as Vec3, r: 0.031 } : exitOf(part, layout, [X / 2, Y / 2, Z / 2]);
  for (const q of [-0.3, 0.3]) for (const side of [1, -1]) aim(k, [q * X, seam, side * (Z / 2 - 0.001)], [0, 0, side], clip);
  for (const side of [1, -1]) if (!out || out.dir[0] !== side) aim(k, [side * (X / 2 - 0.001), seam, 0], [side, 0, 0], clip);
  // The clean side: the pipe with the air mass meter in it.
  const face = out && out.dir[1] === 0 ? out : { at: [-X / 2, 0, 0] as Vec3, dir: [-1, 0, 0] as Vec3, r: 0.035 };
  const r = Math.min(face.r * 1.02, Y * 0.3);
  const limit = (v: number, half: number) => Math.max(-half + r + 0.012, Math.min(half - r - 0.012, v));
  const y = Y * 0.26 - 0.006;
  const at: Vec3 = face.dir[0] !== 0 ? [face.dir[0] * (X / 2 - (turbo ? 0.05 : 0.012)), turbo ? 0 : y - r * 0.35, limit(face.at[2], Z / 2)] : [limit(face.at[0], X / 2), y - r * 0.35, face.dir[2] * (Z / 2 - 0.012)];
  if (!below) aim(k, at, face.dir, () => {
    k.finish(F.Black).turn([[0, 0], [0, r * 1.32], [0.006, r * 1.3], [0.014, r * 1.06], [0.05, r * 1.04], [0.052, r * 1.12], [0.057, r * 1.12], [0.059, r], [0.066, r], [0.066, r * 0.86], [0.03, r * 0.86], [0.03, 0]], "x");
    k.with([0.033, r * 1.1, 0], () => {
      k.box(0.03, 0.014, 0.026, 0.002);
      k.with([0.004, 0.0085, 0], () => plug(k, 0.8), [0, Math.PI / 2, 0]);
      for (const z of [-0.009, 0.009]) k.with([-0.011, 0.007, z], () => k.finish(F.Steel).bolt(0.0024, "y"));
    });
    k.with([0.0625, 0, 0], () => clamp(k, r * 1.05, 0.008));
  });
  // The raw air duct on the far side, flat, open to the front.
  const snout: Vec3 = face.dir[0] > 0 ? [-1, 0, 0] : face.dir[0] < 0 ? [1, 0, 0] : [1, 0, 0];
  aim(k, [snout[0] * (X / 2 - 0.02), -Y * 0.22, 0], snout, () => {
    const w = Math.min(Z * 0.5, 0.1);
    const mouth = rect(w, Y * 0.3, 0.012, 0, 0, 4);
    k.finish(F.Black).with([0.018, 0, 0], () => k.plate(mouth, 0.036, "x", 0.002, [inset(mouth, 0.0035)]));
    k.finish(F.Rubber).with([0.012, 0, 0], () => k.plate(inset(mouth, 0.003), 0.004, "x", 0));
    k.finish(F.Black).with([0.032, 0, 0], () => k.plate(inset(mouth, -0.004), 0.006, "x", 0.0012, [inset(mouth, 0.0035)]));
  });
  // Rubber feet.
  for (const px of [-1, 1]) k.finish(F.Rubber).with([px * X * 0.3, -Y / 2 + 0.002, 0], () => k.cyl(0.011, 0.012, "y"));
}

// A truck's air filter: a round housing with a lid held by clips.
function canister(k: Kit, part: Part, layout: CarLayout): void {
  const [L, D] = part.size;
  const R = D / 2;
  const upright = part.axis === "y";
  const h = L / 2;
  const out = exitOf(part, layout, upright ? [R * 0.7, h, R * 0.7] : [h, R * 0.7, R * 0.7]);
  const build = () => {
    k.finish(F.Black).turn([[-h, 0], [-h, R * 0.78], [-h + 0.008, R * 0.86], [-h + 0.03, R * 0.9], [h * 0.36, R * 0.94], [h * 0.38, R * 0.985], [h * 0.44, R * 0.985], [h * 0.44, 0]], "x");
    const rings = Math.max(3, Math.round((L * 0.55) / 0.05));
    for (let i = 0; i < rings; i++) k.with([-h * 0.8 + (i / rings) * h * 1.1, 0, 0], () => k.ring(R * 0.935, R * 0.85, 0.01, "x"));
    k.finish(F.Rubber).with([h * 0.45, 0, 0], () => k.cyl(R * 0.975, 0.005, "x", R * 0.975, 0));
    // The lid with its star of ribs.
    k.finish(F.Black).turn([[h * 0.46, 0], [h * 0.46, R * 0.985], [h * 0.52, R * 0.985], [h * 0.54, R * 0.93], [h * 0.9, R * 0.88], [h * 0.98, R * 0.78], [h * 0.98, 0]], "x");
    k.round(12, "x", () => k.with([h * 0.985, R * 0.46, 0], () => k.box(0.008, R * 0.56, 0.008, 0.002)));
    k.with([h * 0.985, 0, 0], () => k.cyl(R * 0.2, 0.012, "x"));
    k.round(6, "x", () => {
      k.finish(F.Steel);
      sweep(k, bend([[h * 0.45 - 0.045, R * 0.95, 0], [h * 0.45 - 0.03, R + 0.004, 0], [h * 0.45 + 0.02, R + 0.004, 0], [h * 0.56, R * 0.95, 0]], 0.012, 3), strip(0.026, 0.0025), [0, 0, 1]);
      k.finish(F.Black).with([h * 0.45 - 0.044, R * 0.95, 0], () => k.box(0.018, 0.014, 0.04, 0.003));
    }, 0.26);
    // Holding bands and feet.
    for (const x of [-0.62, 0.05]) {
      k.finish(F.Steel).with([x * h, 0, 0], () => k.ring(R * 0.955, R * 0.9, 0.022, "x", 0.001));
      k.with([x * h, -R * 0.93, 0], () => k.box(0.03, 0.03, R * 0.9, 0.004));
    }
  };
  k.with([0, 0, 0], build, upright ? [0, 0, Math.PI / 2] : [0, 0, 0]);
  // The outlet to the turbocharger, and the raw air inlet.
  const pipe = (dir: Vec3, at: Vec3, r: number, sense: boolean) => aim(k, at, dir, () => {
    k.finish(F.Black).turn([[-0.05, 0], [-0.05, r * 1.25], [0.004, r * 1.2], [0.012, r], [0.05, r], [0.052, r * 1.07], [0.058, r * 1.07], [0.06, r], [0.075, r], [0.075, r * 0.88], [0.02, r * 0.88], [0.02, 0]], "x");
    k.with([0.067, 0, 0], () => clamp(k, r * 1.03, 0.011));
    if (sense) k.with([0.03, r, 0], () => sensor(k, 1.1), [0, 0, Math.PI / 2]);
  });
  const d = out?.dir ?? ([1, 0, 0] as Vec3);
  const r = out ? out.r : 0.05;
  if (upright) {
    pipe(d[1] !== 0 ? [0, 1, 0] : d, d[1] !== 0 ? [0, h * 0.94, 0] : [d[0] * R * 0.9, -h * 0.3, d[2] * R * 0.9], r, true);
    pipe([-1, 0, 0], [-R * 0.9, -h * 0.35, 0], r * 1.25, false);
  } else {
    pipe(d[0] !== 0 ? [-1, 0, 0] : d, d[0] !== 0 ? [-h * 0.97, 0, 0] : [-h * 0.4, d[1] * R * 0.9, d[2] * R * 0.9], r, true);
    pipe([0, 1, 0], [0.0, R * 0.88, 0], r * 1.25, false);
  }
}

// --- Alternator and starter -----------------------------------------------------------

// Two claw housings with slots, the stator pack between them, the winding
// behind the slots, the pulley on the side of the belt.
function alternator(k: Kit, e: Engine, part: Part): void {
  const [L, D] = part.size;
  const c = local(e, part.center);
  const s = D / 0.13;
  const R = D / 2;
  const sign = Math.abs(c[0] - L / 2 - e.belt) < Math.abs(c[0] + L / 2 - e.belt) ? -1 : 1;
  // x here points towards the pulley.
  const h = L / 2;
  k.with([0, 0, 0], () => {
    const pw = Math.min(0.024, 0.02 * s);
    const px = h - 0.011;
    const f = px - pw / 2 - 0.005 * s;
    const b = -h + 0.012 * s;
    const len = f - b;
    // The winding, seen through the slots, round a dark rotor.
    k.finish(F.Copper).turn([[b + len * 0.14, R * 0.3], [b + len * 0.14, R * 0.8], [b + len * 0.18, R * 0.87], [f - len * 0.17, R * 0.87], [f - len * 0.13, R * 0.8], [f - len * 0.13, R * 0.3]], "x");
    k.round(k.quality > 0.7 ? 30 : 18, "x", () => {
      for (const x of [b + len * 0.24, f - len * 0.23]) k.with([x, R * 0.862, 0], () => k.box(len * 0.13, R * 0.045, R * 0.07, 0), [0.35, 0, 0]);
    });
    k.finish(F.Iron).turn([[b + len * 0.1, 0], [b + len * 0.1, R * 0.62], [f - len * 0.1, R * 0.62], [f - len * 0.1, 0]], "x");
    // The stator pack.
    k.finish(F.Steel).with([(b + f) / 2 + len * 0.005, 0, 0], () => k.ring(R * 0.945, R * 0.8, len * 0.26, "x", 0.0008));
    for (const q of [-0.07, 0, 0.07]) k.with([(b + f) / 2 + len * 0.005 + q * len, 0, 0], () => k.ring(R * 0.955, R * 0.9, 0.0016, "x", 0));
    const shell = (from: number, to: number) => {
      // One half: rim at the stator, slotted wall, slotted face.
      const d = Math.sign(to - from);
      const depth = Math.abs(to - from);
      const at = (q: number) => from + d * depth * q;
      const line = (pts: P2[]) => (d > 0 ? pts : [...pts].reverse());
      k.finish(F.Cast).turn(line([[at(0), R * 0.86], [at(0), R], [at(0.22), R], [at(0.25), R * 0.965], [at(0.25), R * 0.86], [at(0), R * 0.86]]), "x");
      const n = 14;
      k.round(n, "x", () => {
        sweep(k, bend([[at(0.2), R * 0.925, 0], [at(0.86), R * 0.905, 0], [at(0.94), R * 0.78, 0], [at(0.96), R * 0.36, 0]], R * 0.14, 2), strip(R * 0.135, R * 0.09), [0, 0, 1]);
      });
      k.with([at(0.94), 0, 0], () => k.ring(R * 0.42, R * 0.12, depth * 0.14, "x"));
      k.with([at(0.9), 0, 0], () => k.ring(R * 0.9, R * 0.8, depth * 0.1, "x"));
    };
    const mid = (b + f) / 2;
    shell(mid + len * 0.13, f);
    shell(mid - len * 0.12, b);
    // The long bolts, the ears that hold it.
    k.round(4, "x", () => {
      k.finish(F.Cast).with([mid, R * 0.99, 0], () => {
        for (const q of [-0.27, 0.28]) k.with([q * len, 0, 0], () => k.cyl(R * 0.1, len * 0.3, "x"));
      });
      k.finish(F.Steel).with([mid, R * 0.99, 0], () => k.cyl(R * 0.045, len * 0.86, "x"));
      k.with([mid + len * 0.43, R * 0.99, 0], () => k.bolt(R * 0.07, "x"));
    }, 0.55);
    for (const a of [1, -1]) k.finish(F.Cast).with([f - len * 0.2, 0, 0], () => {
      k.with([0, R * 1.0, 0], () => {
        k.plate(hull([...circle(R * 0.2, 16, 0, R * 0.1), ...rect(R * 0.62, R * 0.1, 0.002, 0, -R * 0.12)]), len * 0.2, "x", 0.002, [circle(R * 0.085, 14, 0, R * 0.1)]);
        k.finish(F.Steel).with([0, R * 0.1, 0], () => k.ring(R * 0.11, R * 0.075, len * 0.24, "x"));
      });
    }, [a * 1.35, 0, 0]);
    // The back: regulator under a black cap, the plus terminal, the plug.
    k.finish(F.Black).turn([[-h, 0], [-h, R * 0.62], [-h + 0.004, R * 0.7], [b + 0.004, R * 0.74], [b + 0.004, 0]], "x");
    for (const q of [-0.3, 0, 0.3]) k.with([-h, q * R, 0], () => k.box(0.004, R * 0.07, R * 0.7, 0.001));
    k.with([-h + 0.004, R * 0.34, R * 0.62], () => {
      k.finish(F.Red).cyl(R * 0.15, 0.014 * s, "x");
      k.finish(F.Copper).with([-0.008 * s, 0, 0], () => k.cyl(R * 0.055, 0.012 * s, "x"));
      k.finish(F.Steel).with([-0.006 * s, 0, 0], () => k.turn([[-0.004 * s, 0], [-0.004 * s, R * 0.1], [0.002 * s, R * 0.1], [0.002 * s, 0]], "x", 6));
    });
    k.with([-h + 0.006 * s, -R * 0.52, -R * 0.36], () => plug(k, 0.8 * s, true, F.Own), [0, 0, -Math.PI / 2]);
    // The pulley with its freewheel.
    const r = D * 0.215;
    k.finish(F.Steel).with([px, 0, 0], () => {
      grooved(k, r, r * 0.5, pw, 5);
      k.turn([[-pw / 2, 0], [-pw / 2, r * 0.6], [pw * 0.28, r * 0.6], [pw * 0.28, 0]], "x");
      k.finish(F.Black).with([pw * 0.42, 0, 0], () => k.cyl(r * 0.52, pw * 0.3, "x"));
    });
  }, [0, sign < 0 ? Math.PI : 0, 0]);
}

// The starter: the motor, the solenoid riding on it, the nose with the
// pinion through the flange of the bell housing.
function starter(k: Kit, e: Engine, part: Part): void {
  const [L, D] = part.size;
  const c = local(e, part.center);
  const plane = -e.A / 2;
  const to = Math.abs(plane - c[0]) < 0.01 ? -1 : Math.sign(plane - c[0]);
  const s = D / 0.09;
  const h = L / 2;
  const r = D * 0.335;
  // x towards the pinion; the flange lies on the plane of the bell housing.
  const f = Math.max(-0.1 * L, Math.min(h * 0.72, Math.abs(plane - c[0]) < h ? Math.abs(plane - c[0]) - 0.006 : h * 0.55));
  k.with([0, 0, 0], () => {
    const y = -D * 0.1;
    k.with([0, y, 0], () => {
      k.finish(F.Black).turn([[-h, 0], [-h, r * 0.8], [-h + 0.004, r * 0.92], [-h + 0.02 * s, r * 0.96], [-h + 0.02 * s, 0]], "x");
      k.finish(F.Steel).turn([[-h + 0.018 * s, 0], [-h + 0.018 * s, r], [f - 0.03 * s, r], [f - 0.03 * s, 0]], "x");
      for (const x of [-h + 0.034 * s, f - 0.044 * s]) k.finish(F.Iron).with([x, 0, 0], () => k.ring(r * 1.02, r * 0.95, 0.003 * s, "x", 0.0005));
      k.round(2, "x", () => k.finish(F.Steel).with([(-h + f) / 2 - 0.004 * s, r * 1.02, 0], () => {
        k.cyl(0.0028 * s, h + f - 0.012 * s, "x");
        k.with([-(h + f) / 2 + 0.004 * s, 0, 0], () => k.with([0, 0, 0], () => k.bolt(0.0038 * s, "x"), [0, Math.PI, 0]));
      }), 1.25);
      k.with([-h, 0, 0], () => k.finish(F.Steel).with([0.0005, 0, 0], () => k.cyl(r * 0.28, 0.005 * s, "x")));
      // The drive end: cast nose, pinion in its window.
      k.finish(F.Cast).turn([[f - 0.034 * s, 0], [f - 0.034 * s, r * 1.04], [f - 0.012 * s, r * 1.08], [f, r * 0.98], [f + 0.006 * s, r * 0.8], [f + 0.01 * s, r * 0.72], [f + 0.01 * s, 0]], "x");
      const nose = h - f;
      if (nose > 0.02 * s) {
        k.finish(F.Steel).with([f + nose * 0.5, 0, 0], () => k.plate(gear(r * 0.56, r * 0.13, 11), Math.min(0.018 * s, nose * 0.5), "x", 0.0006));
        k.with([f + nose * 0.45, 0, 0], () => k.cyl(r * 0.2, nose * 1.05, "x"));
        k.finish(F.Cast).with([h - 0.004 * s, 0, 0], () => k.cyl(r * 0.36, 0.008 * s, "x"));
      }
      k.finish(F.Cast).with([f - 0.005 * s, 0, 0], () => k.plate(hull([...circle(r * 1.06, 24), ...circle(0.0105 * s, 12, r * 1.45, r * 0.35), ...circle(0.0105 * s, 12, -r * 1.45, -r * 0.35)]), 0.01 * s, "x", 0.0018));
      for (const q of [1, -1]) k.with([f - 0.01 * s, q * r * 0.35, q * r * 1.45], () => k.with([0, 0, 0], () => k.finish(F.Steel).bolt(0.0062 * s, "x"), [0, Math.PI, 0]));
    });
    // The solenoid with its terminals.
    const rs = D * 0.19;
    const back = -h + 0.045 * s;
    k.with([0, D * 0.31, 0], () => {
      k.finish(F.Steel).turn([[back, 0], [back, rs], [f - 0.026 * s, rs], [f - 0.026 * s, 0]], "x");
      k.finish(F.Cast).turn([[f - 0.028 * s, 0], [f - 0.028 * s, rs * 1.1], [f - 0.012 * s, rs * 1.05], [f - 0.002 * s, rs * 0.7], [f - 0.002 * s, 0]], "x");
      k.finish(F.Black).turn([[back - 0.014 * s, 0], [back - 0.014 * s, rs * 0.82], [back - 0.01 * s, rs * 0.94], [back, rs * 0.98], [back, 0]], "x");
      for (const [py, pz] of [[0.28, 0.38], [-0.3, 0.38]] as const) {
        k.finish(F.Copper).with([back - 0.02 * s, py * rs * 1.4, pz * rs], () => k.cyl(0.0032 * s, 0.018 * s, "x"));
        k.finish(F.Steel).with([back - 0.017 * s, py * rs * 1.4, pz * rs], () => k.turn([[-0.0025 * s, 0], [-0.0025 * s, 0.0055 * s], [0.0025 * s, 0.0055 * s], [0.0025 * s, 0]], "x", 6));
      }
      k.finish(F.Own).with([back - 0.018 * s, 0, -rs * 0.5], () => k.box(0.012 * s, 0.008 * s, 0.006 * s, 0.001));
      // The strap from the solenoid down to the motor.
      k.finish(F.Copper);
      sweep(k, bend([[back - 0.018 * s, -rs * 0.42, rs * 0.38], [back - 0.02 * s, -rs * 1.0, rs * 0.38], [back - 0.02 * s, -rs * 1.6, rs * 0.3]], 0.006 * s, 3), strip(0.008 * s, 0.0024 * s), [0, 0, 1]);
    });
    k.finish(F.Cast).with([f - 0.02 * s, D * 0.12, 0], () => k.box(0.02 * s, D * 0.3, D * 0.3, 0.004 * s));
  }, [0, to < 0 ? Math.PI : 0, 0]);
}

// --- Electric drive -------------------------------------------------------------------

// A drive unit: the finned stator housing, end shield, the reduction gear on
// the other end, cooling connections and the terminal box.
function driveMotor(k: Kit, part: Part): void {
  const [L, D] = part.size;
  const long = part.axis === "x";
  const R = D / 2;
  const h = L / 2;
  const s = Math.min(1.5, D / 0.28);
  k.with([0, 0, 0], () => {
    const split = h * 0.34;
    const r = R * 0.86;
    // The housing between two flanges, its cooling fins running round it.
    k.finish(F.Cast).turn([[-h * 0.86, 0], [-h * 0.86, r], [split, r], [split, 0]], "x");
    const fins = Math.max(6, Math.round((split + h * 0.7) / (0.013 * s)));
    for (let i = 0; i < fins; i++) {
      const x = -h * 0.72 + ((i + 0.5) / fins) * (split + h * 0.6);
      k.with([x, 0, 0], () => k.ring(r + 0.0095 * s, r - 0.002, 0.0046 * s, "x", 0.001));
    }
    for (const x of [-h * 0.8, split - 0.007 * s]) {
      k.finish(F.Cast).with([x, 0, 0], () => k.ring(R * 0.965, r * 0.9, 0.014 * s, "x", 0.002));
    }
    k.finish(F.Own).with([-h * 0.72, 0, 0], () => k.ring(R * 0.935, r * 0.95, 0.007 * s, "x", 0.001));
    // Pads along the housing that the fins run into.
    for (const a of [0.9, 2.3, 4.0, 5.4]) k.with([0, 0, 0], () => k.finish(F.Cast).with([(split - h * 0.8) / 2, r + 0.004 * s, 0], () => k.box(split + h * 0.72, 0.017 * s, 0.022 * s, 0.003 * s)), [a, 0, 0]);
    // The end shield with ribs, bearing cap and the position sensor.
    const dish: P2[] = [[-h, 0], [-h, R * 0.24], [-h * 0.985, R * 0.27], [-h * 0.95, R * 0.28], [-h * 0.93, R * 0.8], [-h * 0.9, R * 0.9], [-h * 0.84, R * 0.965], [-h * 0.81, R * 0.965], [-h * 0.81, 0]];
    k.finish(F.Alu).turn(dish, "x");
    k.round(10, "x", () => rib(k, [-h * 0.937, R * 0.27, 0], [-h * 0.925, R * 0.8, 0], [-1, 0, 0], 0.007 * s, 0.006 * s));
    k.round(10, "x", () => {
      k.finish(F.Alu).with([-h * 0.84, R * 0.95, 0], () => k.cyl(0.0105 * s, h * 0.09, "x"));
      k.with([-h * 0.885, R * 0.95, 0], () => k.with([0, 0, 0], () => k.finish(F.Steel).bolt(0.006 * s, "x"), [0, Math.PI, 0]));
    }, Math.PI / 10);
    k.round(4, "x", () => k.with([-h * 0.995, R * 0.19, 0], () => k.with([0, 0, 0], () => k.finish(F.Steel).bolt(0.0042 * s, "x"), [0, Math.PI, 0])), 0.4);
    aim(k, [-h * 0.94, R * 0.52, R * 0.2], [-1, 0, 0], () => {
      k.finish(F.Black).with([0.002, 0, 0], () => k.box(0.012 * s, 0.03 * s, 0.03 * s, 0.003));
      k.with([0.004 * s, 0, 0], () => plug(k, 0.75 * s, false), [0, 0, 0]);
    });

    // The reduction gear: motor shaft and differential side by side in one
    // housing, its two halves bolted together.
    const g = R * 0.985;
    const lobe = hull([...circle(R * 0.7, 40, R * 0.12, R * 0.26), ...circle(R * 0.62, 40, -R * 0.34, -R * 0.3)]).map(([z, y]): P2 => {
      const l = Math.hypot(z, y);
      return l > g ? [(z / l) * g, (y / l) * g] : [z, y];
    });
    const out = h * 0.9;
    k.finish(F.Cast);
    loft(k, "x", [[split - 0.002, inset(lobe, 0.006 * s)], [split + h * 0.18, inset(lobe, 0.006 * s)], [split + h * 0.36, inset(lobe, 0.008 * s)], [out - h * 0.1, inset(lobe, 0.014 * s)], [out - h * 0.03, inset(lobe, 0.022 * s)], [out, inset(lobe, 0.038 * s)]], 0.9);
    k.with([split + h * 0.2, 0, 0], () => k.plate(lobe, 0.018 * s, "x", 0.0022));
    k.finish(F.Black).with([split + h * 0.2, 0, 0], () => k.plate(inset(lobe, -0.0008), 0.0018, "x", 0));
    for (const [z, y] of spaced(inset(lobe, 0.009 * s), 12)) k.with([split + h * 0.2 + 0.009 * s, y, z], () => k.finish(F.Steel).bolt(0.0056 * s, "x"));
    // Bearing seats, ribs between them, the flange of the drive shaft.
    const seats: [number, number, number][] = [[R * 0.12, R * 0.26, R * 0.3], [-R * 0.34, -R * 0.3, R * 0.33]];
    for (const [z, y, q] of seats) {
      k.finish(F.Cast).with([out - 0.004, y, z], () => k.turn([[-0.02 * s, 0], [-0.02 * s, q * 1.05], [0.004 * s, q], [0.008 * s, q * 0.94], [0.008 * s, 0]], "x"));
      for (let i = 0; i < 8; i++) {
        const a = (i / 8) * Math.PI * 2 + 0.2;
        rib(k, [out, y + Math.sin(a) * q * 0.9, z + Math.cos(a) * q * 0.9], [out - h * 0.05, y + Math.sin(a) * q * 1.45, z + Math.cos(a) * q * 1.45], [1, 0, 0], 0.006 * s, 0.004 * s);
      }
    }
    k.with([out, seats[0]![1], seats[0]![0]], () => {
      k.finish(F.Alu).with([0.006 * s, 0, 0], () => k.cyl(R * 0.2, 0.008 * s, "x"));
      k.round(4, "x", () => k.with([0.01 * s, R * 0.15, 0], () => k.finish(F.Steel).bolt(0.004 * s, "x")));
    });
    k.with([out, seats[1]![1], seats[1]![0]], () => {
      k.finish(F.Rubber).with([0.006 * s, 0, 0], () => k.ring(R * 0.24, R * 0.12, 0.008 * s, "x"));
      k.finish(F.Steel).turn([[0, 0], [0, R * 0.12], [h * 0.08, R * 0.12], [h * 0.08, R * 0.2], [h * 0.1, R * 0.2], [h * 0.1, 0]], "x");
    });
    for (const [y, z, brass] of [[-R * 0.55, R * 0.05, true], [R * 0.02, R * 0.52, false]] as const) k.with([out - 0.004, y, z], () => {
      k.finish(F.Cast).cyl(0.014 * s, 0.018 * s, "x");
      k.finish(brass ? F.Brass : F.Steel).with([0.009 * s, 0, 0], () => k.bolt(0.0078 * s, "x"));
    });

    // Terminal box on top, its lid towards the inverter, three phase cables.
    const top = r + 0.004 * s;
    const box = Math.min(0.11 * s, L * 0.34);
    k.with([-h * 0.2, top, 0], () => {
      const tall = R * 1.36 - top;
      k.finish(F.Cast).with([0, tall / 2 - 0.004, 0], () => k.box(box, tall, 0.13 * s, 0.006 * s));
      k.finish(F.Alu).with([0, tall - 0.004, 0], () => k.box(box + 0.008 * s, 0.007 * s, 0.138 * s, 0.002));
      for (const x of [-1, 1]) for (const z of [-1, 0, 1]) k.with([x * box * 0.46, tall, z * 0.06 * s], () => k.finish(F.Steel).bolt(0.004 * s, "y"));
      for (const z of [-0.038, 0, 0.038]) k.with([box / 2, tall * 0.42, z * s], () => {
        k.finish(F.Black).with([0.004 * s, 0, 0], () => k.cyl(0.0145 * s, 0.012 * s, "x"));
        k.finish(F.Orange).tube([[0.006 * s, 0, 0], [0.034 * s, 0, 0], [0.046 * s, 0.03 * s, 0], [0.046 * s, 0.052 * s, 0]], 0.0098 * s, 0.018 * s);
      });
    });
    // Coolant in and out.
    for (const [x, a] of [[-h * 0.62, 0.62], [split - h * 0.16, 0.62]] as const) k.with([x, 0, 0], () => aim(k, [0, r, 0], [0, 1, 0], () => {
      k.finish(F.Cast).with([0.006, 0, 0], () => k.cyl(0.017 * s, 0.018 * s, "x"));
      k.with([0.012 * s, 0, 0], () => neck(k, 0.0105 * s, 0.034 * s, F.Alu));
    }), [a * (long ? 1 : 1), 0, 0]);
    // Feet for the rubber mounts.
    for (const z of [-1, 1]) k.with([-h * 0.5, -R * 0.72, z * R * 0.56], () => {
      k.finish(F.Cast).box(0.055 * s, 0.03 * s, 0.05 * s, 0.005 * s);
      k.with([0, -0.006 * s, z * 0.024 * s], () => {
        k.cyl(0.021 * s, 0.03 * s, "x");
        k.finish(F.Rubber).with([0, 0, 0], () => k.ring(0.0155 * s, 0.007 * s, 0.033 * s, "x"));
        k.finish(F.Steel).ring(0.0072 * s, 0.0045 * s, 0.037 * s, "x");
      });
    });
  }, long ? [0, 0, 0] : [0, -Math.PI / 2, 0]);
}

// The inverter: a cast tray with a ribbed lid, high voltage plugs in orange,
// the low voltage plug, coolant connections.
function inverter(k: Kit, part: Part, layout: CarLayout): void {
  const [X, Y, Z] = part.size;
  const motor = layout.parts.find((p) => p.id === part.id.replace("inverter", "motor"));
  const toMotor = motor ? Math.sign(motor.center[0] - part.center[0]) || 1 : 1;
  const s = Math.min(1.4, Y / 0.1);
  const plan = (d: number, r = 0.018): P2[] => rect(X - d, Z - d, r * s, 0, 0, 5);
  const seam = Y * 0.12;
  const top = Y / 2 - 0.008 * s;
  k.finish(F.Cast);
  loft(k, "y", [[-Y / 2, plan(0.04 * s, 0.012)], [-Y / 2 + 0.003, plan(0.03 * s, 0.014)], [-Y / 2 + 0.01 * s, plan(0.024 * s)], [seam - 0.004, plan(0.016 * s)]], 0.8);
  k.with([0, seam - 0.004 * s, 0], () => k.plate(plan(0, 0.02), 0.009 * s, "y", 0.0018));
  k.finish(F.Black).with([0, seam + 0.0012, 0], () => k.plate(plan(0.003, 0.02), 0.0022, "y", 0));
  k.finish(F.Alu).with([0, seam + 0.006 * s, 0], () => k.plate(plan(0, 0.02), 0.008 * s, "y", 0.0018));
  loft(k, "y", [[seam + 0.008 * s, plan(0.034 * s)], [top - 0.012 * s, plan(0.04 * s)], [top - 0.004 * s, plan(0.05 * s)], [top, plan(0.068 * s, 0.012)]], 0.9);
  for (const [x, z] of spaced(plan(0.018 * s), 16)) k.with([x, seam + 0.01 * s, z], () => k.finish(F.Steel).bolt(0.0046 * s, "y"));
  // Cooling ribs over the lid, leaving a panel for the warning plate.
  k.finish(F.Alu);
  const n = Math.max(7, Math.round((Z * 0.9) / (0.018 * s)));
  const panel = Z * 0.17;
  for (let i = 0; i < n; i++) {
    const z = ((i + 0.5) / n - 0.5) * (Z - 0.09 * s);
    const short = Math.abs(z) < panel;
    const len = X - 0.085 * s;
    const cut = short ? len * 0.5 : len;
    k.with([short ? -toMotor * len * 0.25 : 0, top + 0.002 * s, z], () => k.box(cut, 0.011 * s, 0.0052 * s, 0.0016 * s));
  }
  k.finish(F.Own).with([toMotor * X * 0.19, top + 0.001, 0], () => k.box(X * 0.27, 0.0036, panel * 1.7, 0.0015));
  k.finish(F.Black).with([toMotor * X * 0.19, top + 0.003, 0], () => k.plate(fillet([[-0.017 * s, -0.016 * s], [0.017 * s, 0], [-0.017 * s, 0.016 * s]], 0.003 * s), 0.0016, "y", 0));
  // Vertical ribs round the tray.
  k.finish(F.Cast);
  const side = (at: Vec3, turn: number, count: number, width: number) => k.with(at, () => {
    for (let i = 0; i < count; i++) k.with([((i + 0.5) / count - 0.5) * width, 0, 0], () => k.box(0.005 * s, Y * 0.42, 0.012 * s, 0.0015));
  }, [0, turn, 0]);
  side([0, -Y * 0.15, -(Z / 2 - 0.0115 * s)], 0, 7, X * 0.86);
  side([-toMotor * (X / 2 - 0.0115 * s), -Y * 0.15, 0], Math.PI / 2, 9, Z * 0.86);

  // The high voltage plugs from the battery on the left, the three phases
  // down to the motor.
  const hv = (r: number) => {
    k.finish(F.Alu).with([0.002, 0, 0], () => k.box(0.012 * s, r * 2.7, r * 2.7, 0.003));
    for (const q of [1, -1]) k.with([0.008 * s, q * r * 1.08, q * r * 1.08], () => k.finish(F.Steel).bolt(0.0032 * s, "x"));
    k.finish(F.Orange).turn([[0.006 * s, 0], [0.006 * s, r * 0.98], [0.016 * s, r * 0.98], [0.018 * s, r * 1.12], [0.03 * s, r * 1.12], [0.034 * s, r * 0.95], [0.044 * s, r * 0.8], [0.044 * s, 0]], "x");
    k.with([0.024 * s, r * 1.08, 0], () => k.box(0.02 * s, 0.007 * s, r * 0.9, 0.0015));
    k.finish(F.Black).with([0.024 * s, r * 1.08 + 0.004 * s, 0], () => k.box(0.012 * s, 0.003 * s, r * 0.5, 0.0008));
  };
  const r = Math.min(0.0145 * s, Y * 0.17);
  for (const x of [-0.024, 0.024]) aim(k, [toMotor * X * 0.12 + x * s, -Y * 0.16, Z / 2 - 0.012 * s], [0, 0, 1], () => {
    hv(r);
    k.finish(F.Orange).tube([[0.04 * s, 0, 0], [0.058 * s, 0, 0], [0.066 * s, -0.022 * s, 0]], r * 0.62, 0.012 * s);
  });
  for (const z of [-0.042, 0, 0.042]) aim(k, [toMotor * (X / 2 - 0.012 * s), -Y * 0.16, z * s], [toMotor, 0, 0], () => {
    hv(r * 0.95);
    k.finish(F.Orange).tube([[0.04 * s, 0, 0], [0.052 * s, 0, 0], [0.058 * s, -0.03 * s, 0]], r * 0.6, 0.012 * s);
  });
  // Low voltage plug and coolant.
  aim(k, [-toMotor * X * 0.3, -Y * 0.14, Z / 2 - 0.012 * s], [0, 0, 1], () => {
    k.finish(F.Black).with([0.008 * s, 0, 0], () => k.box(0.02 * s, 0.034 * s, 0.052 * s, 0.003));
    k.with([0.024 * s, 0, 0], () => k.box(0.018 * s, 0.028 * s, 0.045 * s, 0.004));
    k.finish(F.Light).with([0.024 * s, 0.015 * s, 0], () => k.box(0.012 * s, 0.004 * s, 0.03 * s, 0.001));
    k.finish(F.Rubber).tube([[0.032 * s, 0, 0], [0.046 * s, 0, 0], [0.054 * s, -0.024 * s, 0]], 0.008 * s, 0.014 * s);
  });
  for (const x of [-0.24, 0.12]) aim(k, [toMotor * x * X, -Y * 0.18, -(Z / 2 - 0.014 * s)], [0, 0, -1], () => {
    k.finish(F.Cast).with([0.004, 0, 0], () => k.cyl(0.0165 * s, 0.016 * s, "x"));
    k.with([0.008 * s, 0, 0], () => neck(k, 0.0105 * s, 0.034 * s, F.Alu));
  });
  // Feet.
  for (const x of [-1, 1]) for (const z of [-1, 1]) k.with([x * X * 0.36, -Y / 2 + 0.004 * s, z * (Z / 2 - 0.006 * s)], () => {
    k.finish(F.Cast).plate(hull([...circle(0.012 * s, 14, 0, z * 0.005 * s), ...rect(0.036 * s, 0.01 * s, 0.002, 0, -z * 0.012 * s)]), 0.009 * s, "y", 0.0015);
    k.with([0, 0.0045 * s, z * 0.005 * s], () => k.finish(F.Steel).bolt(0.0058 * s, "y"));
  });
}

// --- Motorcycles ----------------------------------------------------------------------

function motoPart(k: Kit, part: Part, layout: CarLayout): boolean {
  const id = part.id;
  const is = (name: string) => id === name || id.startsWith(`${name}-`);
  const air = layout.moto ? !layout.moto.liquid : false;
  if (id === "engine") motoCase(k, part, layout, air);
  else if (is("cylinder-head")) motoHead(k, part, layout, air);
  else if (is("cylinder")) motoBarrel(k, part, layout, air);
  else if (is("coil")) coil(k, part);
  else if (is("throttle")) motoThrottle(k, part, layout);
  else if (is("fuel-rail")) motoRail(k, part, layout);
  else if (id === "airbox") motoAirbox(k, part, layout);
  else if (id === "alternator") motoAlternator(k, part);
  else if (id === "starter") motoStarter(k, part);
  else return false;
  return true;
}

// The crankcase: two halves, the clutch cover on the right, the left side
// free for the alternator, the sump with its fins below.
function motoCase(k: Kit, part: Part, layout: CarLayout, air: boolean): void {
  const [X, Y, Z] = part.size;
  const boxer = layout.moto?.engine === "boxer";
  const s = Math.min(1.3, Y / 0.26);
  const [hx, hy, hz] = [X / 2, Y / 2, Z / 2];
  const right = -hz + (boxer ? 0.012 : 0.042) * s;
  const left = hz - 0.008 * s;
  // Seen from the side: round the crankshaft in front, up to the cylinders,
  // down to the sump.
  const line = fillet(boxer
    ? [[-hx * 0.96, -hy * 0.55], [-hx * 0.6, -hy * 0.7], [hx * 0.55, -hy * 0.7], [hx * 0.92, -hy * 0.35], [hx * 0.92, hy * 0.7], [hx * 0.5, hy * 0.98], [-hx * 0.7, hy * 0.9], [-hx * 0.96, hy * 0.5]]
    : [[-hx * 0.98, -hy * 0.5], [-hx * 0.62, -hy * 0.72], [hx * 0.5, -hy * 0.72], [hx * 0.9, -hy * 0.42], [hx * 0.98, hy * 0.18], [hx * 0.72, hy * 0.72], [hx * 0.2, hy * 0.99], [-hx * 0.5, hy * 0.86], [-hx * 0.98, hy * 0.5]], 0.034 * s, 6);
  k.finish(F.Cast);
  cast(k, "z", right, left, line, 0.007 * s);
  // The joint of the halves with its bolts.
  const seam = boxer ? 0 : (right + left) / 2;
  const lip = inset(line, -0.0035 * s);
  k.with([0, 0, seam], () => k.plate(lip, 0.013 * s, "z", 0.0018));
  k.finish(F.Black).with([0, 0, seam], () => k.plate(inset(lip, -0.0006), 0.0014, "z", 0));
  // Ribs on the front and the back of the case.
  k.finish(F.Cast);
  const across = Math.max(3, Math.round((left - right) / (0.032 * s)));
  for (let i = 0; i < across; i++) {
    const z = right + ((i + 0.5) / across) * (left - right);
    if (Math.abs(z - seam) < 0.012 * s) continue;
    rib(k, [hx * 0.915, -hy * 0.34, z], [hx * 0.975, hy * 0.14, z], [1, 0, 0], 0.005 * s, 0.006 * s);
    rib(k, [-hx * 0.975, -hy * 0.4, z], [-hx * 0.975, hy * 0.42, z], [-1, 0, 0], 0.005 * s, 0.005 * s);
  }
  // The sump: narrower, finned, with the drain plug.
  const sump = (left - right) * 0.78;
  const sz = (left + right) / 2;
  const plan = (l: number, w: number): P2[] => rect(l, w, 0.02 * s, -hx * 0.06, sz, 5);
  loft(k, "y", [[-hy * 0.66, plan(X * 0.6, sump)], [-hy * 0.86, plan(X * 0.55, sump * 0.95)], [-hy * 0.96, plan(X * 0.5, sump * 0.88)], [-hy, plan(X * 0.44, sump * 0.76)]], 0.8);
  k.with([0, -hy * 0.71, 0], () => k.plate(rect(X * 0.66, sump + 0.016 * s, 0.022 * s, -hx * 0.06, sz, 5), 0.009 * s, "y", 0.0015));
  bolts(k, spaced(rect(X * 0.66 - 0.012 * s, sump + 0.004 * s, 0.018 * s, -hx * 0.06, sz, 5), 14).map(([x, z]): Vec3 => [x, -hy * 0.71 - 0.0045 * s, z]), [0, -1, 0], 0.0034 * s);
  k.finish(F.Cast);
  for (let i = 0; i < 7; i++) k.with([-hx * 0.06 + (i - 3) * X * 0.066, -hy * 0.965, sz], () => k.box(0.0045 * s, 0.016 * s, sump * 0.84, 0.0014));
  aim(k, [-X * 0.31, -hy * 0.86, sz], [-1, -0.2, 0], () => {
    k.finish(F.Cast).cyl(0.014 * s, 0.018 * s, "x");
    k.finish(F.Copper).with([0.0095 * s, 0, 0], () => k.cyl(0.0105 * s, 0.0016, "x", 0.0105 * s, 0));
    k.with([0.01 * s, 0, 0], () => k.finish(F.Steel).bolt(0.0078 * s, "x"));
  });
  // The oil filter in front, low down.
  if (!boxer) aim(k, [hx * 0.72, -hy * 0.52, sz - sump * 0.18], [1, -0.18, 0], () => {
    k.finish(F.Cast).with([0, 0, 0], () => k.cyl(0.038 * s, 0.02 * s, "x"));
    k.finish(F.Own).turn([[0.008 * s, 0], [0.008 * s, 0.031 * s], [0.011 * s, 0.033 * s], [0.05 * s, 0.033 * s], [0.056 * s, 0.029 * s], [0.057 * s, 0.012 * s], [0.057 * s, 0]], "x");
    k.round(14, "x", () => k.with([0.049 * s, 0.0325 * s, 0], () => k.box(0.013 * s, 0.0024 * s, 0.004 * s, 0.0008)));
  });

  if (boxer) {
    // Front cover over the timing drive, faces for the two cylinders.
    k.finish(F.Alu).with([hx * 0.93, hy * 0.18, 0], () => k.plate(rect(Z * 0.86, Y * 0.68, 0.045 * s, 0, 0, 6), 0.024 * s, "x", 0.005));
    bolts(k, spaced(rect(Z * 0.8, Y * 0.62, 0.04 * s, 0, hy * 0.18, 6), 12).map(([z, y]): Vec3 => [hx * 0.93 + 0.012 * s, y, z]), [1, 0, 0], 0.0042 * s);
    for (const side of [1, -1]) {
      k.finish(F.Cast).with([0.06, 0.04, side * (hz - 0.004 * s)], () => k.plate(rect(0.165 * s, 0.155 * s, 0.03 * s, 0, 0, 5), 0.02 * s, "z", 0.003));
      k.finish(F.Black).with([0.06, 0.04, side * (hz + 0.0065 * s)], () => k.plate(rect(0.158 * s, 0.148 * s, 0.028 * s, 0, 0, 5), 0.0016, "z", 0));
      for (let i = 0; i < 4; i++) rib(k, [-hx * (0.3 + i * 0.15), -hy * 0.5, side * (left - 0.004)], [-hx * (0.3 + i * 0.15), hy * 0.55, side * (left - 0.004)], [0, 0, side], 0.005 * s, 0.006 * s);
    }
    return;
  }
  // The clutch cover: a round lid with a raised disc, its screws and the
  // lever that lifts the clutch.
  const rc = Math.min(hy * 0.72, hx * 0.56);
  const [cx, cy] = [-hx * 0.36, -hy * 0.02];
  const rk = Math.min(hy * 0.46, hx * 0.4);
  const [kx, ky] = [hx * 0.48, hy * 0.02];
  const outline = hull([...circle(rc, 44, cx, cy), ...circle(rk, 32, kx, ky)]);
  k.finish(F.Alu).with([0, 0, right - 0.007 * s], () => k.plate(outline, 0.016 * s, "z", 0.003));
  for (const [x, y] of spaced(inset(outline, 0.008 * s), 12, 0.3)) k.with([x, y, right - 0.015 * s], () => k.with([0, 0, 0], () => k.finish(F.Steel).bolt(0.0042 * s, "z"), [Math.PI, 0, 0]));
  k.with([cx, cy, right - 0.014 * s], () => {
    const deep = right - 0.014 * s + hz;
    k.finish(F.Cast).turn([[-0.001, 0], [-0.001, rc * 0.8], [deep * 0.5, rc * 0.78], [deep * 0.8, rc * 0.72], [deep * 0.92, rc * 0.62], [deep * 0.92, rc * 0.5], [deep * 0.78, rc * 0.46], [deep * 0.78, rc * 0.14], [deep, rc * 0.12], [deep, 0]], "z");
    k.round(6, "z", () => k.with([rc * 0.56, 0, deep * 0.92], () => k.finish(F.Steel).bolt(0.0036 * s, "z")));
    k.round(9, "z", () => k.finish(F.Cast).with([rc * 0.3, 0, deep * 0.8], () => k.box(rc * 0.3, 0.004 * s, 0.004 * s, 0.001)));
  }, [Math.PI, 0, 0]);
  k.with([kx, ky, right - 0.014 * s], () => {
    k.finish(F.Alu).turn([[-0.001, 0], [-0.001, rk * 0.72], [0.008 * s, rk * 0.68], [0.011 * s, rk * 0.56], [0.011 * s, 0]], "z");
    k.finish(F.Steel).with([0, 0, 0.011 * s], () => k.turn([[0, 0], [0, rk * 0.24], [0.004 * s, rk * 0.22], [0.004 * s, 0]], "z", 6));
  }, [Math.PI, 0, 0]);
  // Oil filler and sight glass.
  aim(k, [cx + rc * 0.5, hy * 0.62, right + 0.004], [0, 0.6, -1], () => {
    k.finish(F.Cast).cyl(0.017 * s, 0.026 * s, "x");
    k.finish(F.Black).with([0.018 * s, 0, 0], () => k.plate(gear(0.0165 * s, 0.0016 * s, 12), 0.011 * s, "x", 0.001));
    k.with([0.026 * s, 0, 0], () => k.box(0.008 * s, 0.024 * s, 0.005 * s, 0.0015));
  });
  k.with([kx - rk * 0.15, -hy * 0.5, right - 0.014 * s], () => {
    k.finish(F.Alu).ring(0.013 * s, 0.009 * s, 0.006 * s, "z");
    k.finish(F.Brass).cyl(0.0092 * s, 0.003 * s, "z");
  });
  // A coolant pump where the lower hose arrives.
  const hose = layout.tubes.find((t) => t.id === "hose-lower");
  if (!air && hose) {
    const e = hose.points[hose.points.length - 1]!;
    const p = hose.points[hose.points.length - 2]!;
    const at: Vec3 = [e[0] - part.center[0], e[1] - part.center[1], e[2] - part.center[2]];
    const d: Vec3 = [p[0] - e[0], p[1] - e[1], p[2] - e[2]];
    k.finish(F.Cast).with([at[0], at[1], Math.min(at[2], right + 0.01)], () => k.cyl(0.03 * s, 0.03 * s, "z"));
    aim(k, at, d, () => neck(k, hose.radius * 0.92, 0.055 * s));
  }
}

// The cylinders of a bank: an air-cooled barrel with deep fins, or a water
// jacket with a few ribs.
function motoBarrel(k: Kit, part: Part, layout: CarLayout, air: boolean): void {
  const single = part.shape === "cylinder";
  const lying = part.axis === "z";
  const [len, wx, wz] = single ? [part.size[0], part.size[1], part.size[1]] : [part.size[1], part.size[0], part.size[2]];
  const boxer = lying;
  const side = lying ? Math.sign(part.center[2]) || 1 : 1;
  const h = len / 2;
  void layout;
  k.with([0, 0, 0], () => {
    const bore = single ? wx * 0.8 : wx - 0.03;
    const plan = (grow: number): P2[] => (single ? rect(bore + grow * 2, bore + grow * 2, bore * 0.36, 0, 0, 6) : rect(bore + grow * 2, wz - 0.03 + grow * 2, bore * 0.34, 0, 0, 6));
    const out = (wx - bore) / 2;
    // From where the barrel leaves the case.
    const foot = boxer ? -h + 0.004 : -h * 0.62;
    k.finish(F.Cast);
    cast(k, "y", -h, h - 0.002, plan(air || boxer ? -0.004 : 0.004), 0.002);
    k.with([0, foot + 0.005, 0], () => k.plate(plan(out), 0.01, "y", 0.0016));
    k.finish(F.Black).with([0, foot - 0.0008, 0], () => k.plate(plan(out - 0.002), 0.0016, "y", 0));
    k.finish(F.Cast).with([0, h - 0.005, 0], () => k.plate(plan(out), 0.008, "y", 0.0014));
    if (air || boxer) {
      const n = Math.max(5, Math.round((h - 0.012 - foot - 0.016) / 0.0098));
      for (let i = 0; i < n; i++) {
        const t = (i + 0.5) / n;
        k.with([0, foot + 0.013 + t * (h - 0.012 - foot - 0.013), 0], () => k.plate(plan(out + 0.007 + 0.006 * Math.sin(t * 2.6)), 0.0034, "y", 0.0011));
      }
    } else {
      // Two ribs round the jacket, bosses for the studs at the corners.
      for (const t of [0.36, 0.66]) k.with([0, foot + (h - foot) * t, 0], () => k.plate(plan(0.0095), 0.0046, "y", 0.0012));
      for (const x of [-1, 1]) for (const z of [-1, 1]) k.with([x * (bore / 2 - 0.004), (foot + h) / 2, z * ((single ? bore : wz - 0.03) / 2 - 0.004)], () => k.cyl(0.0105, h - foot - 0.01, "y"));
      aim(k, [bore / 2, foot + (h - foot) * 0.5, 0], [1, 0, 0], () => corePlug(k, 0.012));
    }
    // The studs of the foot.
    for (const x of [-1, 1]) for (const z of [-1, 1]) k.with([x * (bore / 2 + out * 0.4), foot + 0.01, z * ((single ? bore : wz - 0.03) / 2 + out * 0.4)], () => k.finish(F.Steel).bolt(0.0042, "y"));
  }, lying ? [(side * Math.PI) / 2, 0, 0] : [0, 0, 0]);
}

// The head with its cam cover, exhaust port on the outer side, intake on
// the other.
function motoHead(k: Kit, part: Part, layout: CarLayout, air: boolean): void {
  // A boxer's heads lie on the outer ends of the cylinders.
  const boxer = part.size[2] < part.size[1];
  const side = boxer ? Math.sign(part.center[2]) || 1 : 1;
  const [X, H, W] = boxer ? [part.size[0], part.size[2], part.size[1]] : part.size;
  const tilt = part.tilt ?? 0;
  const out = boxer || tilt <= 0 ? 1 : -1;
  const barrel = layout.parts.find((p) => p.id === part.id.replace("cylinder-head", "cylinder"));
  // The cylinders under this head, from its coils.
  const zs = boxer ? [0] : layout.parts.filter((p) => p.id.startsWith("coil-") && Math.abs((p.tilt ?? 0) - tilt) < 0.01).map((p) => p.center[2] - part.center[2]);
  if (zs.length === 0) zs.push(0);
  void barrel;
  k.with([0, 0, 0], () => {
    const y0 = -H / 2;
    const at = (f: number) => y0 + H * f;
    const plan = (dx: number, dz: number, r = 0.018): P2[] => rect(X - dx, W - dz, r, 0, 0, 5);
    k.finish(F.Steel).with([0, y0 + 0.001, 0], () => k.plate(plan(0.018, 0.012), 0.002, "y", 0.0003));
    k.finish(F.Cast);
    if (air || boxer) {
      cast(k, "y", y0 + 0.002, at(0.56), plan(0.034, 0.028), 0.002);
      const n = boxer ? 4 : 5;
      for (let i = 0; i < n; i++) k.with([0, at(0.09 + i * (0.44 / n)), 0], () => k.plate(plan(0.002, 0.0), 0.0036, "y", 0.0011));
    } else {
      cast(k, "y", y0 + 0.002, at(0.56), plan(0.022, 0.014), 0.004);
      k.with([0, at(0.1), 0], () => k.plate(plan(0.012, 0.004), H * 0.1, "y", 0.0015));
    }
    k.with([0, at(0.57), 0], () => k.plate(plan(0.01, 0.004), H * 0.08, "y", 0.0015));
    // The cover, rounded over the camshafts, with its screws.
    k.finish(F.Black).with([0, at(0.62), 0], () => k.plate(plan(0.012, 0.006), 0.0022, "y", 0));
    k.finish(F.Alu);
    const wide = X * 0.46;
    const hump: P2[] = [[wide, at(0.63)], [wide * 0.96, at(0.8)], [wide * 0.66, at(0.99)], [wide * 0.3, at(0.99)], [wide * 0.2, at(0.92)]];
    const section = fillet([...hump, ...[...hump].reverse().map(([x, y]): P2 => [-x, y])], [0.001, 0.014, 0.012, 0.006, 0.006, 0.006, 0.006, 0.012, 0.014, 0.001], 5);
    const inner = (d: number) => inset(section, d).map(([x, y]): P2 => [x, Math.max(at(0.63), y)]);
    const w = W / 2 - 0.006;
    loft(k, "z", [[-w, inner(0.008)], [-w + 0.0015, inner(0.0035)], [-w + 0.004, inner(0.001)], [-w + 0.008, section], [w - 0.008, section], [w - 0.004, inner(0.001)], [w - 0.0015, inner(0.0035)], [w, inner(0.008)]], 0.9);
    const rows = Math.max(2, zs.length + 1);
    for (let i = 0; i < rows; i++) {
      const z = ((i + 0.5) / rows - 0.5) * (W - 0.012);
      for (const x of [-1, 1]) {
        k.finish(F.Alu).with([x * X * 0.452, at(0.68), z], () => k.cyl(0.0078, H * 0.16, "y"));
        k.with([x * X * 0.452, at(0.76), z], () => k.finish(F.Steel).bolt(0.0038, "y"));
      }
    }
    for (const x of [-1, 1]) for (const q of [-0.05, 0.05]) k.finish(F.Alu).with([x * X * (0.225 + q), at(0.99), 0], () => k.box(0.004, 0.0036, W - 0.05, 0.001));
    // Round caps on the ends of the camshafts.
    for (const x of [-1, 1]) for (const z of [-1, 1]) k.finish(F.Black).with([x * X * 0.22, at(0.62), z * (W / 2 - 0.004)], () => k.cyl(0.014, 0.008, "z"));
    // Ports and wells.
    const pitch = zs.length > 1 ? Math.abs(zs[1]! - zs[0]!) : 0.09;
    const r = Math.min(0.021, pitch * 0.32);
    for (const z of zs) {
      k.finish(F.Black).with([0, at(0.95), z], () => k.ring(Math.min(0.018, pitch * 0.3), 0.009, H * 0.1, "y"));
      aim(k, [out * (X / 2 - 0.018), at(0.28), z], [out, -0.25, 0], () => {
        k.finish(F.Cast).turn([[0, 0], [0, r * 1.25], [0.02, r * 1.15], [0.021, r * 0.8], [0.008, r * 0.78], [0.008, 0]], "x");
        for (const q of [-1, 1]) k.finish(F.Steel).with([0.022, 0, q * r * 1.18], () => k.cyl(0.003, 0.022, "x"));
      });
      aim(k, [-out * (X / 2 - 0.02), at(0.36), z], [-out, 0.55, 0], () => {
        k.finish(F.Cast).cyl(r * 1.12, 0.03, "x");
        k.finish(F.Rubber).with([0.02, 0, 0], () => k.ring(r * 1.08, r * 0.82, 0.024, "x"));
        k.with([0.024, 0, 0], () => clamp(k, r * 1.1, 0.006));
      });
    }
  }, boxer ? [(side * Math.PI) / 2, 0, 0] : [0, 0, 0]);
}

// The throttle bodies in a row, one bore per cylinder, on one shaft.
function motoThrottle(k: Kit, part: Part, layout: CarLayout): void {
  const [len, d] = part.size;
  const zs = layout.parts.filter((p) => p.id.startsWith("coil-")).map((p) => p.center[2] - part.center[2]).filter((z) => Math.abs(z) < len / 2 + 0.02).sort((a, b) => a - b);
  const at = zs.length > 0 ? zs.filter((z, i) => i === 0 || z - zs[i - 1]! > 0.012) : [-len * 0.25, len * 0.25];
  const heads = layout.parts.filter((p) => p.id.startsWith("cylinder-head")).map((p) => p.center);
  const first = heads[0];
  const box = layout.parts.find((p) => p.id === "airbox")?.center;
  // The air runs from the box down to the head.
  const from = box ?? part.center;
  const flow: Vec3 = first && box && layout.moto?.engine !== "boxer" ? [first[0] - from[0], first[1] - from[1], 0] : [1, -0.8, 0];
  const pitch = at.length > 1 ? Math.min(...at.slice(1).map((z, i) => z - at[i]!)) : 0.08;
  const r = Math.min(d * 0.5, pitch * 0.43);
  for (const z of at) aim(k, [0, 0, z], flow, () => {
    k.finish(F.Cast).turn([[-0.032, r * 0.86], [-0.034, r * 1.02], [-0.026, r * 0.94], [-0.012, r * 0.92], [-0.011, r], [0.013, r], [0.014, r * 0.92], [0.03, r * 0.9], [0.031, r * 0.8], [-0.02, r * 0.78], [-0.032, r * 0.86]], "x");
    k.finish(F.Brass).with([0, 0, 0], () => k.cyl(r * 0.785, 0.0022, "x", r * 0.785, 0.0003), [0, 0, 0.4]);
    k.finish(F.Black).turn([[-0.046, r * 0.98], [-0.05, r * 1.12], [-0.046, r * 1.2], [-0.036, r * 1.0], [-0.03, r * 0.96], [-0.03, r * 0.84], [-0.046, r * 0.98]], "x");
    k.finish(F.Rubber).with([0.034, 0, 0], () => k.ring(r * 1.06, r * 0.86, 0.018, "x"));
    k.with([0.036, 0, 0], () => clamp(k, r * 1.07, 0.006));
  });
  k.finish(F.Steel).cyl(0.004, len, "z");
  // The motor that turns the shaft, and the position sensor.
  k.with([0, 0, -len / 2 + 0.004], () => {
    k.finish(F.Black).box(0.045, 0.05, 0.016, 0.004);
    k.with([0.006, -0.006, -0.006], () => plug(k, 0.7, false), [0, Math.PI / 2, 0]);
  });
  k.finish(F.Cast).with([0.004, -r - 0.006, 0], () => k.box(0.012, 0.01, Math.max(0.03, len * 0.8), 0.002));
}

function motoRail(k: Kit, part: Part, layout: CarLayout): void {
  const [len, d] = part.size;
  const r = d * 0.4;
  k.finish(F.Alu).turn([[-len / 2, 0], [-len / 2, r * 0.8], [-len / 2 + 0.002, r], [len / 2 - 0.002, r], [len / 2, r * 0.8], [len / 2, 0]], "z");
  const zs = layout.parts.filter((p) => p.id.startsWith("coil-")).map((p) => p.center[2] - part.center[2]).filter((z) => Math.abs(z) < len / 2 - 0.004);
  const at = zs.length > 0 ? zs : [0];
  const tb = layout.parts.find((p) => p.id === "throttle");
  const to: Vec3 = tb ? [tb.center[0] - part.center[0] + 0.022, tb.center[1] - part.center[1] - 0.002, 0] : [0, -1, 0];
  const l = Math.max(0.025, Math.hypot(...to));
  for (const z of at) aim(k, [0, 0, z], to, () => {
    k.finish(F.Black).turn([[r * 0.6, 0], [r * 0.6, 0.0085], [l * 0.7, 0.0085], [l * 0.72, 0.0065], [l * 0.72, 0]], "x");
    k.finish(F.Own).turn([[l * 0.7, 0], [l * 0.7, 0.0068], [l * 0.78, 0.0068], [l * 0.78, 0]], "x");
    k.finish(F.Steel).turn([[l * 0.76, 0], [l * 0.76, 0.0055], [l, 0.0055], [l, 0]], "x");
    k.with([l * 0.45, 0.006, 0], () => plug(k, 0.55, false), [0, 0, Math.PI / 2]);
  }, [1, 0, 0]);
  k.with([0, 0, len / 2 - 0.002], () => {
    k.finish(F.Alu).turn([[0, 0], [0, r * 1.05], [0.006, r * 1.05], [0.006, 0]], "z", 6);
    k.with([0, 0, 0.005], () => aim(k, [0, 0, 0], [0, 0, 1], () => neck(k, 0.0045, 0.02, F.Black)));
  });
}

function motoAirbox(k: Kit, part: Part, layout: CarLayout): void {
  const [X, Y, Z] = part.size;
  const plan = (d: number, r = 0.028): P2[] => rect(X - d, Z - d, r, 0, 0, 5);
  k.finish(F.Black);
  loft(k, "y", [[-Y / 2, plan(0.06, 0.02)], [-Y / 2 + 0.004, plan(0.046, 0.024)], [-Y / 2 + 0.012, plan(0.038)], [Y * 0.06, plan(0.012)]], 0.8);
  k.with([0, Y * 0.1, 0], () => k.plate(plan(0.002, 0.032), 0.007, "y", 0.0015));
  k.finish(F.Rubber).with([0, Y * 0.145, 0], () => k.plate(plan(0.008, 0.03), 0.0024, "y", 0));
  k.finish(F.Black).with([0, Y * 0.19, 0], () => k.plate(plan(0.002, 0.032), 0.006, "y", 0.0015));
  loft(k, "y", [[Y * 0.2, plan(0.016)], [Y * 0.36, plan(0.024)], [Y * 0.44, plan(0.036)], [Y * 0.485, plan(0.06, 0.022)]], 0.9);
  for (const [x, z] of spaced(plan(0.014), 10, 0.5)) k.with([x, Y * 0.22, z], () => k.finish(F.Steel).bolt(0.0034, "y"));
  k.finish(F.Black);
  for (let i = 0; i < 7; i++) k.with([0, Y * 0.485, ((i - 3) / 7) * (Z - 0.07)], () => k.box(X - 0.085, 0.006, 0.004, 0.0014));
  for (const x of [-1, 1]) for (let i = 0; i < 5; i++) k.with([x * (X / 2 - 0.013), -Y * 0.17, ((i - 2) / 5) * (Z - 0.05)], () => k.box(0.007, Y * 0.42, 0.004, 0.0012), [0, 0, x * 0.18]);
  // Two snorkels in front, the outlets to the throttle bodies below.
  for (const z of [-1, 1]) aim(k, [X / 2 - 0.022, Y * -0.06, z * Z * 0.24], [1, 0.1, 0], () => {
    const mouth = rect(0.05, 0.032, 0.012);
    k.finish(F.Black).with([0.016, 0, 0], () => k.plate(mouth, 0.032, "x", 0.002, [inset(mouth, 0.003)]));
    k.finish(F.Rubber).with([0.006, 0, 0], () => k.plate(inset(mouth, 0.002), 0.003, "x", 0));
  });
  const tb = layout.parts.find((p) => p.id === "throttle");
  if (tb) {
    const to: Vec3 = [tb.center[0] - part.center[0], tb.center[1] - part.center[1], tb.center[2] - part.center[2]];
    const l = Math.hypot(...to) || 1;
    k.with([(to[0] / l) * X * 0.26, -Y * 0.42, (to[2] / l) * Z * 0.26], () => {
      k.finish(F.Black).cyl(0.034, 0.018, "y");
      k.with([0, -0.004, 0], () => k.with([0, 0, 0], () => clamp(k, 0.033, 0.007), [0, 0, Math.PI / 2]));
    });
  }
  aim(k, [-X / 2 + 0.012, -Y * 0.05, Z * 0.2], [-1, 0, 0], () => sensor(k, 0.75));
}

// The cover over the alternator on the end of the crankshaft.
function motoAlternator(k: Kit, part: Part): void {
  const [L, D] = part.size;
  const R = D / 2;
  const turn: Vec3 = part.axis === "x" ? [0, 0, 0] : [0, part.center[2] >= 0 ? -Math.PI / 2 : Math.PI / 2, 0];
  const h = L / 2;
  k.with([0, 0, 0], () => {
    // The stator with its copper shows in the gap behind the cover when the
    // engine is taken apart.
    k.finish(F.Iron).with([-h + 0.007, 0, 0], () => k.ring(R * 0.72, R * 0.3, 0.013, "x"));
    k.round(18, "x", () => k.finish(F.Copper).with([-h + 0.0055, R * 0.6, 0], () => k.box(0.012, R * 0.2, R * 0.13, 0.002)));
    k.finish(F.Black).with([-h + 0.0022, 0, 0], () => k.ring(R * 0.99, R * 0.86, 0.0016, "x", 0));
    k.finish(F.Cast).turn([[-h + 0.003, R * 0.86], [-h + 0.003, R], [-h + 0.011, R], [-h + 0.012, R * 0.93], [h * 0.35, R * 0.86], [h * 0.68, R * 0.76], [h * 0.82, R * 0.66], [h * 0.82, 0], [-h + 0.016, 0], [-h + 0.016, R * 0.8], [-h + 0.003, R * 0.86]], "x");
    k.finish(F.Alu).turn([[h * 0.78, 0], [h * 0.78, R * 0.5], [h * 0.94, R * 0.48], [h, R * 0.42], [h, R * 0.36], [h * 0.9, R * 0.32], [h * 0.9, 0]], "x");
    k.finish(F.Steel).with([h * 0.9, 0, 0], () => k.turn([[0, 0], [0, R * 0.12], [0.0035, R * 0.11], [0.0035, 0]], "x", 6));
    k.round(9, "x", () => {
      k.finish(F.Cast).with([-h + 0.012, R * 0.93, 0], () => k.cyl(0.0085, 0.018, "x"));
      k.with([-h + 0.021, R * 0.93, 0], () => k.finish(F.Steel).bolt(0.0042, "x"));
    }, 0.2);
    k.round(9, "x", () => {
      k.finish(F.Cast);
      rib(k, [h * 0.83, R * 0.5, 0], [h * 0.66, R * 0.76, 0], [1, 0.6, 0], 0.0045, 0.004);
    });
    // The cable leaves through a rubber grommet at the top.
    aim(k, [-h + 0.018, R * 0.84, 0], [-0.2, 1, 0], () => {
      k.finish(F.Rubber).cyl(0.0095, 0.024, "x");
      k.finish(F.Own).with([0.013, 0, 0], () => k.cyl(0.0062, 0.012, "x"));
    });
  }, turn);
}

function motoStarter(k: Kit, part: Part): void {
  const [L, D] = part.size;
  const h = L / 2;
  const r = D * 0.44;
  k.with([0, 0, 0], () => {
    k.finish(F.Black).turn([[-h, 0], [-h, r * 0.72], [-h + 0.004, r * 0.88], [-h + 0.018, r * 0.97], [-h + 0.018, 0]], "x");
    k.finish(F.Steel).turn([[-h + 0.017, 0], [-h + 0.017, r], [h * 0.5, r], [h * 0.5, 0]], "x");
    k.finish(F.Rubber).with([-h + 0.0175, 0, 0], () => k.ring(r * 1.02, r * 0.9, 0.0022, "x", 0));
    k.finish(F.Cast).turn([[h * 0.48, 0], [h * 0.48, r * 1.04], [h * 0.62, r * 1.04], [h * 0.7, r * 0.8], [h * 0.74, r * 0.52], [h * 0.84, r * 0.52], [h * 0.84, 0]], "x");
    k.finish(F.Steel).with([h * 0.9, 0, 0], () => k.plate(gear(r * 0.36, r * 0.1, 10), h * 0.16, "x", 0.0005));
    k.round(2, "x", () => k.finish(F.Steel).with([0, r * 1.02, 0], () => {
      k.cyl(0.0026, L * 0.78, "x");
      k.with([-L * 0.39, 0, 0], () => k.with([0, 0, 0], () => k.bolt(0.0034, "x"), [0, Math.PI, 0]));
    }), 0.9);
    // Feet, and the terminal of the thick cable.
    k.finish(F.Cast).with([h * 0.56, 0, 0], () => k.plate(hull([...circle(r * 0.9, 20), ...circle(0.0085, 12, r * 1.25, -r * 0.4), ...circle(0.0085, 12, -r * 1.25, -r * 0.4)]), 0.01, "x", 0.0015));
    for (const z of [-1, 1]) k.with([h * 0.56 + 0.005, -r * 0.4, z * r * 1.25], () => k.finish(F.Steel).bolt(0.0046, "x"));
    k.with([-h * 0.4, r * 0.92, 0], () => {
      k.finish(F.Black).cyl(0.0085, 0.012, "y");
      k.finish(F.Copper).with([0, 0.01, 0], () => k.cyl(0.003, 0.014, "y"));
      k.finish(F.Own).with([0, 0.0085, 0], () => k.turn([[0, 0], [0, 0.0058], [0.004, 0.0058], [0.004, 0]], "y", 6));
    });
  }, [0, Math.PI / 2, 0]);
}

// Wheels, brakes and the suspension they hang on.
// Own work from general knowledge of how such parts are built; no drawing,
// scan or model of a maker went into it.
import * as THREE from "three";
import type { CarLayout, Vec3, Wheel } from "../layout";
import { F, circle, type Finish, type Kit, type P2 } from "./kit";

// All of these build round the centre of the wheel, the axle along z, for a
// wheel on the left side (outside is +z); the scene mirrors the other side.

const TAU = Math.PI * 2;
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
const clamp = (x: number, a: number, b: number) => Math.max(a, Math.min(b, x));
const ease = (t: number) => {
  const q = clamp(t, 0, 1);
  return q * q * (3 - 2 * q);
};

// --- Measures shared by wheel, brake and corner ----------------------------------

interface Fit {
  heavy: boolean;
  steel: boolean; // a pressed steel wheel
  s: number; // 1 for a Golf
  flange: number; // radius of the rim's edge
  bore: number; // free radius inside the barrel
  half: number; // half the width of the rim over its flanges
  mount: number; // z of the face where wheel and brake disc meet
  disc: number; // radius of the brake disc
  discZ: number; // middle of its friction ring
  discT: number; // its thickness
  vented: boolean;
  caliper: number; // angle of the caliper round the axle
}

function fit(w: Wheel, layout: CarLayout): Fit {
  const R = w.radius;
  const heavy = R > 0.44;
  const steel = heavy || layout.heavy !== null || layout.hull.height > 2.2;
  const flange = R * (heavy ? 0.57 : steel ? 0.63 : 0.69);
  const s = heavy ? R / 0.5 : clamp(R / 0.315, 0.85, 1.25);
  const single = w.dual ? (w.width - 0.04) / 2 : w.width;
  const half = single * (heavy ? 0.41 : 0.43);
  const bore = flange - (heavy ? 0.034 : 0.029 * s);
  if (heavy) {
    const mount = w.dual ? -0.016 : single * 0.34;
    return { heavy, steel, s, flange, bore, half, mount, disc: Math.min(0.216, bore - 0.045), discZ: mount - (w.dual ? 0.115 : 0.1), discT: 0.045, vented: true, caliper: Math.PI * 0.94 };
  }
  const small = !w.front && R < 0.36;
  const full = Math.min(bore - 0.027 * s, R * 0.5);
  return {
    heavy, steel, s, flange, bore, half,
    mount: half * 0.5,
    disc: full * (w.front ? 1 : small ? 0.87 : 0.94),
    discZ: half * 0.5 - 0.043 * s,
    discT: (small ? 0.011 : 0.023) * s,
    vented: !small,
    caliper: w.front ? Math.PI * 0.93 : Math.PI * 0.2,
  };
}

// The size of caliper and carrier: 1 for a disc of 312 mm.
function measure(f: Fit): number {
  return f.heavy ? f.disc / 0.156 : clamp(f.disc / 0.156, f.s * 0.85, f.s * 1.1);
}

// --- Small tools --------------------------------------------------------------------

// A curved surface through a grid of points, its normals taken from the grid
// and turned towards `look`. seam gives, for a point on a plane of symmetry,
// the direction across it: the normal there keeps no part along it.
function sheet(k: Kit, rows: Vec3[][], look: (i: number, j: number) => Vec3, closed = false, seam?: (i: number, j: number) => Vec3 | null): void {
  const n = rows.length;
  const m = rows[0]!.length;
  const position: number[] = [];
  const normal: number[] = [];
  const index: number[] = [];
  const at = (i: number, j: number) => rows[clamp(i, 0, n - 1)]![closed ? (j + m - 1) % (m - 1) : clamp(j, 0, m - 1)]!;
  const u = new THREE.Vector3();
  const v = new THREE.Vector3();
  const c = new THREE.Vector3();
  const all: THREE.Vector3[] = [];
  let sign = 0;
  for (let i = 0; i < n; i++) {
    for (let j = 0; j < m; j++) {
      c.set(0, 0, 0);
      for (let reach = 1; reach < 4 && c.lengthSq() < 1e-18; reach++) {
        u.set(...at(i + reach, j)).sub(v.set(...at(i - reach, j)));
        const a = at(i, j + reach);
        const b = at(i, j - reach);
        v.set(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
        c.crossVectors(u, v);
        // A point where a whole row meets: look at the row next to it.
        if (c.lengthSq() < 1e-18) {
          const q = i < n / 2 ? i + reach : i - reach;
          const a1 = at(q, j + 1);
          const b1 = at(q, j - 1);
          c.crossVectors(u, v.set(a1[0] - b1[0], a1[1] - b1[1], a1[2] - b1[2]));
        }
      }
      const d = new THREE.Vector3().copy(c).normalize();
      const l = look(i, j);
      sign += c.x * l[0] + c.y * l[1] + c.z * l[2];
      const flat = seam?.(i, j);
      if (flat) {
        const f = v.set(...flat);
        d.addScaledVector(f, -d.dot(f)).normalize();
      }
      all.push(d);
      position.push(...rows[i]![j]!);
    }
  }
  const out = sign < 0 ? -1 : 1;
  for (const d of all) normal.push(d.x * out, d.y * out, d.z * out);
  for (let i = 0; i + 1 < n; i++) {
    for (let j = 0; j + 1 < m; j++) {
      const a = i * m + j;
      const q = [a, a + m, a + 1, a + 1, a + m, a + m + 1];
      for (let t = 0; t < 6; t += 3) {
        const [x, y, z] = out > 0 ? [q[t]!, q[t + 1]!, q[t + 2]!] : [q[t]!, q[t + 2]!, q[t + 1]!];
        // Leave out triangles without an area.
        const same = (p: number, r: number) => Math.abs(position[p * 3]! - position[r * 3]!) + Math.abs(position[p * 3 + 1]! - position[r * 3 + 1]!) + Math.abs(position[p * 3 + 2]! - position[r * 3 + 2]!) < 1e-7;
        if (!same(x, y) && !same(y, z) && !same(z, x)) index.push(x, y, z);
      }
    }
  }
  k.mesh(position, normal, index);
}

// A cast arm: rounded sections [point, width, height] along a smooth line.
// The height is measured along `up`, the width across it.
function limb(k: Kit, stations: [Vec3, number, number][], up: Vec3 = [0, 1, 0], power = 3): void {
  const line = new THREE.CatmullRomCurve3(stations.map((q) => new THREE.Vector3(...q[0])), false, "centripetal");
  const per = Math.max(2, Math.round(4 * k.quality));
  const steps = (stations.length - 1) * per;
  const sides = k.quality > 0.7 ? 14 : 10;
  const rows: Vec3[][] = [];
  const mids: THREE.Vector3[] = [];
  const add = (t: number, scale: number, push: number) => {
    const p = line.getPoint(t);
    const d = line.getTangent(t);
    p.addScaledVector(d, push);
    const h = new THREE.Vector3(...up).addScaledVector(d, -d.dot(new THREE.Vector3(...up))).normalize();
    const b = new THREE.Vector3().crossVectors(d, h);
    const x = t * (stations.length - 1);
    const i = Math.min(stations.length - 2, Math.floor(x));
    const f = ease(x - i);
    const wide = (lerp(stations[i]![1], stations[i + 1]![1], f) / 2) * scale;
    const high = (lerp(stations[i]![2], stations[i + 1]![2], f) / 2) * scale;
    const row: Vec3[] = [];
    for (let j = 0; j <= sides; j++) {
      const a = (j / sides) * TAU;
      const c = Math.sign(Math.cos(a)) * Math.abs(Math.cos(a)) ** (2 / power) * wide;
      const s = Math.sign(Math.sin(a)) * Math.abs(Math.sin(a)) ** (2 / power) * high;
      row.push([p.x + b.x * c + h.x * s, p.y + b.y * c + h.y * s, p.z + b.z * c + h.z * s]);
    }
    rows.push(row);
    mids.push(p);
  };
  const lip = Math.min(stations[0]![1], stations[0]![2]) * 0.2;
  const lip1 = Math.min(stations[stations.length - 1]![1], stations[stations.length - 1]![2]) * 0.2;
  add(0, 0.001, -lip);
  add(0, 0.72, -lip);
  add(0, 0.93, -lip * 0.7);
  for (let i = 0; i <= steps; i++) add(i / steps, 1, 0);
  add(1, 0.93, lip1 * 0.7);
  add(1, 0.72, lip1);
  add(1, 0.001, lip1);
  sheet(k, rows, (i, j) => {
    const p = rows[i]![j]!;
    return [p[0] - mids[i]!.x, p[1] - mids[i]!.y, p[2] - mids[i]!.z];
  }, true);
}

// Builds along +y from a towards b.
function along(k: Kit, a: Vec3, b: Vec3, build: (length: number) => void): void {
  const d = new THREE.Vector3(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
  const length = d.length();
  const e = new THREE.Euler().setFromQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), d.normalize()));
  k.with(a, () => build(length), [e.x, e.y, e.z]);
}

// A piece of a flat ring in the plane of the wheel, thick along z.
function arcPlate(k: Kit, r0: number, r1: number, a0: number, a1: number, z0: number, z1: number, bevel = 0.0015, corner = 0): void {
  const n = Math.max(4, Math.round(((a1 - a0) * r1) / 0.013 * Math.max(0.6, k.quality)));
  const pts: P2[] = [];
  const cut = corner / r1;
  for (let i = 0; i <= n; i++) {
    const a = lerp(a0 + cut, a1 - cut, i / n);
    pts.push([Math.cos(a) * r1, Math.sin(a) * r1]);
  }
  for (const [a, r] of corner > 0 ? [[a1 - cut * 0.3, r1 - corner * 0.3], [a1, r1 - corner]] as const : []) pts.push([Math.cos(a) * r, Math.sin(a) * r]);
  for (let i = n; i >= 0; i--) {
    const a = lerp(a0, a1, i / n);
    pts.push([Math.cos(a) * r0, Math.sin(a) * r0]);
  }
  for (const [a, r] of corner > 0 ? [[a0, r1 - corner], [a0 + cut * 0.3, r1 - corner * 0.3]] as const : []) pts.push([Math.cos(a) * r, Math.sin(a) * r]);
  k.with([0, 0, (z0 + z1) / 2], () => k.plate(pts, Math.abs(z1 - z0), "z", bevel));
}

// A flat face at height z looking to +z (or -z) with holes in it.
function face(k: Kit, outline: P2[], holes: P2[][], z: number, up = true): void {
  const shape = new THREE.Shape(outline.map((p) => new THREE.Vector2(...p)));
  for (const h of holes) shape.holes.push(new THREE.Path(h.map((p) => new THREE.Vector2(...p))));
  k.with([0, 0, z], () => k.geometry(new THREE.ShapeGeometry(shape, 1)), up ? [0, 0, 0] : [Math.PI, 0, 0]);
}

// A rubber bush in its eye along an axis, with the steel sleeve and the bolt.
function bush(k: Kit, at: Vec3, r: number, length: number, axis: "x" | "y" | "z", shell: Finish = F.Iron): void {
  k.with(at, () => {
    k.finish(shell).ring(r, r * 0.82, length, axis);
    k.finish(F.Rubber).ring(r * 0.84, r * 0.4, length * 0.94, axis, 0.001);
    k.finish(F.Steel).cyl(r * 0.42, length * 1.16, axis);
    const end: Vec3 = axis === "x" ? [length * 0.58, 0, 0] : axis === "y" ? [0, length * 0.58, 0] : [0, 0, length * 0.58];
    k.with(end, () => k.bolt(r * 0.42, axis));
  });
}

// The bracket that holds such a bush (its axis along x) on the inner side:
// two cheeks on a bolted plate.
function clevis(k: Kit, at: Vec3, r: number, gap: number, s: number): void {
  const deep = r * 1.9;
  const cheek: P2[] = [];
  for (let i = 0; i <= 10; i++) {
    const a = -Math.PI / 2 + (i / 10) * Math.PI;
    cheek.push([Math.cos(a) * r * 1.12, Math.sin(a) * r * 1.12]);
  }
  cheek.push([-deep, r * 1.5], [-deep, -r * 1.5]);
  k.with(at, () => {
    k.finish(F.Black);
    for (const side of [1, -1]) k.with([side * (gap / 2 + 0.0022 * s), 0, 0], () => k.plate(cheek, 0.0042 * s, "x", 0.001));
    const wx = gap / 2 + 0.026 * s;
    const wy = r * 1.45;
    k.with([0, 0, -deep - 0.002 * s], () => k.plate(rounded([[-wx, -wy], [wx, -wy], [wx, wy], [-wx, wy]], 0.013 * s, k.quality), 0.0055 * s, "z", 0.0012));
    for (const side of [1, -1]) k.with([side * (gap / 2 + 0.0155 * s), 0, -deep + 0.0008], () => {
      k.finish(F.Steel).bolt(0.0056 * s, "z");
      k.with([0, 0, -0.0068 * s], () => k.cyl(0.0052 * s, 0.006 * s, "z"));
    });
  });
}

// --- Wheel ------------------------------------------------------------------------------

export function buildWheel(k: Kit, w: Wheel, layout: CarLayout): boolean {
  if (w.moto) return false;
  const f = fit(w, layout);
  if (w.dual) {
    const width = (w.width - 0.04) / 2;
    const off = width / 2 + 0.02;
    for (const side of [1, -1]) {
      k.with([0, 0, side * off], () => {
        tyre(k, w.radius, f, width, true);
        // Both discs meet in the middle, bolted back to back.
        const inner = -off;
        steelWheel(k, f, inner + 0.013, side > 0);
      }, [0, 0, side > 0 ? 0 : 0.157], [1, 1, side]);
    }
    truckHub(k, 0.028, w.width * 0.36, w.driven);
    return true;
  }
  tyre(k, w.radius, f, w.width, f.heavy);
  if (f.heavy) {
    steelWheel(k, f, f.mount + 0.013, true);
    truckHub(k, f.mount + 0.013, w.width * 0.5, false);
  } else if (f.steel) {
    steelWheel(k, f, f.mount + 0.006, true);
    vanHub(k, f, f.mount + 0.006);
  } else {
    alloyWheel(k, f);
  }
  return true;
}

// The tyre: carcass with bulging sidewalls and fine rings, on it the blocks of
// the tread, those of the shoulder reaching round it.
function tyre(k: Kit, R: number, f: Fit, width: number, heavy: boolean): void {
  const h = width / 2;
  const H = R - f.flange;
  const depth = heavy ? 0.014 : 0.0065;
  const crown = h * (heavy ? 0.8 : 0.77);
  const drop = heavy ? 0.006 : 0.0045;
  const belly = R - H * 0.5;
  const low = R - drop;
  // The outside from the middle of the tread to the widest point: t below 1 is
  // the tread, above it the round shoulder.
  const skin = (t: number): P2 => {
    if (t <= 1) return [crown * t, R - drop * t * t];
    const a = (t - 1) * (Math.PI / 2);
    return [lerp(crown, h, Math.sin(a) ** 0.92), lerp(belly, low, Math.cos(a) ** 0.92)];
  };
  const end = 1.5; // where the shoulder blocks run out
  const tAt = (z: number) => z / crown;
  const groove = h * (heavy ? 0.045 : 0.042);
  const g1 = h * (heavy ? 0.2 : 0.13);
  const g2 = h * (heavy ? 0.56 : 0.44);
  // The carcass under the tread and the sidewall down to the bead.
  const half: P2[] = [[0, R - depth]];
  for (const t of [0.35, 0.7, 0.92, 1.08, 1.2, 1.32, 1.42, end]) {
    const [z, r] = skin(t);
    const d = depth * (1 - ease((t - 1.05) / (end - 1.05)));
    half.push([z - (t > 1 ? d * 0.5 : 0), r - d]);
  }
  const wall = (t: number): P2 => skin(1 + t);
  half.push(wall(0.62), wall(0.76), wall(0.9));
  const ring = (r: number, z: number, up: number): P2[] => [[z, r + 0.0022], [z + up, r + 0.0014], [z + up, r - 0.0014], [z, r - 0.0022]];
  const zAt = (r: number) => lerp(f.half * 0.985, h, Math.sin(clamp((r - f.flange) / (belly - f.flange), 0, 1) * (Math.PI / 2)) ** 0.8);
  half.push(...ring(belly - H * 0.02, h, 0.0009));
  half.push([zAt(belly - H * 0.1), belly - H * 0.1]);
  half.push(...ring(belly - H * 0.17, zAt(belly - H * 0.17), 0.0009));
  // The protector: a ridge that stands out beside the edge of the rim.
  const pr = f.flange + H * 0.16;
  half.push([zAt(pr + H * 0.09), pr + H * 0.09], [zAt(pr) + 0.0035, pr + H * 0.03], [zAt(pr) + 0.004, pr - H * 0.02], [zAt(pr) - 0.001, pr - H * 0.07], [f.half * 0.95, f.flange + H * 0.015], [f.half * 0.9, f.flange - 0.004]);
  const profile: P2[] = [...half.slice(1).map((p): P2 => [-p[0], p[1]]).reverse(), ...half];
  const pitches = Math.round((heavy ? 46 : 62) * (k.quality > 0.7 ? 1 : 0.6));
  k.finish(F.Rubber).turn(profile, "z", Math.min(96, pitches * 2));

  // The middle rib runs through.
  const mid = g1 - groove;
  k.turn([[-mid, R - depth], [-mid, R - 0.0012], [-mid + 0.0012, R], [mid - 0.0012, R], [mid, R - 0.0012], [mid, R - depth]], "z", pitches * 2);

  // Blocks between two values of t, the cross grooves leaning outwards.
  const lean = (t: number) => (heavy ? 0.09 : 0.2) * (h / R) * t;
  const blocks = (t0: number, t1: number, n: number, gap: number, shift: number, side: number) => {
    const position: number[] = [];
    const normal: number[] = [];
    const index: number[] = [];
    const step = TAU / pitches;
    const cols = 2;
    const ts = Array.from({ length: n + 1 }, (_, j) => lerp(t0, t1, j / n));
    const outer = ts.map(skin);
    const inner = outer.map((p, j): P2 => {
      const d = (depth + 0.001) * (1 - ease((ts[j]! - 1.05) / (end - 1.05))) + (ts[j]! > 1.3 ? 0.0006 : 0);
      return [p[0] - (ts[j]! > 1 ? d * 0.5 : 0), p[1] - d];
    });
    const normals = outer.map((_, j): P2 => {
      const a = outer[Math.max(0, j - 1)]!;
      const b = outer[Math.min(n, j + 1)]!;
      const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
      return [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
    });
    const push = (p: P2, a: number, nz: number, nr: number, na: number) => {
      const c = Math.cos(a);
      const s = Math.sin(a);
      position.push(p[1] * c, p[1] * s, p[0] * side);
      normal.push(nr * c - na * s, nr * s + na * c, nz * side);
      return position.length / 3 - 1;
    };
    const quad = (a: number, b: number, c: number, d: number) => (side > 0 ? index.push(a, b, c, a, c, d) : index.push(a, c, b, a, d, c));
    for (let i = 0; i < pitches; i++) {
      const from = (i + shift + gap / 2) * step;
      const to = (i + shift + 1 - gap / 2) * step;
      const angle = (c: number, j: number) => lerp(from, to, c / cols) + lean(ts[j]!);
      const top: number[][] = [];
      for (let c = 0; c <= cols; c++) top.push(ts.map((_, j) => push(outer[j]!, angle(c, j), normals[j]![0], normals[j]![1], 0)));
      for (let c = 0; c < cols; c++) for (let j = 0; j < n; j++) quad(top[c]![j]!, top[c + 1]![j]!, top[c + 1]![j + 1]!, top[c]![j + 1]!);
      for (const [c, sign] of [[0, -1], [cols, 1]] as const) {
        for (let j = 0; j < n; j++) {
          const q = [push(outer[j]!, angle(c, j), 0, 0, sign), push(outer[j + 1]!, angle(c, j + 1), 0, 0, sign), push(inner[j + 1]!, angle(c, j + 1), 0, 0, sign), push(inner[j]!, angle(c, j), 0, 0, sign)];
          if (sign > 0) quad(q[0]!, q[3]!, q[2]!, q[1]!);
          else quad(q[0]!, q[1]!, q[2]!, q[3]!);
        }
      }
      for (const [j, sign] of t1 < 1.2 ? [[0, -1], [n, 1]] as const : [[0, -1]] as const) {
        for (let c = 0; c < cols; c++) {
          const q = [push(outer[j]!, angle(c, j), sign, 0, 0), push(outer[j]!, angle(c + 1, j), sign, 0, 0), push(inner[j]!, angle(c + 1, j), sign, 0, 0), push(inner[j]!, angle(c, j), sign, 0, 0)];
          if (sign < 0) quad(q[0]!, q[3]!, q[2]!, q[1]!);
          else quad(q[0]!, q[1]!, q[2]!, q[3]!);
        }
      }
    }
    k.mesh(position, normal, index);
  };
  for (const side of [1, -1]) {
    const shift = side > 0 ? 0 : 0.5;
    blocks(tAt(g1 + groove), tAt(g2 - groove), 1, heavy ? 0.12 : 0.1, shift + 0.5, side);
    blocks(tAt(g2 + groove), end, k.quality > 0.7 ? 5 : 3, heavy ? 0.2 : 0.16, shift, side);
  }
}

// The barrel of a rim: inside from z (behind the face) to the inner edge,
// round it, plain under the tyre, and the outer lip in to radius `to` at `lip`.
function barrel(k: Kit, f: Fit, z: number, lip: number, to: number, wall: number): void {
  const { flange: r, half: h, bore } = f;
  const seat = r - (r - bore) * 0.48;
  const e = Math.min(0.004, h * 0.05);
  const step = h * 0.32;
  const profile: P2[] = [
    [z, seat - wall], [z - 0.004, seat - wall], [z - 0.012, bore + 0.0006], [z - 0.016, bore], [-h * 0.02, bore], [-h * 0.06, bore + 0.0006], [-step + 0.004, seat - wall - 0.001], [-step - 0.004, seat - wall],
    [-h * 0.8, seat - wall], [-h * 0.86, seat - wall * 0.7], [-h + e, r - e * 1.6],
    [-h, r - e], [-h + e * 0.3, r - e * 0.3], [-h + e, r], [-h + e * 1.7, r - e * 0.3], [-h + e * 2.1, r - e * 1.4],
    [-h + e * 2.8, seat], [h - e * 2.8, seat], [h - e * 2.1, r - e * 1.4], [h - e * 1.7, r - e * 0.3], [h - e, r], [h - e * 0.3, r - e * 0.3], [h, r - e], [h - e * 0.35, r - e * 2.2],
    [lerp(lip, h, 0.55), lerp(to, r, 0.45)], [lerp(lip, h, 0.18), lerp(to, r, 0.16)], [lip, to], [lip - 0.0006, to - 0.0025],
  ];
  k.turn(profile, "z", k.quality > 0.7 ? 96 : 56);
}

// The outside of a wheel between two radii, cut open by windows: one row
// round the angle 0 of each of n sectors, one between the sectors. Built as
// half a sector and mirrored, so that every fillet flows into the next.
interface Window {
  from: number;
  to: number;
  // Half the opening at a radius, as an angle, before the corners are cut.
  open: (r: number) => number;
  corner: [number, number]; // radial size of the fillets at both ends
  power: number;
}

function windowed(k: Kit, n: number, r0: number, r1: number, slot: Window | null, gap: Window | null, front: (r: number) => number, back: (r: number) => number, edge: number, crown: number, skin: Finish, inside: Finish): number[] {
  const A = Math.PI / n;
  const steps = k.quality > 0.7 ? [0, 0.2, 0.4, 0.58, 0.73, 0.86, 0.95, 1] : [0, 0.35, 0.65, 0.88, 1];
  const half = (q: Window | null, r: number): number => {
    if (!q || r <= q.from || r >= q.to) return 0;
    const cut = (t: number) => (t >= 1 ? 1 : (1 - (1 - Math.max(0, t)) ** q.power) ** (1 / q.power));
    return q.open(r) * cut((r - q.from) / q.corner[0]) * cut((q.to - r) / q.corner[1]);
  };
  // The radii of the rows: dense where a window opens or closes.
  let rs = [r0, r1];
  for (const q of [slot, gap]) {
    if (!q) continue;
    for (const s of steps) {
      const t = 1 - (1 - s ** q.power) ** (1 / q.power);
      rs.push(q.from + t * q.corner[0], q.to - t * q.corner[1]);
    }
    for (const d of [0.25, 0.6, 1.1]) rs.push(q.from - edge * d, q.to + edge * d);
  }
  rs = rs.filter((r) => r >= r0 && r <= r1).sort((a, b) => a - b).filter((r, i, all) => i === 0 || r - all[i - 1]! > 1e-5);
  for (let i = 0; i + 1 < rs.length; i++) if (rs[i + 1]! - rs[i]! > 0.014) rs.splice(i + 1, 0, (rs[i]! + rs[i + 1]!) / 2);
  // The outlines of the windows, to round the edges by their distance.
  const outline: P2[][] = [];
  for (const [q, mid] of [[slot, 0], [gap, A]] as const) {
    if (!q) continue;
    const line: P2[] = [];
    const own = rs.filter((r) => r >= q.from - 1e-9 && r <= q.to + 1e-9);
    for (const r of own) line.push([r * Math.cos(mid - half(q, r)), r * Math.sin(mid - half(q, r))]);
    for (const r of [...own].reverse()) line.push([r * Math.cos(mid + half(q, r)), r * Math.sin(mid + half(q, r))]);
    outline.push(line);
  }
  const away = (x: number, y: number) => {
    let best = 1;
    for (const line of outline) {
      for (let i = 0; i < line.length; i++) {
        const [ax, ay] = line[i]!;
        const [bx, by] = line[(i + 1) % line.length]!;
        const dx = bx - ax;
        const dy = by - ay;
        const t = clamp(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1), 0, 1);
        best = Math.min(best, Math.hypot(x - ax - dx * t, y - ay - dy * t));
      }
    }
    return best;
  };
  const near = [0, 0.12, 0.45, 1];
  const middle = k.quality > 0.7 ? 5 : 2;
  const angles = (r: number): number[] => {
    const a = half(slot, r);
    const b = A - half(gap, r);
    const e = Math.min((edge * 1.05) / r, (b - a) * 0.3);
    const out = near.map((q) => a + q * e);
    for (let i = 1; i < middle; i++) out.push(lerp(a + e, b - e, i / middle));
    for (const q of [...near].reverse()) out.push(b - q * e);
    return out;
  };
  const top: Vec3[][] = [];
  const under: Vec3[][] = [];
  for (const r of rs) {
    top.push(angles(r).map((a): Vec3 => {
      const x = r * Math.cos(a);
      const y = r * Math.sin(a);
      const d = away(x, y);
      const round = d < edge ? edge - Math.sqrt(Math.max(0, edge * edge - (edge - d) ** 2)) : 0;
      return [x, y, front(r) - round - crown * (1 - ease(d / (edge * 3))) * 0.5 * ease((r - r0) / 0.016)];
    }));
    const a = half(slot, r);
    const b = A - half(gap, r);
    under.push([0, 0.5, 1].map((t): Vec3 => [r * Math.cos(lerp(a, b, t)), r * Math.sin(lerp(a, b, t)), back(r)]));
  }
  const last = top[0]!.length - 1;
  const across: Vec3 = [-Math.sin(A), Math.cos(A), 0];
  const walls: [Vec3[][], (i: number, j: number) => Vec3][] = [];
  for (const [q, j, end, toward] of [[slot, 0, 0, [0, -1, 0]], [gap, last, 2, across]] as [Window | null, number, number, Vec3][]) {
    if (!q) continue;
    const from = rs.findIndex((r) => Math.abs(r - q.from) < 1e-9);
    const to = rs.findIndex((r) => Math.abs(r - q.to) < 1e-9);
    if (from < 0 || to < 0) continue;
    const strip: Vec3[][] = [];
    for (let i = from; i <= to; i++) strip.push([top[i]![j]!, under[i]![end]!]);
    walls.push([strip, () => toward]);
  }
  for (let i = 0; i < n * 2; i++) {
    k.with([0, 0, 0], () => {
      k.finish(skin);
      sheet(k, top, () => [0, 0, 1], false, (r, j) => (r === 0 ? null : j === 0 && half(slot, rs[r]!) === 0 ? [0, 1, 0] : j === last && half(gap, rs[r]!) === 0 ? across : null));
      k.finish(inside);
      sheet(k, under, () => [0, 0, -1]);
      for (const [strip, look] of walls) sheet(k, strip, look);
    }, [0, 0, Math.floor(i / 2) * A * 2], [1, i % 2 ? -1 : 1, 1]);
  }
  // The angles of the innermost row, for the hub that joins it.
  const first = angles(r0);
  const ringOf: number[] = [];
  for (let i = 0; i < n; i++) {
    const base = i * A * 2;
    for (let j = last; j > 0; j--) ringOf.push(base - first[j]!);
    for (let j = 0; j < last; j++) ringOf.push(base + first[j]!);
  }
  return ringOf;
}

// Five double spokes, the bolts in deep holes, a plain cap.
function alloyWheel(k: Kit, f: Fit): void {
  const { s, half } = f;
  const u = f.flange / 0.217;
  // The face reaches out to the seat of the tyre.
  const bore = f.flange - (f.flange - f.bore) * 0.48 - 0.0045 * s;
  const hub = Math.min(0.074 * s, 0.4 * bore);
  const face0 = f.mount + 0.021 * s;
  const lip = half - 0.0065 * s;
  const edge = 0.0055 * s;
  const end = bore - 0.0035;
  const rim = bore + 0.003;
  const front = (r: number) => {
    const t = clamp((r - hub) / (rim - hub), 0, 1);
    return lerp(face0, lip, ease(t) * 0.6 + (1 - (1 - t) ** 2) * t * 0.4) + 0.0035 * s * Math.sin(ease(t) * Math.PI);
  };
  const back = (r: number) => front(r) - lerp(0.02, 0.026, ease((r - hub) / (bore - hub))) * s;
  const A = Math.PI / 5;
  const side = (r: number, a: number, b: number) => Math.asin(clamp(lerp(a, b, (r - hub) / (bore - hub)) / r, 0, 0.9)) * 1;
  const slot: Window = { from: lerp(hub, bore, 0.3), to: lerp(hub, bore, 0.93), open: (r) => side(r, 0.002 * u, 0.028 * u), corner: [0.024 * u, 0.012 * u], power: 2 };
  const gap: Window = { from: lerp(hub, bore, 0.14), to: end, open: (r) => A - side(r, 0.0235 * u, 0.0455 * u), corner: [0.03 * u, 0.018 * u], power: 2.5 };
  k.finish(F.Cast);
  barrel(k, f, back(bore) + 0.001, front(rim), rim, 0.0045 * s);
  const ring = windowed(k, 5, hub, rim, slot, gap, front, back, edge, 0.0016 * s, F.Alu, F.Cast);

  // The hub with its five holes; the bolts sit deep in them.
  const pcd = Math.min(0.056 * s, hub * 0.72);
  const hole = 0.0128 * s;
  const at = (i: number): P2 => {
    const a = ((i + 0.5) / 5) * TAU;
    return [Math.cos(a) * pcd, Math.sin(a) * pcd];
  };
  const seg = k.quality > 0.7 ? 24 : 14;
  k.finish(F.Alu);
  face(k, ring.map((a): P2 => [Math.cos(a) * hub, Math.sin(a) * hub]), [0, 1, 2, 3, 4].map((i) => circle(hole, seg, ...at(i))), front(hub));
  for (let i = 0; i < 5; i++) {
    const [x, y] = at(i);
    k.with([x, y, face0], () => {
      k.finish(F.Cast).turn([[0, hole], [-0.0018 * s, hole * 0.9], [-0.013 * s, hole * 0.88], [-0.016 * s, hole * 0.6], [-0.016 * s, 0]], "z", seg);
      k.with([0, 0, -0.0165 * s], () => k.finish(F.Steel).bolt(0.0084 * s, "z"));
    });
  }
  k.finish(F.Cast).turn([[f.mount, 0], [f.mount, hub * 0.9], [f.mount + 0.0015, hub * 0.94], [back(hub), hub]], "z", 48);
  // The cap: a ring let into the hub, a gentle dome.
  const cap = Math.min(0.031 * s, pcd - hole * 1.25);
  k.finish(F.Chrome).turn([[face0 - 0.001, cap * 1.02], [face0 + 0.0016, cap], [face0 + 0.0022, cap * 0.95], [face0 + 0.001, cap * 0.9]], "z", 40);
  k.finish(F.Cast).turn([[face0 + 0.0002, cap * 0.92], [face0 + 0.0028, cap * 0.84], [face0 + 0.0042, cap * 0.6], [face0 + 0.0048, cap * 0.3], [face0 + 0.005, 0]], "z", 40);
  valve(k, f, A, bore, half * 0.62);
  // Balance weights stuck into the barrel.
    for (let i = 0; i < 5; i++) {
    const a = 2.2 + i * 0.075;
    k.with([Math.cos(a) * (bore - 0.0016), Math.sin(a) * (bore - 0.0016), -half * 0.6], () => k.finish(F.Steel).box(0.0036, 0.0125 * s, 0.018 * s, 0.0008), [0, 0, a]);
  }
}

// The rubber valve with its cap, leaning in from the barrel.
function valve(k: Kit, f: Fit, a: number, r: number, z: number): void {
  const s = f.s;
  k.with([Math.cos(a) * r, Math.sin(a) * r, z], () => {
    along(k, [0.002, 0, -0.004], [-0.8, 0, 0.6], () => {
      k.finish(F.Rubber).turn([[-0.002, 0.0085 * s], [0.003, 0.008 * s], [0.006, 0.0052 * s], [0.02 * s, 0.004 * s], [0.02 * s, 0]], "y", 14);
      k.finish(F.Brass).cyl(0.0027 * s, 0.01, "y");
      k.with([0, 0.0265 * s, 0], () => k.finish(F.Black).cyl(0.0042 * s, 0.013 * s, "y"));
    });
  }, [0, 0, a]);
}

// A pressed steel wheel: the disc from the bolt circle, whose outer face is
// at z, sweeping to the barrel, with round holes for the hand and the air.
function steelWheel(k: Kit, f: Fit, z: number, outer: boolean): void {
  const { bore, half, heavy, s } = f;
  const thick = heavy ? 0.013 : 0.0055;
  const inner = heavy ? 0.139 : 0.031 * s;
  const flat = heavy ? 0.212 : 0.078 * s;
  const deep = z < 0;
  const n = heavy ? 10 : 12;
  const meet = deep ? z + (half * 0.6 - z) * 0.62 : heavy ? half * 0.35 : half * 0.45;
  const front = (r: number) => {
    const t = clamp((r - flat) / (bore + 0.002 - flat), 0, 1);
    if (deep) return lerp(z, meet, ease(t) * 0.75 + t * 0.25);
    // Out over the bolt circle, a rounded crown, then in to the barrel.
    const rise = heavy ? 0 : 0.016 * s;
    return lerp(z, meet, ease((t - 0.25) / 0.75)) + rise * Math.sin(clamp(t * 1.35, 0, 1) * Math.PI);
  };
  const mid = heavy ? lerp(flat, bore, 0.54) : lerp(flat, bore, 0.6);
  const hr = Math.min(heavy ? 0.024 : 0.0125 * s, (bore - flat) * 0.33);
  const slot: Window = { from: mid - hr, to: mid + hr, open: () => Math.asin(hr / mid), corner: [hr, hr], power: 2 };
  const paint = F.Cast;
  k.finish(paint);
  // The barrel; the inner of two wheels shows its other side.
  const wall = heavy ? 0.008 : 0.0045;
  const seat = f.flange - (f.flange - bore) * 0.48 - wall;
  barrel(k, f, half * 0.7, half - 0.012, seat, wall);
  k.turn([[half - 0.0126, seat], [half * 0.7, seat]], "z", k.quality > 0.7 ? 96 : 56);
  const ring = windowed(k, n, flat, bore + 0.002, slot, null, front, (r) => front(r) - thick, heavy ? 0.004 : 0.002, 0, paint, paint);
  const pcd = heavy ? 0.1675 : 0.0575 * s;
  const count = heavy ? 10 : 5;
  const hole = heavy ? 0.0135 : 0.0088 * s;
  const spots = Array.from({ length: count }, (_, i): P2 => {
    const a = ((i + 0.5) / count) * TAU;
    return [Math.cos(a) * pcd, Math.sin(a) * pcd];
  });
  const outline = ring.map((a): P2 => [Math.cos(a) * flat, Math.sin(a) * flat]);
  const holes = [circle(inner, 48), ...spots.map((p) => circle(hole, 14, ...p))];
  face(k, outline, holes, z);
  face(k, outline.map((p): P2 => [p[0], -p[1]]), holes.map((h) => h.map((p): P2 => [p[0], -p[1]])), z - thick, false);
  k.turn([[z, inner], [z - thick, inner]], "z", 48);
  // The weld that joins disc and barrel.
  if (outer) k.finish(F.Steel).turn([[meet - 0.001, bore - 0.004], [meet + 0.004, bore - 0.0005]], "z", 64);
  const v = Math.PI / n;
  if (heavy) {
    // A long bent valve that ends at a hand hole.
    k.finish(F.Brass).tube([[Math.cos(v) * bore, Math.sin(v) * bore, meet + 0.03], [Math.cos(v) * (bore - 0.018), Math.sin(v) * (bore - 0.018), meet + 0.036], [Math.cos(v) * (bore - 0.022), Math.sin(v) * (bore - 0.022), Math.min(half - 0.02, meet + 0.09)]], 0.004, 0.01);
  } else {
    valve(k, f, v, bore, half * 0.62);
  }
}

// The hub in the middle of a truck's wheel with its ten nuts.
function truckHub(k: Kit, z: number, reach: number, driven: boolean): void {
  k.round(10, "z", () => {
    k.with([0.1675, 0, z], () => {
      k.finish(F.Steel).ring(0.0225, 0.012, 0.005, "z");
      k.turn([[0.002, 0.0195], [0.005, 0.0195], [0.006, 0.0185], [0.028, 0.0185], [0.03, 0.0165], [0.03, 0.0115]], "z", 6);
      k.cyl(0.0112, 0.088, "z", 0.0112, 0.002);
    });
  }, TAU / 20);
  const r = 0.137;
  if (reach > z + 0.12) {
    // A driven axle's hub stands far out, the flange of its shaft bolted on.
    k.finish(F.Iron).turn([[z - 0.03, r], [z + 0.012, r], [z + 0.02, r - 0.008], [z + 0.05, r - 0.022], [reach - 0.045, r - 0.028], [reach - 0.03, r - 0.02], [reach - 0.016, r - 0.02]], "z", 64);
    k.finish(F.Cast).turn([[reach - 0.016, r - 0.017], [reach - 0.003, r - 0.017], [reach, r - 0.02], [reach, 0.055], [reach + 0.012, 0.045], [reach + 0.014, 0.04], [reach + 0.014, 0]], "z", 64);
    k.round(driven ? 12 : 8, "z", () => k.with([r - 0.033, 0, reach], () => k.finish(F.Steel).bolt(0.0085, "z")));
  } else {
    // The front hub with its cover.
    k.finish(F.Iron).turn([[z - 0.02, r], [z + 0.008, r], [z + 0.012, r - 0.004], [z + 0.014, 0.1], [z + 0.02, 0.094]], "z", 64);
    k.finish(F.Black).turn([[z + 0.012, 0.094], [z + 0.036, 0.09], [z + 0.046, 0.084], [z + 0.052, 0.07], [z + 0.054, 0.045], [z + 0.05, 0.04], [z + 0.05, 0]], "z", 56);
    k.round(6, "z", () => k.with([0.109, 0, z + 0.0135], () => k.finish(F.Steel).bolt(0.006, "z")));
  }
}

function vanHub(k: Kit, f: Fit, z: number): void {
  const { s } = f;
  k.round(5, "z", () => k.with([0.0575 * s, 0, z], () => k.finish(F.Steel).bolt(0.0105 * s, "z")), TAU / 10);
  k.finish(F.Black).turn([[z - 0.004, 0.033 * s], [z + 0.016, 0.0315 * s], [z + 0.021, 0.028 * s], [z + 0.023, 0.018 * s], [z + 0.0235, 0]], "z", 40);
}

// --- Brake --------------------------------------------------------------------------------

export function buildBrake(k: Kit, w: Wheel, layout: CarLayout): boolean {
  if (w.moto) return false;
  const f = fit(w, layout);
  const { s, disc: R, discZ: Z, discT: T } = f;
  const heavy = f.heavy;
  const hat = heavy ? R * 0.62 : Math.min(0.079 * s, R * 0.56);
  const inner = heavy ? R * 0.6 : lerp(hat, R, 0.17);
  const seg = k.quality > 0.7 ? 88 : 48;
  const plate = f.vented ? T * 0.29 : T / 2;

  // The friction ring: two plates with the vanes between them, or one.
  k.finish(F.Steel);
  const c = 0.0012;
  if (f.vented) {
    for (const side of [1, -1]) {
      const a = Z + side * (T / 2);
      const b = Z + side * (T / 2 - plate);
      const [lo, hi] = side > 0 ? [b, a] : [a, b];
      k.finish(F.Steel).turn([[lo, inner], [lo, R - c], [lo + c, R], [hi - c, R], [hi, R - c], [hi, inner], [lo, inner]], "z", seg);
    }
    const n = Math.round((heavy ? 36 : 44) * Math.max(0.6, k.quality));
    k.round(n, "z", (i) => {
      const long = i % 2 === 0;
      const from = long ? inner + 0.004 : lerp(inner, R, 0.4);
      k.finish(F.Cast).with([(from + R - 0.001) / 2, 0, Z], () => k.box(R - 0.001 - from, 0.005 * s, T - plate * 2 + 0.001, 0));
    });
  } else {
    k.turn([[Z - T / 2, inner], [Z - T / 2, R - c], [Z - T / 2 + c, R], [Z + T / 2 - c, R], [Z + T / 2, R - c], [Z + T / 2, inner]], "z", seg);
  }
  // The hat with the bolt circle, bolted between hub and wheel.
  const top = f.mount;
  const wall = heavy ? 0.012 : 0.0055 * s;
  const root = Z + T / 2 + 0.0002;
  const bore = heavy ? 0.1 : 0.033 * s;
  const count = heavy ? 10 : 5;
  const pcd = heavy ? 0.118 : Math.min(0.056 * s, hat * 0.74);
  const face1 = hat - (heavy ? 0.012 : 0.006 * s);
  k.finish(F.Iron).turn([[root, inner + 0.003], [root + 0.0015, hat + 0.003], [root + 0.004, hat], [top - 0.004, hat - 0.002], [top - 0.001, hat - 0.0035], [top, face1]], "z", 64);
  k.turn([[top - wall, bore], [top - wall, face1 - wall * 0.6], [root, hat - wall], [Z - T / 2 + plate, hat - wall], [Z - T / 2 + plate, inner]], "z", 64);
  const spots = Array.from({ length: count }, (_, i): P2 => {
    const a = ((i + 0.5) / count) * TAU;
    return [Math.cos(a) * pcd, Math.sin(a) * pcd];
  });
  const holeR = heavy ? 0.011 : 0.0068 * s;
  const a0 = TAU * 0.02;
  const screw: P2 = [Math.cos(a0) * pcd, Math.sin(a0) * pcd];
  face(k, circle(face1, 64), [circle(bore, 40), ...spots.map((p) => circle(holeR, 14, ...p)), circle(0.005 * s, 12, ...screw)], top);
  for (const p of spots) k.with([p[0], p[1], top], () => k.turn([[0, holeR], [-0.012 * s, holeR], [-0.012 * s, 0]], "z", 14));
  k.with([screw[0], screw[1], top], () => k.finish(F.Steel).turn([[-0.001, 0.0052 * s], [-0.0006, 0.0048 * s], [-0.0008, 0.0022 * s], [-0.003, 0.0022 * s], [-0.003, 0]], "z", 12));
  k.finish(F.Iron).turn([[top, bore], [top - wall, bore]], "z", 40);

  shield(k, f, hat);
  k.with([0, 0, 0], () => caliper(k, f, w.front, -(w.width / 2 + 0.03 * s)), [0, 0, f.caliper]);
  return true;
}

// The thin sheet behind the disc, open where the caliper sits, its edge
// turned towards the disc.
function shield(k: Kit, f: Fit, hat: number): void {
  const { disc: R, s } = f;
  const z = f.discZ - f.discT / 2 - (f.heavy ? 0.02 : 0.012 * s);
  const open = f.heavy ? 0.85 : 0.72;
  const from = f.caliper + open;
  const arc = TAU - open * 2;
  const seg = Math.round((k.quality > 0.7 ? 60 : 40) * (arc / TAU));
  const t = 0.0014;
  const lip = 0.008 * s;
  const r0 = hat * 0.72;
  const line: P2[] = [[z + 0.002, r0], [z + 0.002, lerp(r0, R, 0.3)], [z - 0.003, lerp(r0, R, 0.4)], [z - 0.003, lerp(r0, R, 0.78)], [z, lerp(r0, R, 0.86)], [z, R - 0.003], [z + 0.0015, R], [z + lip, R + 0.0015]];
  k.finish(F.Cast).turn([[z + 0.002 - t, r0], [z + 0.002 - t, hat * 0.96], [z + 0.002, hat * 0.96], [z + 0.002, r0]], "z", 48);
  const profile: P2[] = [...line.map((p): P2 => [p[0] - t, p[1] + (p[1] > R - 0.002 ? t : 0)]), ...[...line].reverse(), [line[0]![0] - t, line[0]![1]]];
  k.finish(F.Cast).turn(profile, "z", seg, arc, from);
}

// A bar with rounded edges and ends bent round the axle: from z[0] to z[1]
// and r[0] to r[1], half its angle on either side of 0.
function bow(k: Kit, z: P2, r: P2, half: number, edge: number): void {
  const n = Math.max(4, Math.round((half * r[1]) / 0.011 * Math.max(0.6, k.quality)));
  const hz = (z[1] - z[0]) / 2;
  const hr = (r[1] - r[0]) / 2;
  const e = Math.min(edge, hz * 0.95, hr * 0.95);
  const arc = k.quality > 0.7 ? 3 : 2;
  const rows: Vec3[][] = [];
  const mids: Vec3[] = [];
  const add = (a: number, less: number) => {
    const row: Vec3[] = [];
    const c = Math.max(e - less, 0.0002);
    for (const [sz, sr, from] of [[1, 1, 0], [-1, 1, 1], [-1, -1, 2], [1, -1, 3]] as const) {
      for (let i = 0; i <= arc; i++) {
        const q = (from + i / arc) * (Math.PI / 2);
        const pz = (z[0] + z[1]) / 2 + sz * (hz - e) + Math.cos(q) * c;
        const pr = (r[0] + r[1]) / 2 + sr * (hr - e) + Math.sin(q) * c;
        row.push([Math.cos(a) * pr, Math.sin(a) * pr, pz]);
      }
    }
    row.push(row[0]!);
    rows.push(row);
    mids.push([Math.cos(a) * (r[0] + r[1]) / 2, Math.sin(a) * (r[0] + r[1]) / 2, (z[0] + z[1]) / 2]);
  };
  const lip = e / r[1];
  const ends = k.quality > 0.7 ? [0, 0.4, 1] : [0, 1];
  for (const q of ends) add(-half + lip * (1 - Math.cos((q * Math.PI) / 2)) * 1, e * (1 - Math.sin((q * Math.PI) / 2)));
  for (let i = 1; i < n; i++) add(lerp(-half + lip, half - lip, i / n), 0);
  for (const q of [...ends].reverse()) add(half - lip * (1 - Math.cos((q * Math.PI) / 2)), e * (1 - Math.sin((q * Math.PI) / 2)));
  sheet(k, rows, (i, j) => [rows[i]![j]![0] - mids[i]![0], rows[i]![j]![1] - mids[i]![1], rows[i]![j]![2] - mids[i]![2]], true);
  for (const end of [0, rows.length - 1]) {
    const row = rows[end]!;
    const s = end ? 1 : -1;
    const a = end ? half : -half;
    const look: Vec3 = [-Math.sin(a) * s, Math.cos(a) * s, 0];
    sheet(k, [row, row.map(() => mids[end]!)], () => look, true, () => null);
  }
}

// A floating caliper with its carrier, built at the angle 0 of the disc.
function caliper(k: Kit, f: Fit, front: boolean, clearIn: number): void {
  const { disc: R, discZ: Z, discT: T } = f;
  const g = measure(f);
  const pad = 0.0115 * g;
  const span = 0.42; // half its angle
  const out = Math.min(R + 0.02 * g, f.bore - 0.0035);
  const over = R + 0.0045 * g;
  const zo = Z + T / 2 + pad; // the outer pad's back
  const zi = Z - T / 2 - pad;
  const finger = 0.0165 * g;
  const deep = 0.05 * g;

  // Pads: lining and back plate, standing out a little beside the caliper.
  for (const side of [1, -1]) {
    const f0 = Z + side * (T / 2 + 0.0004);
    const f1 = Z + side * (T / 2 + pad * 0.62);
    const f2 = Z + side * (T / 2 + pad);
    k.finish(F.Iron);
    arcPlate(k, R - 0.05 * g, R - 0.002, -span * 1.02, span * 1.02, f0, f1, 0.0008, 0.004);
    k.finish(F.Steel);
    arcPlate(k, R - 0.053 * g, R + 0.001, -span * 1.1, span * 1.1, f1, f2, 0.0006, 0.004);
  }

  // The claw outside: a rounded bar with two fingers on the pad.
  k.finish(F.Cast);
  const low = R - 0.02 * g;
  const inner1 = zi - 0.004 * g;
  const inner0 = zi - deep * 0.52;
  bow(k, [zo + 0.0003, zo + finger], [low, out], span, 0.006 * g);
  const tip = R - 0.051 * g;
  const at = (a: number, r: number): P2 => [Math.cos(a) * r, Math.sin(a) * r];
  const notch = 0.0145 * g;
  const claw: P2[] = [...[-1, -0.6, -0.2, 0.2, 0.6, 1].map((q) => at(span * 0.93 * q, low + 0.006 * g)), at(span * 0.84, tip), at(notch / tip, tip)];
  for (let i = 0; i <= 8; i++) claw.push([low - 0.004 * g - notch * 0.4 - notch * (1 - Math.sin((i / 8) * Math.PI)), notch * Math.cos((i / 8) * Math.PI)]);
  claw.push(at(-notch / tip, tip), at(-span * 0.84, tip));
  k.with([0, 0, zo + 0.0003 + finger * 0.44], () => k.plate(rounded(claw, 0.007 * g, k.quality), finger * 0.88, "z", 0.0032 * g));
  // Two arms over the disc; between them one looks at the pads.
  for (const side of [1, -1]) {
    k.with([0, 0, 0], () => bow(k, [inner0 + 0.004, zo + finger * 0.8], [over, out - 0.0002], span * 0.31, 0.004 * g), [0, 0, side * span * 0.66]);
  }
  // The inner side: the piston's housing in a rounded bar.
  bow(k, [inner0, inner1], [low - 0.006 * g, out], span, 0.007 * g);
  const pr = 0.0335 * g;
  const pc = R - 0.0265 * g;
  const round = k.quality > 0.7 ? 32 : 20;
  k.with([pc, 0, 0], () => {
    k.finish(F.Cast).turn([[zi - deep, 0], [zi - deep, pr * 0.6], [zi - deep * 0.98, pr * 0.68], [zi - deep * 0.93, pr * 0.74], [zi - deep * 0.84, pr * 0.77], [zi - deep * 0.78, pr * 0.82], [zi - deep * 0.72, pr * 0.93], [zi - deep * 0.64, pr], [zi - 0.0045 * g, pr], [zi - 0.003 * g, pr - 0.0015], [zi - 0.003 * g, pr * 0.8]], "z", round);
    k.finish(F.Rubber).turn([[zi - 0.0032 * g, pr * 0.84], [zi - 0.0018 * g, pr * 0.8], [zi - 0.0022 * g, pr * 0.74]], "z", round);
    k.with([0, 0, zi - 0.006 * g], () => k.finish(F.Chrome).cyl(pr * 0.74, 0.0118 * g, "z"));
  });

  // The carrier: a bracket round the disc, bolted to the knuckle, and the
  // guide pins in their boots.
  const arm = span * 1.3;
  const cz0 = zi - 0.013 * g;
  const cz1 = zi - 0.001 * g;
  k.finish(F.Iron);
  arcPlate(k, R - 0.072 * g, R - 0.054 * g, -arm, arm, cz0, cz1, 0.002);
  for (const side of [1, -1]) {
    const a0 = side * span * 1.1;
    const a1 = side * arm;
    const [lo, hi] = side > 0 ? [a0, a1] : [a1, a0];
    k.finish(F.Iron);
    arcPlate(k, R - 0.056 * g, R + 0.011 * g, lo, hi, cz0, cz1, 0.002, 0.003);
    arcPlate(k, R + 0.0035 * g, R + 0.0125 * g, lo, hi, cz0 + 0.002, zo + 0.002, 0.0015, 0.002);
    arcPlate(k, R - 0.03 * g, R + 0.0115 * g, lo, hi, zo - pad + 0.0015, zo + 0.002, 0.0015, 0.004);
    // Ear of the caliper, boot and pin.
    const am = (a0 + a1) / 2;
    const rp = R - 0.012 * g;
    k.with([Math.cos(am) * rp, Math.sin(am) * rp, 0], () => {
      k.with([0, 0, cz0 - 0.0075 * g], () => {
        k.finish(F.Rubber).turn([[-0.0085 * g, 0.0055 * g], [-0.007 * g, 0.0076 * g], [-0.0045 * g, 0.006 * g], [-0.002 * g, 0.0076 * g], [0.0005 * g, 0.006 * g], [0.003 * g, 0.0078 * g], [0.008 * g, 0.0078 * g]], "z", 18);
      });
      k.with([0, 0, cz0 - 0.0205 * g], () => {
        k.finish(F.Cast).cyl(0.0105 * g, 0.0095 * g, "z");
        k.with([0, 0, -0.0048 * g], () => k.finish(F.Steel).bolt(0.0062 * g, "z"), [0, Math.PI, 0]);
      });
    });
    k.finish(F.Cast);
    const root = side * span * 0.8;
    limb(k, [[[Math.cos(am) * rp, Math.sin(am) * rp, cz0 - 0.0205 * g], 0.02 * g, 0.009 * g], [[Math.cos(root) * rp, Math.sin(root) * rp, inner0 + 0.012 * g], 0.032 * g, 0.014 * g]], [0, 0, 1]);
    // The bolts into the knuckle.
    const ab = side * arm * 0.78;
    k.with([Math.cos(ab) * (R - 0.063 * g), Math.sin(ab) * (R - 0.063 * g), cz0], () => k.finish(F.Steel).bolt(0.0072 * g, "z"), [0, Math.PI, 0]);
  }

  // Bleed screw with its cap, and the hose on its banjo.
  const up = Math.cos(f.caliper) < 0 ? -1 : 1;
  k.with([pc + pr * 0.45, up * pr * 0.72, zi - deep * 0.62], () => {
    along(k, [0, 0, 0], [0.012, up * 0.03, -0.012], () => {
      k.finish(F.Steel).turn([[-0.004, 0.0062 * g], [0.006 * g, 0.0062 * g], [0.0062 * g, 0.004 * g], [0.012 * g, 0.0036 * g], [0.012 * g, 0]], "y", 6);
      k.finish(F.Rubber).with([0, 0.0145 * g, 0], () => k.cyl(0.0045 * g, 0.011 * g, "y", 0.0036 * g));
    });
  });
  const hy = -up * pr * 0.35;
  k.with([pc - pr * 0.1, hy, zi - deep], () => {
    k.finish(F.Steel).cyl(0.0095 * g, 0.012 * g, "z");
    k.with([0, 0, -0.0055 * g], () => k.bolt(0.0062 * g, "z"), [0, Math.PI, 0]);
  });
  const hz = zi - deep - 0.002 * g;
  const hx = pc - pr * 0.1;
  k.finish(F.Steel).tube([[hx, hy, hz], [hx + 0.004, hy + up * 0.024 * g, hz - 0.002]], 0.0052 * g);
  // The hose goes to its holder on the strut or the arm.
  const c = Math.cos(f.caliper);
  const sn = Math.sin(f.caliper);
  const hold: Vec3 = f.heavy ? [0.02, 0.24, hz - 0.14] : front ? [-0.03 * f.s, 0.165 * f.s, clearIn] : [0.115 * f.s, 0.052 * f.s, clearIn + 0.03 * f.s];
  const stop: Vec3 = [hold[0] * c + hold[1] * sn, hold[1] * c - hold[0] * sn, hold[2]];
  const start: Vec3 = [hx + 0.004, hy + up * 0.022 * g, hz - 0.002];
  const lead: Vec3 = [start[0], start[1] + up * 0.035 * g, hz - 0.006 * g];
  k.finish(F.Rubber).tube([start, lead, [lerp(lead[0], stop[0], 0.5), lerp(lead[1], stop[1], 0.35) + up * 0.02 * g, lerp(lead[2], stop[2], 0.8)], stop], 0.0052 * g, 0.05 * g);
  k.with(stop, () => {
    k.finish(F.Steel).cyl(0.0082 * g, 0.014 * g, "x");
    k.finish(F.Rubber).ring(0.0105 * g, 0.006 * g, 0.006 * g, "x");
  }, [0, 0, -f.caliper + (front ? Math.PI / 2 : 0)]);
}

// --- Corner -----------------------------------------------------------------------------------

export function buildCorner(k: Kit, w: Wheel, layout: CarLayout): boolean {
  if (w.moto) return false;
  const f = fit(w, layout);
  const rail = layout.parts.find((p) => p.id === "frame-rail-1");
  if (f.heavy) {
    beamCorner(k, w, f, rail ? [Math.abs(rail.center[2]), rail.center[1] - rail.size[1] / 2] : null);
    return true;
  }
  if (w.tucked) {
    tuckedCorner(k, w, f, layout);
    return true;
  }
  // The flat frame of a pickup lies at the height of the axle: its springs
  // hang beside the rails.
  if (w.front) strutCorner(k, w, layout, f);
  else if (f.steel || rail) beamCorner(k, w, f, rail ? [Math.abs(rail.center[2]) + rail.size[2] / 2 + 0.043, rail.center[1] + rail.size[1] / 2] : [Math.abs(w.center[2]) - w.width / 2 - 0.12, w.radius * 1.62]);
  else linkCorner(k, w, layout, f);
  return true;
}

// A wheel under the middle of the body. In front it turns in a fork with a
// spring on each leg, at the back it swings on an arm at each side. One of a
// close pair has the arm on its inner side and half of the stiff axle.
function tuckedCorner(k: Kit, w: Wheel, f: Fit, layout: CarLayout): void {
  const s = f.s * 0.8;
  const [x, y, zc] = w.center;
  const R = w.radius;
  const lone = zc === 0;
  const leg = w.width / 2 + 0.036;
  const hull = layout.hull;
  const roof = Math.min(...[-0.1, 0, 0.1].map((d) => hull.top(hull.station(x + d)))) - y - 0.06;
  const end = hubUnit(k, w, f);
  const sides = lone ? [1, -1] : [-1];
  k.finish(F.Steel);
  if (lone) k.with([0, 0, 0], () => k.cyl(0.0095, 2 * leg + 0.05, "z"));
  else k.with([0, 0, (end - zc) / 2], () => k.cyl(0.02, zc + end, "z"));
  if (w.front) {
    const crown = Math.min(R + 0.05, roof - 0.05);
    for (const side of sides) along(k, [0, 0, side * leg], [-0.05, crown, side * leg], (length) => {
      k.finish(F.Black).with([0, length * 0.3, 0], () => k.cyl(0.021 * s, length * 0.6, "y"));
      k.finish(F.Chrome).with([0, length * 0.7, 0], () => k.cyl(0.013 * s, length * 0.6, "y"));
      coil(k, length * 0.42, length * 0.93, 0.031 * s, s * 0.8);
      k.finish(F.Cast).with([0, 0, 0], () => k.cyl(0.026 * s, 0.03, "z"));
    });
    k.finish(F.Cast).with([-0.05, crown, 0], () => k.box(0.06, 0.03, 2 * leg + 0.07, 0.008));
    const top = Math.max(crown + 0.06, Math.min(roof, crown + 0.3));
    along(k, [-0.05, crown, 0], [-0.05 - (top - crown) * 0.15, top, 0], (length) => {
      k.finish(F.Steel).with([0, length / 2, 0], () => k.cyl(0.016, length, "y"));
      k.finish(F.Black).with([0, length * 0.6, 0], () => k.cyl(0.028, length * 0.6, "y"));
    });
    return;
  }
  const pivot: Vec3 = [R + 0.075, 0.025, 0];
  const head = Math.min(roof, Math.max(R * 1.25, 0.3));
  for (const side of sides) {
    const z = side * leg;
    k.finish(F.Black);
    limb(k, [[[-0.03, 0, z], 0.05, 0.02], [[0.1, 0.006, z], 0.045, 0.024], [[pivot[0], pivot[1], z], 0.05, 0.026]], [0, 1, 0]);
    k.finish(F.Steel).with([0, 0, z + side * 0.018], () => k.bolt(0.011, "z"), side > 0 ? [0, 0, 0] : [0, Math.PI, 0]);
    damper(k, [0.06, 0.03, z + side * 0.004], [0.02, head, z + side * 0.004], s);
  }
  k.finish(F.Black).with([pivot[0], pivot[1], lone ? 0 : -zc / 2 - leg / 2], () => k.cyl(0.02, lone ? 2 * leg + 0.03 : zc - leg + 0.03, "z"));
}

// The bearing with the hub's flange; a driven one takes the shaft's stub.
function hubUnit(k: Kit, w: Wheel, f: Fit): number {
  const { s, mount } = f;
  const back = mount - 0.0058 * s;
  const inner = f.discZ - f.discT / 2 - 0.014 * s;
  const end = Math.min(inner - 0.045 * s, -0.058 * s);
  k.finish(F.Steel).turn([[inner - 0.004, 0.032 * s], [back - 0.012 * s, 0.032 * s], [back - 0.009 * s, 0.062 * s], [back, 0.0645 * s], [back, 0.034 * s], [mount + 0.012 * s, 0.0315 * s], [mount + 0.014 * s, 0.03 * s], [mount + 0.014 * s, 0.022 * s], [mount + 0.004 * s, 0.019 * s], [mount + 0.004 * s, 0]], "z", 48);
  if (w.driven) k.with([0, 0, mount + 0.004 * s], () => k.bolt(0.0135 * s, "z"));
  k.finish(F.Cast).turn([[end, 0.03 * s], [end, 0.041 * s], [end + 0.002, 0.043 * s], [inner - 0.004, 0.046 * s], [inner, 0.043 * s], [inner, 0.03 * s]], "z", 48);
  k.finish(F.Black).turn([[end + 0.001, 0.0195 * s], [end + 0.001, 0.031 * s]], "z", 40);
  k.finish(F.Steel).turn([[end - (w.driven ? 0.012 : 0.004), 0], [end - (w.driven ? 0.012 : 0.004), 0.019 * s], [end + 0.004, 0.02 * s]], "z", 32);
  if (!w.driven) k.finish(F.Steel).turn([[end - 0.006 * s, 0], [end - 0.006 * s, 0.022 * s], [end - 0.004 * s, 0.026 * s], [end + 0.003, 0.03 * s]], "z", 32);
  return end;
}

// Lugs of the knuckle for the two bolts of the caliper's carrier.
function lugs(k: Kit, f: Fit, z: number, others: P2[] = []): void {
  const g = measure(f);
  const r = f.disc - 0.063 * g;
  const to = f.discZ - f.discT / 2 - 0.0245 * g;
  for (const side of [1, -1]) {
    const a = f.caliper + side * 0.42 * 1.3 * 0.78;
    const p: Vec3 = [Math.cos(a) * r, Math.sin(a) * r, to - 0.007];
    k.finish(F.Cast);
    limb(k, [[[Math.cos(a) * 0.03, Math.sin(a) * 0.03, z], 0.044 * f.s, 0.03], [[Math.cos(a) * r * 0.72, Math.sin(a) * r * 0.72, (z + p[2]) / 2], 0.027 * f.s, 0.02], [p, 0.023 * f.s, 0.013]], [0, 0, 1]);
  }
  // The web between the arms of the casting.
  const web: P2[] = [1, -1].map((side): P2 => [Math.cos(f.caliper + side * 0.4) * r * 0.8, Math.sin(f.caliper + side * 0.4) * r * 0.8]);
  const all = [...web, ...others].sort((a, b) => Math.atan2(a[1], a[0]) - Math.atan2(b[1], b[0]));
  k.finish(F.Cast).with([0, 0, z], () => k.plate(rounded(all, 0.02 * f.s, k.quality), 0.013 * f.s, "z", 0.003));
}

// A ball joint pointing up (or down): housing, boot and pin.
function ball(k: Kit, at: Vec3, r: number, up = 1): void {
  k.with(at, () => {
    k.finish(F.Steel).turn([[-r * 0.75, 0], [-r * 0.75, r * 0.6], [-r * 0.55, r * 0.9], [r * 0.2, r], [r * 0.45, r * 0.95], [r * 0.45, 0]], "y");
    k.finish(F.Rubber).turn([[r * 0.42, r * 0.86], [r * 0.7, r * 0.98], [r * 1.0, r * 0.88], [r * 1.35, r * 0.5], [r * 1.5, r * 0.44], [r * 1.5, 0]], "y");
    k.finish(F.Steel).cyl(r * 0.36, r * 4.4, "y");
  }, [0, 0, 0], [1, up, 1]);
}

// The spring round the damper with seats, stop, boot and mount: along +y,
// from the seat up to the mount at `to`.
function coil(k: Kit, from: number, to: number, r: number, s: number): void {
  const wire = 0.0062 * s;
  const length = to - from;
  const turns = Math.max(3, Math.min(6.5, length / (0.034 * s)));
  k.finish(F.Black).turn([[from - 0.01 * s, 0.024 * s], [from - 0.006 * s, r * 0.72], [from - 0.004 * s, r + wire * 1.6], [from + 0.007 * s, r + wire * 1.9], [from + 0.008 * s, r + wire * 1.6], [from, r + wire * 1.2], [from - 0.002 * s, r * 0.72], [from - 0.004 * s, 0.024 * s]], "y");
  k.finish(F.Steel).with([0, (from + to) / 2, 0], () => k.spring(r, wire, turns, length - wire * 2, "y"));
  k.finish(F.Black).turn([[to + 0.002, 0.012 * s], [to - 0.002, r * 0.7], [to - 0.008 * s, r + wire * 1.3], [to - 0.007 * s, r + wire * 1.9], [to + 0.004 * s, r + wire * 1.7], [to + 0.008 * s, r * 0.72], [to + 0.01 * s, 0.012 * s]], "y");
  const boot = length * 0.52;
  k.finish(F.Rubber).bellows([[0, to, 0], [0, to - boot, 0]], 0.0215 * s, 0.013 * s);
}

// Front: strut, knuckle, wishbone, tie rod, anti-roll bar.
function strutCorner(k: Kit, w: Wheel, layout: CarLayout, f: Fit): void {
  const { s } = f;
  const [x, y, zc] = w.center;
  const wide = Math.abs(zc);
  const inside = -(wide - Math.min(0.38, wide - 0.27));
  const hull = layout.hull;
  const roof = Math.min(...[-0.1, -0.04, 0.04].map((d) => hull.top(hull.station(x + d))));
  const top = clamp(roof - 0.07 - y, w.radius * 0.95, 0.54 * s);
  const end = hubUnit(k, w, f);
  lugs(k, f, end + 0.02 * s, [[0.02 * s, 0.056 * s], [0.052 * s, 0], [0.02 * s, -0.062 * s], [-0.012 * s, -0.066 * s], [-0.062 * s, -0.04 * s]]);

  // The strut stands inside the tyre, leaning in and back.
  const zs = -(w.width / 2 + 0.058 * s);
  const foot: Vec3 = [-0.004, 0.079 * s, zs + 0.01];
  const head: Vec3 = [-0.034, top, zs - 0.012];
  const seat = clamp(0.205 * s, 0.3 * (top - 0.07 * s), 0.46 * (top - 0.07 * s));
  const rc = 0.05 * s;
  along(k, foot, head, (length) => {
    const mount = length - 0.032 * s;
    k.finish(F.Black).turn([[-0.028 * s, 0], [-0.028 * s, 0.022 * s], [-0.024 * s, 0.0255 * s], [seat + 0.02, 0.0255 * s], [seat + lerp(0, mount - seat, 0.3), 0.0255 * s], [seat + lerp(0, mount - seat, 0.3) + 0.004, 0.02 * s], [seat + lerp(0, mount - seat, 0.3) + 0.005, 0.01 * s]], "y");
    k.finish(F.Chrome).with([0, (seat + length) / 2, 0], () => k.cyl(0.0105 * s, length - seat, "y"));
    coil(k, seat, mount, rc, s);
    // Top mount: rubber in a pressed plate with three studs, the rod's nut.
    k.with([0, mount, 0], () => {
      k.finish(F.Steel).ring(0.034 * s, 0.012 * s, 0.007 * s, "y");
      k.finish(F.Rubber).turn([[0.006 * s, 0.012 * s], [0.006 * s, 0.046 * s], [0.012 * s, 0.05 * s], [0.017 * s, 0.047 * s], [0.02 * s, 0.03 * s], [0.02 * s, 0.012 * s]], "y");
      const lobe = Array.from({ length: 48 }, (_, i): P2 => {
        const a = (i / 48) * TAU;
        const r = (0.0475 + 0.0085 * Math.cos(a * 3)) * s;
        return [Math.cos(a) * r, Math.sin(a) * r];
      });
      k.finish(F.Cast).with([0, 0.0155 * s, 0], () => k.plate(lobe, 0.0045 * s, "y", 0.001, [circle(0.03 * s, 32)]));
      k.turn([[0.0175 * s, 0.031 * s], [0.024 * s, 0.027 * s], [0.027 * s, 0.018 * s], [0.027 * s, 0.009 * s]], "y");
      k.round(3, "y", () => k.with([0.047 * s, 0.0178 * s, 0], () => {
        k.finish(F.Steel).bolt(0.0055 * s);
        k.cyl(0.003 * s, 0.026 * s, "y");
      }));
      k.with([0, 0.0268 * s, 0], () => k.finish(F.Steel).bolt(0.0085 * s));
    });
    // The bracket of the anti-roll bar's link.
    k.finish(F.Steel).with([0.03 * s, seat * 0.62, 0.0], () => k.box(0.03 * s, 0.028 * s, 0.006 * s, 0.0015));
    // The knuckle's clamp round the foot, with its slot and bolt.
    k.finish(F.Cast).with([0, 0.006 * s, 0], () => k.ring(0.034 * s, 0.0256 * s, 0.056 * s, "y"));
    for (const side of [1, -1]) k.with([-0.038 * s, 0.006 * s, side * 0.0075 * s], () => k.box(0.022 * s, 0.05 * s, 0.009 * s, 0.002));
    k.with([-0.04 * s, 0.006 * s, -0.012 * s], () => k.finish(F.Steel).bolt(0.0065 * s, "z"), [0, Math.PI, 0]);
  });

  // The knuckle: up to the clamp, down to the joint, back to the tie rod.
  const joint: Vec3 = [0.004, -0.112 * s, Math.min(-0.07 * s, end - 0.004)];
  const rod: Vec3 = [-0.112 * s, -0.062 * s, Math.min(end - 0.02 * s, -0.082 * s)];
  const mid = end + 0.018 * s;
  k.finish(F.Cast);
  limb(k, [[[0, 0.022 * s, mid], 0.066 * s, 0.03 * s], [[-0.001, 0.048 * s, mid - 0.012 * s], 0.05 * s, 0.028 * s], [[-0.003, 0.062 * s, lerp(mid, zs + 0.03 * s, 0.6)], 0.04 * s, 0.026 * s], [[-0.004, 0.083 * s, zs + 0.036 * s], 0.046 * s, 0.03 * s]], [0, 0, 1]);
  limb(k, [[[0, -0.024 * s, mid], 0.062 * s, 0.03 * s], [[0.002, -0.062 * s, mid - 0.002], 0.036 * s, 0.024 * s], [[0.004, -0.092 * s, joint[2]], 0.034 * s, 0.026 * s]], [0, 0, 1]);
  limb(k, [[[-0.018 * s, -0.018 * s, mid], 0.036 * s, 0.026 * s], [[-0.065 * s, -0.04 * s, mid - 0.012 * s], 0.022 * s, 0.02 * s], [[rod[0], -0.05 * s, rod[2]], 0.024 * s, 0.017 * s]], [0, 0, 1]);

  // The wishbone: a pressed shell with a raised edge, two bushes inside.
  const armY = joint[1] - 0.016 * s;
  const back = -0.27 * s;
  const reach = Math.min(-0.2, inside);
  const outline = rounded([[joint[0] + 0.026 * s, joint[2] + 0.018 * s], [joint[0] - 0.024 * s, joint[2] + 0.018 * s], [-0.05 * s, lerp(joint[2], reach, 0.36)], [-0.13 * s, lerp(joint[2], reach, 0.72)], [back - 0.018 * s, reach + 0.045 * s], [back - 0.018 * s, reach + 0.005], [back + 0.05 * s, reach], [-0.06 * s, lerp(joint[2], reach, 0.93)], [0.012 * s, reach - 0.004], [0.05 * s, reach - 0.004], [0.052 * s, lerp(joint[2], reach, 0.8)]], 0.026 * s, k.quality);
  const hollow = shrink(outline, 0.0085 * s);
  k.with([0, armY, 0], () => {
    k.finish(F.Iron).plate(outline, 0.022 * s, "y", 0.0022, [hollow]);
    k.plate(shrink(outline, 0.005 * s), 0.006 * s, "y", 0.001, [circle(0.016 * s, 20, -0.012 * s, lerp(joint[2], reach, 0.55)), circle(0.012 * s, 20, -0.115 * s, lerp(joint[2], reach, 0.86))]);
  });
  ball(k, [joint[0], joint[1] - 0.012 * s, joint[2]], 0.0165 * s);
  bush(k, [0.031 * s, armY, reach - 0.004], 0.0195 * s, 0.044 * s, "x");
  bush(k, [back + 0.012 * s, armY, reach + 0.02 * s], 0.029 * s, 0.032 * s, "y");
  clevis(k, [0.031 * s, armY, reach - 0.004], 0.0195 * s, 0.0475 * s, s);

  // Tie rod: joint, lock nut, rod, boot and the end of the steering rack.
  const rack: Vec3 = [rod[0] - 0.008, rod[1] + 0.006, inside];
  ball(k, [rod[0], rod[1] - 0.014 * s, rod[2]], 0.0125 * s);
  along(k, [rod[0], rod[1] - 0.014 * s, rod[2]], rack, (length) => {
    const boot = Math.min(0.12, length * 0.5);
    k.finish(F.Steel).with([0, 0.026 * s, 0], () => k.cyl(0.0095 * s, 0.05 * s, "y"));
    k.with([0, 0.056 * s, 0], () => k.turn([[-0.005 * s, 0], [-0.005 * s, 0.0115 * s], [0.005 * s, 0.0115 * s], [0.005 * s, 0]], "y", 6));
    k.with([0, length / 2, 0], () => k.cyl(0.0072 * s, length, "y"));
    k.finish(F.Rubber).bellows([[0, length - boot, 0], [0, length - 0.02, 0]], 0.024 * s, 0.0125);
    k.turn([[length - boot - 0.014, 0.0085 * s], [length - boot - 0.004, 0.0095 * s], [length - boot + 0.002, 0.022 * s]], "y");
    k.finish(F.Steel).with([0, length - 0.017, 0], () => k.ring(0.0255 * s, 0.02 * s, 0.005, "y"));
    k.finish(F.Iron).turn([[length - 0.024, 0], [length - 0.024, 0.0205 * s], [length - 0.004, 0.0205 * s], [length - 0.002, 0.0235 * s], [length + 0.006, 0.0235 * s], [length + 0.008, 0.0195 * s], [length + 0.028, 0.0195 * s], [length + 0.03, 0.018 * s], [length + 0.03, 0]], "y", 32);
  });

  // Anti-roll bar: its link in front of the strut, the bar's arm and the
  // bearing inside.
  const t = (seat * 0.62) / (top - 0.07 * s);
  const hook: Vec3 = [lerp(foot[0], head[0], t) + 0.041 * s, lerp(foot[1], head[1], t), lerp(foot[2], head[2], t) - 0.018 * s];
  const low: Vec3 = [0.082 * s, -0.05 * s, hook[2] - 0.004];
  along(k, low, hook, (length) => {
    k.finish(F.Steel).with([0, length / 2, 0], () => k.cyl(0.0052 * s, length, "y"));
    for (const h of [0, length]) {
      k.with([0, h, 0], () => {
        k.finish(F.Black).cyl(0.0115 * s, 0.015 * s, "z");
        k.with([0, 0, (h ? 1 : -1) * 0.0115 * s], () => k.finish(F.Rubber).cyl(0.0095 * s, 0.009 * s, "z"));
        k.finish(F.Steel).cyl(0.0042 * s, 0.05 * s, "z");
      });
    }
  });
  const bar = 0.0112 * s;
  k.finish(F.Steel).tube([[low[0] - 0.012, low[1] - 0.002, low[2] - 0.02 * s], [low[0] + 0.03, low[1] - 0.004, low[2] - 0.022 * s], [0.19 * s, low[1] - 0.03 * s, low[2] - 0.04 * s], [0.19 * s, low[1] - 0.03 * s, -wide]], bar, 0.05, false);
  k.with([low[0], low[1], low[2] - 0.02 * s], () => k.box(0.03 * s, 0.026 * s, 0.009 * s, 0.003));
  const hold = reach - 0.066 * s;
  k.with([0.19 * s, low[1] - 0.03 * s, hold], () => {
    k.finish(F.Rubber).with([0, 0, 0], () => k.box(0.036 * s, 0.034 * s, 0.028 * s, 0.008));
    k.finish(F.Black).with([0, -0.02 * s, 0], () => k.box(0.068 * s, 0.005, 0.026 * s, 0.0015));
    for (const side of [1, -1]) k.with([side * 0.026 * s, -0.0215 * s, 0], () => k.finish(F.Steel).bolt(0.0055 * s, "y"), [Math.PI, 0, 0]);
  });

  // The housing of the rack, from the boot to the middle of the car, where
  // the other half meets it.
  const [rx, ry] = rack;
  const from = rack[2] - 0.024;
  k.finish(F.Alu).with([rx, ry, 0], () => k.turn([[-wide, 0.0185 * s], [from - 0.075 * s, 0.0185 * s], [from - 0.07 * s, 0.021 * s], [from - 0.012 * s, 0.021 * s], [from - 0.006 * s, 0.0235 * s], [from, 0.0235 * s], [from, 0.012 * s]], "z", 40));
  if (!layout.parts.some((p) => p.id === "frame-rail-1")) frontCarrier(k, wide, armY, reach, [rx, ry], s, low[1] - 0.03 * s);
}

// The front axle carrier: a pressed frame bolted under the car that holds the
// wishbones, the steering rack and the anti-roll bar. One half of it.
function frontCarrier(k: Kit, wide: number, y: number, reach: number, rack: P2, s: number, barY: number): void {
  const z = reach - 0.07 * s;
  const dip = y - 0.022 * s;
  k.finish(F.Iron);
  // The side member, out to the bearing of the anti-roll bar in front.
  limb(k, [[[-0.32 * s, y + 0.004, z + 0.004], 0.052 * s, 0.03 * s], [[-0.25 * s, y, z], 0.062 * s, 0.05 * s], [[0.03 * s, y, z], 0.056 * s, 0.05 * s], [[0.14 * s, lerp(y, barY, 0.35), z], 0.05 * s, 0.036 * s], [[0.235 * s, barY - 0.034 * s, z], 0.066 * s, 0.018 * s]], [0, 1, 0], 6);
  // The cross member, lower in the middle: the exhaust runs above it.
  limb(k, [[[-0.18 * s, y, z], 0.22 * s, 0.042 * s], [[-0.175 * s, lerp(y, dip, 0.4), z - 0.07 * s], 0.17 * s, 0.038 * s], [[-0.17 * s, dip, z - 0.15 * s], 0.15 * s, 0.03 * s], [[-0.17 * s, dip, -wide], 0.148 * s, 0.03 * s]], [0, 1, 0], 6);
  // The feet of the rack.
  for (const q of [0.05, 0.2]) {
    if (z - q * s < -wide + 0.02) continue;
    k.with([rack[0], 0, z - q * s], () => {
      k.finish(F.Cast).with([0, rack[1], 0], () => k.ring(0.027 * s, 0.0185 * s, 0.026 * s, "z"));
      const base = lerp(y, dip, Math.min(1, q / 0.15)) + 0.011 * s;
      k.with([-0.026 * s, (rack[1] - 0.02 * s + base) / 2, 0], () => k.box(0.056 * s, Math.max(0.006, rack[1] - 0.022 * s - base), 0.024 * s, 0.003));
    });
  }
  // The long bolts to the body.
  for (const x of [-0.315, 0.09]) k.with([x * s, y + (x < 0 ? 0.019 : 0.018) * s, z], () => {
    k.finish(F.Rubber).turn([[0, 0.012 * s], [0, 0.024 * s], [0.006 * s, 0.027 * s], [0.016 * s, 0.026 * s], [0.022 * s, 0.019 * s], [0.022 * s, 0.012 * s]], "y");
    k.finish(F.Steel).with([0, 0.02 * s, 0], () => k.cyl(0.0065 * s, 0.06 * s, "y"));
  });
}

// An outline with its corners rounded.
function rounded(points: P2[], r: number, quality: number): P2[] {
  const out: P2[] = [];
  const n = points.length;
  const steps = quality > 0.7 ? 5 : 3;
  points.forEach((p, i) => {
    const a = points[(i + n - 1) % n]!;
    const b = points[(i + 1) % n]!;
    const la = Math.hypot(a[0] - p[0], a[1] - p[1]);
    const lb = Math.hypot(b[0] - p[0], b[1] - p[1]);
    const t = Math.min(r, la * 0.48, lb * 0.48);
    const from: P2 = [p[0] + ((a[0] - p[0]) / la) * t, p[1] + ((a[1] - p[1]) / la) * t];
    const to: P2 = [p[0] + ((b[0] - p[0]) / lb) * t, p[1] + ((b[1] - p[1]) / lb) * t];
    for (let j = 0; j <= steps; j++) {
      const u = j / steps;
      const q = (1 - u) ** 2;
      const m = 2 * u * (1 - u);
      out.push([from[0] * q + p[0] * m + to[0] * u * u, from[1] * q + p[1] * m + to[1] * u * u]);
    }
  });
  return out;
}

// The outline moved inwards by d.
function shrink(points: P2[], d: number): P2[] {
  const n = points.length;
  let area = 0;
  points.forEach((p, i) => {
    const q = points[(i + 1) % n]!;
    area += p[0] * q[1] - q[0] * p[1];
  });
  const side = area > 0 ? 1 : -1;
  return points.map((p, i) => {
    const a = points[(i + n - 1) % n]!;
    const b = points[(i + 1) % n]!;
    const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    return [p[0] - ((b[1] - a[1]) / l) * d * side, p[1] + ((b[0] - a[0]) / l) * d * side];
  });
}

// Rear of a car: a trailing arm, two links, the spring apart from the damper.
function linkCorner(k: Kit, w: Wheel, layout: CarLayout, f: Fit): void {
  const { s } = f;
  const wide = Math.abs(w.center[2]);
  const inside = -(wide - Math.min(0.38, wide - 0.27));
  const end = hubUnit(k, w, f);
  const mid = end + 0.018 * s;
  lugs(k, f, mid, [[-0.02 * s, 0.06 * s], [-0.056 * s, 0.012 * s], [-0.056 * s, -0.04 * s], [0.0, -0.05 * s], [0.045 * s, -0.045 * s]]);
  const zt = -(w.width / 2 + 0.038 * s); // clear of the tyre
  const roof = layout.hull.top(layout.hull.station(w.center[0])) - 0.12 - w.center[1];
  const top = clamp(Math.min(roof, 0.37 * s), 0.2, 0.5);

  // The carrier behind the hub with its arms.
  k.finish(F.Cast);
  const low: Vec3 = [-0.075 * s, -0.085 * s, end - 0.018 * s];
  const high: Vec3 = [-0.012 * s, 0.112 * s, end - 0.02 * s];
  const eye: Vec3 = [-0.112 * s, -0.012 * s, zt + 0.012 * s];
  const toe: Vec3 = [0.062 * s, -0.082 * s, end - 0.018 * s];
  limb(k, [[[0, 0.02 * s, mid], 0.06 * s, 0.028 * s], [[-0.006 * s, 0.07 * s, mid - 0.012 * s], 0.034 * s, 0.022 * s], [[high[0], high[1] - 0.004, high[2] + 0.004], 0.032 * s, 0.024 * s]], [0, 0, 1]);
  limb(k, [[[-0.008 * s, -0.018 * s, mid], 0.05 * s, 0.028 * s], [[-0.045 * s, -0.056 * s, mid - 0.01 * s], 0.032 * s, 0.022 * s], [[low[0], low[1], low[2] + 0.004], 0.032 * s, 0.024 * s]], [0, 0, 1]);
  limb(k, [[[-0.018 * s, -0.002, mid], 0.044 * s, 0.026 * s], [[-0.07 * s, -0.01 * s, mid - 0.018 * s], 0.028 * s, 0.022 * s], [[eye[0] + 0.012 * s, eye[1], eye[2] + 0.018 * s], 0.026 * s, 0.022 * s]], [0, 0, 1]);
  limb(k, [[[0.01 * s, -0.018 * s, mid], 0.044 * s, 0.026 * s], [[0.04 * s, -0.055 * s, mid - 0.01 * s], 0.026 * s, 0.02 * s], [[toe[0], toe[1], toe[2] + 0.004], 0.026 * s, 0.022 * s]], [0, 0, 1]);

  // The trailing arm: a flat blade bolted to the carrier, widening to the
  // big bush in its bracket ahead.
  const front: Vec3 = [Math.min(0.4 * s, w.radius * 1.32), 0.004, zt - 0.03 * s];
  // It ends ahead of the bearing, where a drive shaft comes in.
  k.finish(F.Cast);
  limb(k, [[[0.02 * s, 0, mid], 0.07 * s, 0.024 * s], [[0.05 * s, 0, mid - 0.014 * s], 0.068 * s, 0.022 * s], [[0.072 * s, 0, end - 0.001], 0.066 * s, 0.022 * s]], [0, 0, 1]);
  k.finish(F.Iron);
  limb(k, [[[0.05 * s, 0.002, end - 0.017 * s], 0.012 * s, 0.07 * s], [[0.09 * s, 0.0, end - 0.019 * s], 0.012 * s, 0.076 * s], [[0.15 * s, -0.004, lerp(end, front[2], 0.55)], 0.013 * s, 0.074 * s], [[0.26 * s, -0.002, front[2]], 0.014 * s, 0.062 * s], [[front[0] - 0.028 * s, front[1], front[2]], 0.02 * s, 0.05 * s]], [0, 1, 0], 4);
  for (const [bx, by] of [[0.07, 0.021], [0.07, -0.021]] as const) k.with([bx * s, by * s, end - 0.024 * s], () => k.finish(F.Steel).bolt(0.0072 * s, "z"), [0, Math.PI, 0]);
  bush(k, front, 0.031 * s, 0.05 * s, "z");
  // Its bracket hangs from the floor above.
  const hung = new THREE.Euler().setFromRotationMatrix(new THREE.Matrix4().makeBasis(new THREE.Vector3(0, 0, 1), new THREE.Vector3(-1, 0, 0), new THREE.Vector3(0, -1, 0)));
  k.with(front, () => clevis(k, [0, 0, 0], 0.029 * s, 0.056 * s, s), [hung.x, hung.y, hung.z]);

  // The spring link: a pressed trough that carries the spring.
  const zsp = lerp(low[2], inside, 0.52);
  const rs = Math.min(0.047 * s, Math.abs(inside - low[2]) * 0.27);
  const xs = low[0] - (w.driven ? 0.02 * s : 0.012 * s);
  const pan = rounded([[low[0] + 0.018 * s, low[2] + 0.014 * s], [low[0] - 0.02 * s, low[2] + 0.014 * s], [xs - rs - 0.016 * s, zsp + rs * 0.7], [xs - rs - 0.016 * s, zsp - rs * 0.7], [low[0] - 0.022 * s, inside - 0.014 * s], [low[0] + 0.02 * s, inside - 0.014 * s], [xs + rs + 0.016 * s, zsp - rs * 0.7], [xs + rs + 0.016 * s, zsp + rs * 0.7]], 0.03 * s, k.quality);
  k.with([0, low[1], 0], () => {
    k.finish(F.Iron).plate(pan, 0.028 * s, "y", 0.002, [shrink(pan, 0.0052 * s)]);
    k.with([0, -0.009 * s, 0], () => k.plate(shrink(pan, 0.003 * s), 0.005 * s, "y", 0.001));
  });
  bush(k, [low[0], low[1], low[2]], 0.0165 * s, 0.03 * s, "x", F.Steel);
  bush(k, [low[0], low[1], inside], 0.0175 * s, 0.034 * s, "x", F.Steel);
  const springTop = Math.min(0.155 * s, top * 0.6);
  const springLow = low[1] + 0.004 * s;
  k.with([xs, 0, zsp], () => {
    const wire = 0.0062 * s;
    k.finish(F.Rubber).ring(rs + wire * 1.5, rs * 0.5, 0.008 * s, "y");
    k.with([0, springLow, 0], () => k.finish(F.Rubber).ring(rs + wire * 1.3, rs * 0.55, 0.012 * s, "y"));
    k.finish(F.Steel).with([0, (springLow + springTop) / 2 + 0.002, 0], () => k.spring(rs, wire, Math.max(3.5, (springTop - springLow) / (0.036 * s)), springTop - springLow - wire * 2 - 0.004, "y"));
    k.with([0, springTop, 0], () => {
      k.finish(F.Rubber).turn([[-0.006 * s, rs * 0.6], [-0.006 * s, rs + wire * 1.3], [0.002 * s, rs + wire * 1.5], [0.002 * s, rs * 0.6]], "y");
      k.finish(F.Black).turn([[0.0015 * s, 0], [0.0015 * s, rs + wire * 1.9], [0.0065 * s, rs + wire * 1.9], [0.0075 * s, rs * 0.75], [0.018 * s, rs * 0.62], [0.018 * s, 0]], "y");
    });
    // The stop in the middle of the spring.
    k.with([0, springTop, 0], () => k.finish(F.Rubber).turn([[-0.06 * s, 0], [-0.058 * s, 0.008 * s], [-0.046 * s, 0.014 * s], [-0.038 * s, 0.011 * s], [-0.028 * s, 0.017 * s], [-0.018 * s, 0.013 * s], [0, 0.019 * s]], "y"));
  });

  // Upper link and track link, forged rods with an eye at both ends.
  const link = (a: Vec3, b: Vec3, sag: number, r: number) => {
    k.finish(F.Cast);
    limb(k, [[a, r * 1.5, r * 1.5], [[lerp(a[0], b[0], 0.22), lerp(a[1], b[1], 0.22) + sag * 0.6, lerp(a[2], b[2], 0.22)], r, r * 1.35], [[lerp(a[0], b[0], 0.5), lerp(a[1], b[1], 0.5) + sag, lerp(a[2], b[2], 0.5)], r * 0.9, r * 1.35], [[lerp(a[0], b[0], 0.78), lerp(a[1], b[1], 0.78) + sag * 0.6, lerp(a[2], b[2], 0.78)], r, r * 1.35], [b, r * 1.5, r * 1.5]]);
    bush(k, a, r * 0.98, 0.028 * s, "x", F.Steel);
    bush(k, b, r * 0.98, 0.03 * s, "x", F.Steel);
  };
  link(high, [high[0] - 0.004, high[1] + 0.008, inside], 0.016 * s, 0.0165 * s);
  link(toe, [toe[0] + 0.004, toe[1] + 0.012, inside], 0, 0.0135 * s);
  // Brackets of the axle carrier inside.
  clevis(k, [low[0], low[1], inside], 0.0175 * s, 0.037 * s, s);
  clevis(k, [high[0] - 0.004, high[1] + 0.008, inside], 0.0165 * s, 0.0335 * s, s);
  clevis(k, [toe[0] + 0.004, toe[1] + 0.012, inside], 0.0135 * s, 0.0335 * s, s);

  damper(k, eye, [eye[0] - 0.022 * s, top, zt - 0.004], s);

  // The rear axle carrier the links are bolted to: a pressed upright on each
  // side, two tubes across that pass under the final drive or the exhaust.
  const zc = inside - 0.05 * s;
  const upright = rounded([[low[0] - 0.03 * s, low[1] - 0.032 * s], [toe[0] + 0.036 * s, toe[1] - 0.026 * s], [toe[0] + 0.036 * s, toe[1] + 0.05 * s], [high[0] + 0.036 * s, high[1] + 0.042 * s], [high[0] - 0.04 * s, high[1] + 0.042 * s], [low[0] - 0.03 * s, low[1] + 0.045 * s]], 0.022 * s, k.quality);
  k.finish(F.Iron).with([0, 0, zc], () => {
    k.plate(upright, 0.028 * s, "z", 0.004, [rounded([[low[0] + 0.03 * s, low[1] + 0.032 * s], [toe[0] - 0.012 * s, toe[1] + 0.034 * s], [high[0] + 0.004 * s, high[1] - 0.035 * s]], 0.014 * s, k.quality)]);
  });
  for (const [cx, cy] of [[low[0], low[1]], [toe[0], toe[1] + 0.012]] as const) {
    k.tube([[cx, cy, zc], [cx, cy, zc - 0.05 * s], [cx, cy - 0.036 * s, zc - 0.15 * s], [cx, cy - 0.036 * s, -wide]], 0.0205 * s, 0.06, false);
  }
  k.with([high[0] - 0.002, high[1] + 0.04 * s, zc], () => {
    k.finish(F.Rubber).turn([[0, 0.012 * s], [0, 0.026 * s], [0.006 * s, 0.029 * s], [0.018 * s, 0.028 * s], [0.024 * s, 0.02 * s], [0.024 * s, 0.012 * s]], "y");
    k.finish(F.Steel).with([0, 0.02 * s, 0], () => k.cyl(0.0065 * s, 0.06 * s, "y"));
  });
}

// A plain damper between two eyes, the lower one on its bolt.
function damper(k: Kit, low: Vec3, high: Vec3, s: number): void {
  along(k, low, high, (length) => {
    k.finish(F.Black).turn([[0.012 * s, 0], [0.014 * s, 0.017 * s], [0.02 * s, 0.0215 * s], [length * 0.5, 0.0215 * s], [length * 0.5 + 0.003, 0.0195 * s], [length * 0.5 + 0.003, 0.008 * s]], "y");
    k.finish(F.Chrome).with([0, length * 0.72, 0], () => k.cyl(0.0062 * s, length * 0.5, "y"));
    k.finish(F.Black).turn([[length * 0.56, 0.0225 * s], [length * 0.56 + 0.002, 0.0238 * s], [length * 0.93, 0.0238 * s], [length * 0.95, 0.018 * s], [length * 0.955, 0]], "y");
    k.turn([[length * 0.92, 0.0225 * s], [length * 0.56, 0.0225 * s]], "y");
    k.finish(F.Rubber).with([0, length * 0.965, 0], () => k.cyl(0.018 * s, length * 0.03, "y"));
    // The mount: a small cast bracket with two bolts.
    k.finish(F.Cast).with([0, length * 0.99, 0], () => k.box(0.085 * s, 0.012 * s, 0.042 * s, 0.004));
    for (const side of [1, -1]) k.with([side * 0.031 * s, length * 0.99 + 0.006 * s, 0], () => k.finish(F.Steel).bolt(0.0058 * s));
  });
  bush(k, low, 0.0185 * s, 0.032 * s, "z", F.Steel);
}

// A rigid axle's end: tube or forged beam, leaf spring under the frame (an
// air spring where there is none), damper.
function beamCorner(k: Kit, w: Wheel, f: Fit, rail: [number, number] | null): void {
  const heavy = f.heavy;
  const wide = Math.abs(w.center[2]);
  const y = w.center[1];
  const u = heavy ? 1 : 0.62;
  const steered = heavy && w.front;
  const clear = -(w.width / 2 + 0.02); // inside of the tyre
  const zr = rail ? Math.min(clear - 0.045 * u, rail[0] - wide) : clear - 0.14;
  const under = rail ? Math.max(rail[1] - y, 0.12 * u) : 0.3; // the frame's lower edge
  const axle = steered ? -0.05 : 0;
  const tube = heavy ? (w.front ? 0.06 : 0.078) : 0.037;

  if (heavy) {
    const z = f.discZ - f.discT;
    // The hub's drum inside the disc, the seal and the caliper's bracket.
    k.finish(F.Iron).turn([[z - 0.03, 0.06], [z - 0.03, 0.105], [z - 0.02, 0.112], [z + 0.01, 0.112], [z + 0.03, 0.096], [f.mount - 0.016, 0.096], [f.mount - 0.016, 0.181], [f.mount - 0.013, 0.184], [f.mount - 0.0005, 0.184], [f.mount - 0.0005, 0.137], [f.mount + 0.008, 0.136], [f.mount + 0.011, 0.13], [f.mount + 0.011, 0.09], [f.mount + 0.006, 0.084], [f.mount + 0.006, 0]], "z", 64);
    // The wheel's studs in the flange.
    k.round(10, "z", () => k.with([0.1675, 0, f.mount + 0.018], () => k.finish(F.Steel).cyl(0.0105, 0.044, "z")), TAU / 20);
    k.finish(F.Cast).turn([[z - 0.052, 0.05], [z - 0.05, 0.128], [z - 0.034, 0.13], [z - 0.032, 0.1]], "z", 56);
    k.round(12, "z", () => k.with([0.118, 0, z - 0.0505], () => k.finish(F.Steel).bolt(0.007, "z"), [0, Math.PI, 0]));
    const r = f.disc - 0.063 * (f.disc / 0.156);
    for (const side of [1, -1]) {
      const a = f.caliper + side * 0.42;
      k.finish(F.Cast);
      limb(k, [[[Math.cos(a) * 0.07, Math.sin(a) * 0.07, z - 0.044], 0.07, 0.022], [[Math.cos(a) * (r + 0.012), Math.sin(a) * (r + 0.012), z - 0.044], 0.05, 0.02]], [0, 0, 1]);
    }
    if (steered) {
      steerHead(k, z - 0.05, axle, clear);
    } else {
      k.finish(F.Iron).turn([[Math.min(clear - 0.02, z - 0.16), tube], [z - 0.12, tube], [z - 0.08, tube + 0.012], [z - 0.045, tube + 0.02]], "z", 40);
    }
  } else {
    const end = hubUnit(k, w, f);
    lugs(k, f, end + 0.02, [[-0.05, 0.02], [-0.02, -0.052], [0.045, -0.03]]);
    k.finish(F.Iron).turn([[end - 0.03, tube], [end - 0.018, tube + 0.004], [end - 0.012, 0.062], [end - 0.002, 0.064], [end + 0.004, 0.06], [end + 0.004, 0.042]], "z", 40);
    k.round(4, "z", () => k.with([0.053, 0, end - 0.012], () => k.finish(F.Steel).bolt(0.0065, "z"), [0, Math.PI, 0]), Math.PI / 4);
  }
  // The axle in to the middle of the car, or to where the layout's one starts.
  if (!steered) {
    const from = heavy ? clear - 0.01 : -0.08;
    const to = heavy ? Math.min(zr - 0.1, clear - 0.05) : w.driven ? -(wide - 0.13) : -wide;
    if (to < from) k.finish(F.Iron).turn([[to, 0], [to, tube], [from, tube], [from, 0]], "z", 40);
  }

  const wsp = heavy ? 0.09 : 0.062;
  if (!rail) {
    // Air spring on its bracket, the damper behind it.
    const base = axle + tube + 0.012;
    const high = Math.max(under, base + 0.16);
    k.with([0, 0, zr], () => {
      k.finish(F.Iron).with([0, base - 0.004, 0], () => k.box(0.3, 0.022, 0.13, 0.006));
      for (const side of [1, -1]) k.finish(F.Steel).tube([[side * 0.08, base + 0.01, 0.05], [side * 0.08, axle - tube - 0.01, 0.05], [side * 0.08, axle - tube - 0.01, -0.05], [side * 0.08, base + 0.01, -0.05]], 0.009, 0.03);
      const r = 0.105;
      k.finish(F.Black).turn([[base + 0.006, 0], [base + 0.006, r * 0.72], [base + 0.03, r * 0.76], [base + 0.06, r * 0.7]], "y");
      k.finish(F.Rubber).turn([[base + 0.045, r * 0.7], [base + 0.03, r * 0.82], [base + 0.036, r * 0.94], [base + 0.058, r], [high - 0.03, r * 1.02], [high - 0.012, r * 0.97], [high - 0.004, r * 0.86]], "y");
      k.finish(F.Steel).turn([[high - 0.008, r * 0.86], [high - 0.004, r * 0.93], [high + 0.002, r * 0.93], [high + 0.004, r * 0.88], [high + 0.004, 0]], "y");
      for (const side of [1, -1]) k.with([side * 0.05, high + 0.004, 0], () => k.bolt(0.01));
    });
    damper(k, [-0.19, axle - 0.01, zr], [-0.23, high + 0.05, zr], 1.5);
    return;
  }

  // Leaves: the main one with rolled eyes, shorter ones under it.
  const long = heavy ? (w.dual ? 0.6 : 0.72) : 0.56;
  const leaf = heavy ? 0.017 : 0.0085;
  const count = heavy ? 3 : 3;
  const seat = axle + tube + 0.012 * u;
  const main = seat + leaf * count;
  const rise = clamp(under - main - 0.055 * u, 0.02, heavy ? 0.12 : 0.1);
  const bow = (x: number) => rise * (x / long) ** 2;
  k.with([0, 0, zr], () => {
    for (let i = 0; i < count; i++) {
      const reach = long * [1, 0.8, 0.56][i]!;
      const base = main - leaf * (i + 0.5);
      const n = k.quality > 0.7 ? 20 : 12;
      k.finish(F.Steel);
      const line: P2[] = [];
      for (let j = 0; j <= n; j++) {
        const x = lerp(-reach, reach, j / n);
        line.push([x, base + bow(x) + leaf * 0.46]);
      }
      for (let j = n; j >= 0; j--) {
        const x = lerp(-reach, reach, j / n);
        const thin = i === 0 ? 1 : 1 - 0.45 * clamp((Math.abs(x) / reach - 0.85) / 0.15, 0, 1);
        line.push([x, base + bow(x) + leaf * (0.46 - 0.92 * thin)]);
      }
      k.plate(line, wsp, "z", 0.001);
    }
    // Eyes, the fixed bracket ahead and the shackle behind.
    const er = heavy ? 0.03 : 0.0175;
    const eyeY = main + rise + er * 0.62;
    const roof = Math.max(under, eyeY + er * 1.3);
    for (const side of [1, -1]) {
      const at: Vec3 = [side * (long + er * 0.6), eyeY, 0];
      k.finish(F.Steel).with(at, () => k.ring(er, er * 0.62, wsp, "z"));
      k.finish(F.Rubber).with(at, () => k.ring(er * 0.64, er * 0.4, wsp * 1.02, "z", 0.001));
      k.finish(F.Steel).with(at, () => {
        k.cyl(er * 0.4, wsp * 1.45, "z");
        k.with([0, 0, wsp * 0.725], () => k.bolt(er * 0.5, "z"));
      });
      for (const q of [1, -1]) {
        const z = q * (wsp * 0.5 + 0.007 * u);
        k.finish(F.Iron);
        if (side > 0) {
          k.with([0, 0, z], () => k.plate(rounded([[at[0] - er * 1.2, at[1] - er * 0.9], [at[0] + er * 1.2, at[1] - er * 0.9], [at[0] + er * 1.9, roof], [at[0] - er * 2.6, roof]], er * 0.8, k.quality), 0.009 * u, "z", 0.0015));
        } else {
          const up: P2 = [at[0] - er * 0.7, Math.max(at[1] + er * 2.2, roof - er * 0.2)];
          k.with([0, 0, z], () => k.plate(rounded([[at[0] - er * 0.95, at[1] - er * 0.95], [at[0] + er * 0.95, at[1] - er * 0.95], [up[0] + er * 0.95, up[1] + er * 0.95], [up[0] - er * 0.95, up[1] + er * 0.95]], er * 0.9, k.quality), 0.009 * u, "z", 0.0015));
          if (q > 0) k.finish(F.Steel).with([up[0], up[1], 0], () => k.cyl(er * 0.42, wsp * 1.5, "z"));
        }
      }
    }
    // The seat on the axle, the plate under it and the two U-bolts.
    k.finish(F.Iron).with([0, axle + tube * 0.72, 0], () => k.box(heavy ? 0.24 : 0.13, tube * 0.56 + 0.024 * u, wsp * 1.12, 0.006 * u));
    k.with([0, axle - tube - 0.008 * u, 0], () => k.box(heavy ? 0.24 : 0.13, 0.016 * u, wsp * 1.5, 0.004 * u));
    k.with([0, main + 0.007 * u, 0], () => k.box(heavy ? 0.2 : 0.11, 0.014 * u, wsp * 1.1, 0.004 * u));
    for (const side of [1, -1]) {
      const x = side * (heavy ? 0.082 : 0.045);
      const z = wsp * 0.5 + 0.011 * u;
      const r = 0.0095 * u;
      const bottom = axle - tube - 0.045 * u;
      k.finish(F.Steel).tube([[x, bottom, z], [x, main + 0.014 * u + r, z], [x, main + 0.014 * u + r, -z], [x, bottom, -z]], r, 0.025 * u);
      for (const q of [1, -1]) k.with([x, axle - tube - 0.016 * u, q * z], () => k.bolt(0.013 * u, "y"), [Math.PI, 0, 0]);
    }
    // The bump stop.
    k.finish(F.Rubber).turn([[main + 0.014 * u, 0.036 * u], [main + 0.026 * u, 0.034 * u], [main + 0.05 * u, 0.022 * u], [main + 0.054 * u, 0]], "y");
  });
  // The damper leans from the axle up to the frame, beside the leaves.
  const zd = zr + (heavy ? (w.dual ? -0.13 : 0.12) : 0.075);
  const zi = heavy && !w.dual ? Math.min(zd, clear - 0.045) : zd;
  damper(k, [heavy ? 0.13 : -0.07, axle - 0.01, zi], [heavy ? 0.24 : -0.17, heavy ? under + 0.14 : Math.max(under + 0.06, 0.27), zi], heavy ? 1.7 : 0.95);
}

// The steered end of a truck's front axle: king pin, knuckle and tie rod.
function steerHead(k: Kit, z: number, axle: number, clear: number): void {
  const pin = z - 0.075;
  // The forged beam bends up to the pin's boss.
  k.finish(F.Iron);
  limb(k, [[[0, axle, clear - 0.08], 0.1, 0.12], [[0, axle + 0.004, pin - 0.09], 0.095, 0.115], [[0, 0, pin - 0.03], 0.1, 0.11], [[0, 0.004, pin], 0.095, 0.105]]);
  k.finish(F.Cast).with([0, 0.004, pin], () => {
    for (const side of [1, -1]) {
      k.with([0, side * 0.082, 0], () => {
        k.cyl(0.046, 0.05, "y");
        k.with([0, side * 0.025, 0], () => {
          k.finish(F.Steel).cyl(0.034, 0.012, "y");
          k.round(4, "y", () => k.with([0.025, side * 0.006, 0], () => k.bolt(0.0045), [side > 0 ? 0 : Math.PI, 0, 0]));
        });
      });
      k.finish(F.Cast);
      limb(k, [[[0, side * 0.082, 0.01], 0.085, 0.046], [[0, side * 0.07, 0.05], 0.1, 0.05], [[0, side * 0.045, 0.085], 0.12, 0.05]]);
    }
    k.finish(F.Steel).cyl(0.024, 0.2, "y");
  });
  // Arm and tie rod behind the axle.
  const joint: Vec3 = [-0.2, -0.085, pin - 0.06];
  k.finish(F.Iron);
  limb(k, [[[-0.03, -0.08, pin + 0.02], 0.06, 0.04], [[-0.12, -0.09, pin - 0.02], 0.045, 0.034], [joint, 0.05, 0.03]]);
  ball(k, [joint[0], joint[1] - 0.035, joint[2]], 0.026);
  k.finish(F.Steel).tube([[joint[0], joint[1] - 0.037, joint[2] - 0.01], [joint[0], joint[1] - 0.037, clear - 0.42]], 0.02);
  k.with([joint[0], joint[1] - 0.037, joint[2] - 0.09], () => k.finish(F.Iron).ring(0.027, 0.019, 0.05, "z"));
}

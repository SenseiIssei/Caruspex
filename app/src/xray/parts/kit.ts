// The building kit for the parts under the skin: engines, gearboxes, wheels,
// seats. A part is put together from turned, milled, bent and pressed pieces,
// and every piece has a surface (cast aluminium, steel, rubber ...), yet the
// whole part is one geometry and one draw call: the surface is a number per
// vertex, and the material looks its colour up (look.ts).
import * as THREE from "three";
import type { Vec3 } from "../layout";

// The surfaces. Own is the colour of the part's group (the blue of the
// cooling, the green of the traction battery): use it sparingly, as the
// colour that tells what the part belongs to.
export const F = {
  Own: 0,
  Alu: 1, // machined aluminium, bright
  Cast: 2, // cast aluminium, grey and dull
  Steel: 3,
  Iron: 4, // cast iron, dark grey
  Black: 5, // black plastic
  Rubber: 6,
  Copper: 7,
  Brass: 8,
  Chrome: 9,
  Heat: 10, // an exhaust manifold's brown metal
  Orange: 11, // high voltage cable
  Light: 12, // light plastic, a tank or a label
  Red: 13,
  Fabric: 14,
  Leather: 15,
} as const;
export type Finish = (typeof F)[keyof typeof F];

export type P2 = [number, number];
export type Axis = "x" | "y" | "z";

export class Kit {
  // 1 on a computer, about 0.5 on a phone: how finely round things are cut.
  readonly quality: number;
  private pos: number[] = [];
  private nor: number[] = [];
  private fin: number[] = [];
  private idx: number[] = [];
  private stack: THREE.Matrix4[] = [];
  private m = new THREE.Matrix4();
  private f: Finish = F.Cast;

  constructor(quality = 1) {
    this.quality = quality;
  }

  // The number of segments of a circle of radius r, at least 8.
  seg(r: number, full = 1): number {
    const n = Math.sqrt(Math.max(0.0005, r)) * 110 * this.quality * full;
    return Math.max(8, Math.min(96, Math.round(n / 2) * 2));
  }

  finish(f: Finish): this {
    this.f = f;
    return this;
  }

  // --- Where the next piece goes ------------------------------------------------
  // with(...) places everything the function builds: moved, then turned
  // (radians about x, y, z), then scaled.
  with(at: Vec3, build: () => void, turn: Vec3 = [0, 0, 0], scale: number | Vec3 = 1): this {
    this.stack.push(this.m.clone());
    const s = typeof scale === "number" ? new THREE.Vector3(scale, scale, scale) : new THREE.Vector3(...scale);
    this.m.multiply(new THREE.Matrix4().compose(new THREE.Vector3(...at), new THREE.Quaternion().setFromEuler(new THREE.Euler(...turn)), s));
    const before = this.f;
    build();
    this.f = before;
    this.m = this.stack.pop()!;
    return this;
  }

  // n copies round an axis through the origin.
  round(n: number, axis: Axis, build: (i: number) => void, start = 0): this {
    for (let i = 0; i < n; i++) {
      const a = start + (i / n) * Math.PI * 2;
      this.with([0, 0, 0], () => build(i), axis === "x" ? [a, 0, 0] : axis === "y" ? [0, a, 0] : [0, 0, a]);
    }
    return this;
  }

  // n copies in a row, centred on the origin.
  row(n: number, step: Vec3, build: (i: number) => void): this {
    for (let i = 0; i < n; i++) {
      const k = i - (n - 1) / 2;
      this.with([step[0] * k, step[1] * k, step[2] * k], () => build(i));
    }
    return this;
  }

  // --- Pieces ----------------------------------------------------------------------

  // Raw triangles; normals from the faces when none are given.
  mesh(position: ArrayLike<number>, normal: ArrayLike<number>, index: ArrayLike<number>): this {
    const base = this.pos.length / 3;
    const v = new THREE.Vector3();
    const nm = new THREE.Matrix3().getNormalMatrix(this.m);
    for (let i = 0; i < position.length; i += 3) {
      v.set(position[i]!, position[i + 1]!, position[i + 2]!).applyMatrix4(this.m);
      this.pos.push(v.x, v.y, v.z);
      v.set(normal[i]!, normal[i + 1]!, normal[i + 2]!).applyMatrix3(nm).normalize();
      this.nor.push(v.x, v.y, v.z);
      this.fin.push(this.f);
    }
    const flip = this.m.determinant() < 0;
    for (let i = 0; i < index.length; i += 3) this.idx.push(base + index[i]!, base + index[i + (flip ? 2 : 1)]!, base + index[i + (flip ? 1 : 2)]!);
    return this;
  }

  geometry(geo: THREE.BufferGeometry): this {
    const p = geo.getAttribute("position");
    const n = geo.getAttribute("normal");
    const index = geo.index ? geo.index.array : Uint32Array.from({ length: p.count }, (_, i) => i);
    this.mesh(p.array, n.array, index);
    geo.dispose();
    return this;
  }

  // A box with rounded edges (r, 0 for sharp ones), centred.
  box(x: number, y: number, z: number, r = Math.min(x, y, z) * 0.12): this {
    const c = Math.min(r, Math.min(x, y, z) * 0.499);
    if (c < 0.0004) return this.geometry(new THREE.BoxGeometry(x, y, z));
    const n = c > 0.012 && this.quality > 0.7 ? 3 : c > 0.004 ? 2 : 1;
    // Each face with its rim: a grid whose outer bands bend round the edge.
    const position: number[] = [];
    const normal: number[] = [];
    const index: number[] = [];
    const h = [x / 2, y / 2, z / 2];
    const band = (half: number): [number, number][] => {
      const out: [number, number][] = [];
      for (let i = 0; i <= n; i++) out.push([-(half - c), -Math.tan(((1 - i / n) * Math.PI) / 4)]);
      for (let i = 0; i <= n; i++) out.push([half - c, Math.tan(((i / n) * Math.PI) / 4)]);
      return out;
    };
    for (let axis = 0; axis < 3; axis++) {
      const u = (axis + 1) % 3;
      const w = (axis + 2) % 3;
      const us = band(h[u]!);
      const ws = band(h[w]!);
      for (const side of [1, -1]) {
        const base = position.length / 3;
        for (const [pu, du] of us) {
          for (const [pw, dw] of ws) {
            const d = [0, 0, 0];
            d[axis] = side;
            d[u] = du;
            d[w] = dw;
            const l = Math.hypot(d[0]!, d[1]!, d[2]!);
            const q = [0, 0, 0];
            q[axis] = side * (h[axis]! - c);
            q[u] = pu;
            q[w] = pw;
            for (let i = 0; i < 3; i++) {
              position.push(q[i]! + (d[i]! / l) * c);
              normal.push(d[i]! / l);
            }
          }
        }
        const W = ws.length;
        for (let i = 0; i + 1 < us.length; i++) {
          for (let j = 0; j + 1 < W; j++) {
            const a = base + i * W + j;
            const quad = side > 0 ? [a, a + W, a + W + 1, a, a + W + 1, a + 1] : [a, a + W + 1, a + W, a, a + 1, a + W + 1];
            index.push(...quad);
          }
        }
      }
    }
    return this.mesh(position, normal, index);
  }

  // A turned piece: a profile of [distance along the axis, radius], turned
  // round it. Corners sharper than about 30 degrees stay sharp. Going along
  // +axis the outside of the piece is on the outside. arc: part of a turn.
  turn(profile: P2[], axis: Axis = "x", segments?: number, arc = Math.PI * 2, from = 0): this {
    const max = Math.max(...profile.map((p) => p[1]));
    const n = segments ?? this.seg(max);
    const position: number[] = [];
    const normal: number[] = [];
    const index: number[] = [];
    // The profile with doubled points at its corners.
    const pts: { a: number; r: number; na: number; nr: number }[] = [];
    const dirs = profile.slice(1).map((p, i): P2 => {
      const q = profile[i]!;
      const l = Math.hypot(p[0] - q[0], p[1] - q[1]) || 1;
      return [(p[0] - q[0]) / l, (p[1] - q[1]) / l];
    });
    const strips: [number, number][] = [];
    profile.forEach((p, i) => {
      const before = dirs[i - 1];
      const after = dirs[i];
      const smooth = before && after && before[0] * after[0] + before[1] * after[1] > 0.86;
      const add = (d: P2) => pts.push({ a: p[0], r: p[1], na: -d[1], nr: d[0] }) - 1;
      if (smooth) {
        const d: P2 = [before[0] + after[0], before[1] + after[1]];
        const l = Math.hypot(...d);
        const k = add([d[0] / l, d[1] / l]);
        strips[strips.length - 1]![1] = k;
        strips.push([k, k]);
      } else {
        if (before) strips[strips.length - 1]![1] = add(before);
        if (after) {
          const k = add(after);
          strips.push([k, k]);
        }
      }
    });
    const rows = pts.length;
    for (let s = 0; s <= n; s++) {
      const t = from + (s / n) * arc;
      const c = Math.cos(t);
      const q = Math.sin(t);
      for (const p of pts) {
        if (axis === "x") {
          position.push(p.a, p.r * c, p.r * q);
          normal.push(p.na, p.nr * c, p.nr * q);
        } else if (axis === "y") {
          position.push(p.r * q, p.a, p.r * c);
          normal.push(p.nr * q, p.na, p.nr * c);
        } else {
          position.push(p.r * c, p.r * q, p.a);
          normal.push(p.nr * c, p.nr * q, p.na);
        }
      }
    }
    for (let s = 0; s < n; s++) {
      for (const [a, b] of strips) {
        if (a === b) continue;
        const p = s * rows + a;
        const q = s * rows + b;
        const p1 = p + rows;
        const q1 = q + rows;
        if (pts[a]!.r > 1e-6) index.push(p, p1, q);
        if (pts[b]!.r > 1e-6) index.push(p1, q1, q);
      }
    }
    return this.mesh(position, normal, index);
  }

  // A cylinder along an axis, centred, with a small chamfer; r2: the radius
  // at the + end.
  cyl(r: number, length: number, axis: Axis = "x", r2 = r, chamfer = Math.min(r, r2, length) * 0.12): this {
    const h = length / 2;
    const c = chamfer;
    return this.turn([[-h, 0], [-h, Math.max(0, r - c)], [-h + c, r], [h - c, r2], [h, Math.max(0, r2 - c)], [h, 0]], axis);
  }

  // A ring or pipe piece: outer and inner radius, length along the axis.
  ring(outer: number, inner: number, length: number, axis: Axis = "x", chamfer = Math.min(outer - inner, length) * 0.18): this {
    const h = length / 2;
    const c = chamfer;
    return this.turn([[-h, inner], [-h, outer - c], [-h + c, outer], [h - c, outer], [h, outer - c], [h, inner], [-h, inner]], axis);
  }

  sphere(r: number, scale: Vec3 = [1, 1, 1]): this {
    const n = this.seg(r);
    return this.with([0, 0, 0], () => this.geometry(new THREE.SphereGeometry(r, n, Math.max(6, n / 2))), [0, 0, 0], scale);
  }

  // A donut, the ring lying across the axis.
  torus(r: number, thick: number, axis: Axis = "x", arc = Math.PI * 2): this {
    const geo = new THREE.TorusGeometry(r, thick, Math.max(8, this.seg(thick)), this.seg(r, arc / (Math.PI * 2)), arc);
    if (axis === "x") geo.rotateY(Math.PI / 2);
    else if (axis === "y") geo.rotateX(Math.PI / 2);
    return this.geometry(geo);
  }

  // A plate cut to an outline (any closed outline, counter-clockwise or not)
  // lying in the plane across the axis, thick along it, centred, edges
  // bevelled. For axis z the outline is (x, y); for x it is (z, y); for y it
  // is (x, z).
  plate(points: P2[], thick: number, axis: Axis = "z", bevel = Math.min(0.003, thick * 0.2), holes: P2[][] = []): this {
    const shape = new THREE.Shape(points.map((p) => new THREE.Vector2(...p)));
    for (const h of holes) shape.holes.push(new THREE.Path(h.map((p) => new THREE.Vector2(...p))));
    const geo = new THREE.ExtrudeGeometry(shape, { depth: Math.max(1e-4, thick - bevel * 2), bevelEnabled: bevel > 0, bevelThickness: bevel, bevelSize: bevel, bevelOffset: -bevel, bevelSegments: bevel > 0.003 ? 3 : 1, curveSegments: 1 });
    geo.translate(0, 0, bevel - thick / 2);
    // Round outlines get round normals, corners stay sharp.
    const smooth = softened(geo, 0.6);
    if (axis !== "z") {
      // Two axes change places, which turns the faces round.
      const m = new THREE.Matrix4();
      if (axis === "x") m.set(0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1);
      else m.set(1, 0, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1);
      smooth.applyMatrix4(m);
      const i = smooth.index!.array;
      for (let t = 0; t < i.length; t += 3) [i[t + 1], i[t + 2]] = [i[t + 2]!, i[t + 1]!];
    }
    return this.geometry(smooth);
  }

  // A bent pipe or cable through points, its corners rounded; the ends open
  // or closed with a flat cap.
  tube(points: Vec3[], radius: number, bend = radius * 3, caps = true): this {
    const path = bentPath(points, bend, this.quality);
    const sides = Math.max(6, Math.min(24, this.seg(radius)));
    const frames = frame(path);
    const position: number[] = [];
    const normal: number[] = [];
    const index: number[] = [];
    path.forEach((p, i) => {
      const { n, b } = frames[i]!;
      for (let s = 0; s <= sides; s++) {
        const a = (s / sides) * Math.PI * 2;
        const x = n.clone().multiplyScalar(Math.cos(a)).addScaledVector(b, Math.sin(a));
        position.push(p.x + x.x * radius, p.y + x.y * radius, p.z + x.z * radius);
        normal.push(x.x, x.y, x.z);
      }
    });
    const W = sides + 1;
    for (let i = 0; i + 1 < path.length; i++) {
      for (let s = 0; s < sides; s++) {
        const a = i * W + s;
        index.push(a, a + 1, a + W, a + W, a + 1, a + W + 1);
      }
    }
    if (caps) {
      for (const end of [0, path.length - 1]) {
        const base = position.length / 3;
        const t = frames[end]!.t.clone().multiplyScalar(end === 0 ? -1 : 1);
        position.push(path[end]!.x, path[end]!.y, path[end]!.z);
        normal.push(t.x, t.y, t.z);
        for (let s = 0; s <= sides; s++) {
          const q = (end * W + s) * 3;
          position.push(position[q]!, position[q + 1]!, position[q + 2]!);
          normal.push(t.x, t.y, t.z);
        }
        for (let s = 0; s < sides; s++) index.push(...(end === 0 ? [base, base + 2 + s, base + 1 + s] : [base, base + 1 + s, base + 2 + s]));
      }
    }
    return this.mesh(position, normal, index);
  }

  // A corrugated hose: like tube, its radius waving between r and r * 0.86.
  bellows(points: Vec3[], radius: number, pitch: number, bend = radius * 3): this {
    const path = bentPath(points, bend, 1);
    let length = 0;
    const curve = new THREE.CatmullRomCurve3(path, false, "centripetal", 0);
    length = curve.getLength();
    const n = Math.max(4, Math.round((length / pitch) * 4));
    const even = curve.getSpacedPoints(n);
    const frames = frame(even);
    const sides = this.seg(radius);
    const position: number[] = [];
    const normal: number[] = [];
    const index: number[] = [];
    even.forEach((p, i) => {
      const { n: a0, b, t } = frames[i]!;
      const wave = [1, 0.93, 0.86, 0.93][i % 4]!;
      const lean = [0, 0.7, 0, -0.7][i % 4]!;
      for (let s = 0; s <= sides; s++) {
        const a = (s / sides) * Math.PI * 2;
        const x = a0.clone().multiplyScalar(Math.cos(a)).addScaledVector(b, Math.sin(a));
        position.push(p.x + x.x * radius * wave, p.y + x.y * radius * wave, p.z + x.z * radius * wave);
        x.addScaledVector(t, lean).normalize();
        normal.push(x.x, x.y, x.z);
      }
    });
    const W = sides + 1;
    for (let i = 0; i < n; i++) for (let s = 0; s < sides; s++) index.push(i * W + s, i * W + s + 1, (i + 1) * W + s, (i + 1) * W + s, i * W + s + 1, (i + 1) * W + s + 1);
    return this.mesh(position, normal, index);
  }

  // A coil spring along an axis, centred.
  spring(r: number, wire: number, turns: number, length: number, axis: Axis = "y"): this {
    const n = Math.round(turns * Math.max(12, 24 * this.quality));
    const pts: Vec3[] = [];
    for (let i = 0; i <= n; i++) {
      const a = (i / n) * turns * Math.PI * 2;
      const h = -length / 2 + (i / n) * length;
      const c = Math.cos(a) * r;
      const s = Math.sin(a) * r;
      pts.push(axis === "y" ? [c, h, s] : axis === "x" ? [h, c, s] : [c, s, h]);
    }
    return this.tube(pts, wire, 0);
  }

  // A hexagon bolt: washer and head standing on the origin along +axis.
  bolt(size = 0.006, axis: Axis = "y"): this {
    const s = size;
    const hex: [Axis, number][] = [[axis, 6]];
    for (const [a, n] of hex) {
      this.turn([[0, 0], [0, s * 1.25], [s * 0.22, s * 1.25], [s * 0.22, 0]], a, Math.max(10, this.seg(s)));
      this.turn([[s * 0.2, 0], [s * 0.2, s], [s * 0.95, s], [s * 1.05, s * 0.86], [s * 1.05, 0]], a, n);
    }
    return this;
  }

  get triangles(): number {
    return this.idx.length / 3;
  }

  // Lets the caller move all points and normals built so far, in place.
  bend(move: (position: number[], normal: number[]) => void): void {
    move(this.pos, this.nor);
  }

  // The finished part, in as few bytes as it needs: positions as floats,
  // normals and surfaces in bytes.
  build(): THREE.BufferGeometry {
    const geo = new THREE.BufferGeometry();
    geo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(this.pos), 3));
    const n = new Int8Array((this.nor.length / 3) * 4);
    for (let i = 0, k = 0; i < this.nor.length; i += 3, k += 4) {
      n[k] = Math.round(this.nor[i]! * 127);
      n[k + 1] = Math.round(this.nor[i + 1]! * 127);
      n[k + 2] = Math.round(this.nor[i + 2]! * 127);
      n[k + 3] = this.fin[i / 3]!;
    }
    // Four bytes per vertex: the normal, and the surface in the fourth.
    const packed = new THREE.InterleavedBuffer(n, 4);
    geo.setAttribute("normal", new THREE.InterleavedBufferAttribute(packed, 3, 0, true));
    geo.setAttribute("aFinish", new THREE.InterleavedBufferAttribute(packed, 1, 3, false));
    geo.setIndex(this.pos.length / 3 > 65535 ? new THREE.BufferAttribute(new Uint32Array(this.idx), 1) : new THREE.BufferAttribute(new Uint16Array(this.idx), 1));
    geo.computeBoundingSphere();
    return geo;
  }
}

// --- Outlines ------------------------------------------------------------------

export function circle(r: number, n = 24, cx = 0, cy = 0): P2[] {
  return Array.from({ length: n }, (_, i): P2 => [cx + Math.cos((i / n) * Math.PI * 2) * r, cy + Math.sin((i / n) * Math.PI * 2) * r]);
}

// A gear or toothed pulley: n teeth between two radii.
export function gear(r: number, tooth: number, n: number): P2[] {
  const out: P2[] = [];
  for (let i = 0; i < n; i++) {
    for (const [k, q] of [[0, r - tooth], [0.28, r - tooth], [0.42, r], [0.78, r], [0.92, r - tooth]] as const) {
      const a = ((i + k) / n) * Math.PI * 2;
      out.push([Math.cos(a) * q, Math.sin(a) * q]);
    }
  }
  return out;
}

// The belt round several pulleys lying in one plane, in order round it: the
// outline of a loop over circles [x, y, radius], all turning the same way.
export function belt(pulleys: [number, number, number][], n = 14): P2[] {
  const out: P2[] = [];
  const count = pulleys.length;
  const tangent = (a: [number, number, number], b: [number, number, number]) => {
    const dx = b[0] - a[0];
    const dy = b[1] - a[1];
    const l = Math.hypot(dx, dy);
    return Math.atan2(dy, dx) - Math.acos(Math.max(-1, Math.min(1, (a[2] - b[2]) / l)));
  };
  for (let i = 0; i < count; i++) {
    const p = pulleys[i]!;
    const from = tangent(pulleys[(i + count - 1) % count]!, p);
    let to = tangent(p, pulleys[(i + 1) % count]!);
    while (to < from) to += Math.PI * 2;
    const k = Math.max(1, Math.ceil(((to - from) / (Math.PI * 2)) * n * 2));
    for (let j = 0; j <= k; j++) {
      const a = from + ((to - from) * j) / k;
      out.push([p[0] + Math.cos(a) * p[2], p[1] + Math.sin(a) * p[2]]);
    }
  }
  return out;
}

// --- Helpers --------------------------------------------------------------------

function bentPath(points: Vec3[], bend: number, quality: number): THREE.Vector3[] {
  const pts = points.map((p) => new THREE.Vector3(...p));
  if (pts.length < 3 || bend < 1e-4) return pts;
  const out: THREE.Vector3[] = [pts[0]!];
  for (let i = 1; i < pts.length - 1; i++) {
    const cur = pts[i]!;
    const a = pts[i - 1]!.clone().sub(cur);
    const b = pts[i + 1]!.clone().sub(cur);
    const la = a.length();
    const lb = b.length();
    a.divideScalar(la || 1);
    b.divideScalar(lb || 1);
    const angle = Math.acos(Math.max(-1, Math.min(1, a.dot(b))));
    const turn = Math.PI - angle;
    if (turn < 0.05) {
      out.push(cur);
      continue;
    }
    const t = Math.min(bend * Math.tan(turn / 2), la * 0.49, lb * 0.49);
    const s = cur.clone().addScaledVector(a, t);
    const e = cur.clone().addScaledVector(b, t);
    const w = Math.sin(angle / 2);
    const k = Math.max(2, Math.ceil((turn / 0.2) * Math.max(0.6, quality)));
    for (let j = 0; j <= k; j++) {
      const u = j / k;
      const c0 = (1 - u) * (1 - u);
      const c1 = 2 * w * u * (1 - u);
      const c2 = u * u;
      out.push(s.clone().multiplyScalar(c0).addScaledVector(cur, c1).addScaledVector(e, c2).divideScalar(c0 + c1 + c2));
    }
  }
  out.push(pts[pts.length - 1]!);
  return out.filter((p, i) => i === 0 || p.distanceToSquared(out[i - 1]!) > 1e-12);
}

// Frames along a path that do not twist.
function frame(path: THREE.Vector3[]): { t: THREE.Vector3; n: THREE.Vector3; b: THREE.Vector3 }[] {
  const out: { t: THREE.Vector3; n: THREE.Vector3; b: THREE.Vector3 }[] = [];
  let n = new THREE.Vector3();
  path.forEach((_, i) => {
    const t = path[Math.min(path.length - 1, i + 1)]!.clone().sub(path[Math.max(0, i - 1)]!).normalize();
    if (i === 0) {
      n = Math.abs(t.y) < 0.9 ? new THREE.Vector3(0, 1, 0) : new THREE.Vector3(1, 0, 0);
    }
    n = n.clone().addScaledVector(t, -n.dot(t)).normalize();
    out.push({ t, n, b: new THREE.Vector3().crossVectors(t, n) });
  });
  return out;
}

// Normals averaged over neighbouring faces that meet at less than `angle`
// (radians), sharp elsewhere.
function softened(geo: THREE.BufferGeometry, angle: number): THREE.BufferGeometry {
  const src = geo.index ? geo.toNonIndexed() : geo;
  const p = src.getAttribute("position").array;
  const faces = p.length / 9;
  const face = new Float32Array(faces * 3);
  const at = new Map<string, number[]>();
  const key = (i: number) => `${Math.round(p[i]! * 1e5)},${Math.round(p[i + 1]! * 1e5)},${Math.round(p[i + 2]! * 1e5)}`;
  for (let f = 0; f < faces; f++) {
    const o = f * 9;
    const ax = p[o + 3]! - p[o]!;
    const ay = p[o + 4]! - p[o + 1]!;
    const az = p[o + 5]! - p[o + 2]!;
    const bx = p[o + 6]! - p[o]!;
    const by = p[o + 7]! - p[o + 1]!;
    const bz = p[o + 8]! - p[o + 2]!;
    const n = [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx];
    const l = Math.hypot(n[0]!, n[1]!, n[2]!) || 1;
    for (let i = 0; i < 3; i++) face[f * 3 + i] = n[i]! / l;
    for (let c = 0; c < 3; c++) {
      const k = key(o + c * 3);
      const list = at.get(k);
      if (list) list.push(f);
      else at.set(k, [f]);
    }
  }
  const limit = Math.cos(angle);
  const normal = new Float32Array(p.length);
  for (let f = 0; f < faces; f++) {
    for (let c = 0; c < 3; c++) {
      const o = f * 9 + c * 3;
      let x = 0;
      let y = 0;
      let z = 0;
      for (const g of at.get(key(o))!) {
        const d = face[f * 3]! * face[g * 3]! + face[f * 3 + 1]! * face[g * 3 + 1]! + face[f * 3 + 2]! * face[g * 3 + 2]!;
        if (d < limit) continue;
        x += face[g * 3]!;
        y += face[g * 3 + 1]!;
        z += face[g * 3 + 2]!;
      }
      const l = Math.hypot(x, y, z) || 1;
      normal[o] = x / l;
      normal[o + 1] = y / l;
      normal[o + 2] = z / l;
    }
  }
  // Shared corners again.
  const map = new Map<string, number>();
  const pos: number[] = [];
  const nor: number[] = [];
  const index: number[] = [];
  for (let i = 0; i < p.length; i += 3) {
    const k = `${key(i)}|${Math.round(normal[i]! * 50)},${Math.round(normal[i + 1]! * 50)},${Math.round(normal[i + 2]! * 50)}`;
    let v = map.get(k);
    if (v === undefined) {
      v = pos.length / 3;
      map.set(k, v);
      pos.push(p[i]!, p[i + 1]!, p[i + 2]!);
      nor.push(normal[i]!, normal[i + 1]!, normal[i + 2]!);
    }
    index.push(v);
  }
  const out = new THREE.BufferGeometry();
  out.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  out.setAttribute("normal", new THREE.Float32BufferAttribute(nor, 3));
  out.setIndex(index);
  return out;
}

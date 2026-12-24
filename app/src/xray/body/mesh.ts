// The skin of a body from a function: a mesh of even squares on the surface
// where the function is zero, and cuts along curves drawn on it. The body of
// a car is one smooth function (surface.ts); doors, lids, panes and lamps
// are then cut out of the finished skin, so every edge lies exactly on its
// curve and both sides of a joint follow the same surface.
//
// Only the left half (z >= 0) is built; the scene draws it a second time
// mirrored.

// Negative inside, positive outside, about the distance to the skin near it.
export type Field = (x: number, y: number, z: number) => number;

export interface Bounds3 {
  min: [number, number, number];
  max: [number, number, number];
}

const H = 0.0015;

export class Skin {
  // Three numbers per vertex, three vertices and one label per triangle.
  pos: number[] = [];
  nor: number[] = [];
  tri: number[] = [];
  label: number[] = [];
  // Vertices of a crease come in pairs at one place, one per side with its
  // own normal: the pair shares a root, and no later cut may move it.
  root = new Map<number, number>();
  // Where the triangles are large (heavy/skin.ts): vertices of earlier cuts,
  // which no later one may slide away. The small ones of a car need none.
  fixed: Set<number> | null = null;
  readonly f: Field;

  constructor(f: Field) {
    this.f = f;
  }

  get vertices(): number {
    return this.pos.length / 3;
  }

  // Moves a vertex on to the skin (Newton steps along the gradient) and
  // takes the gradient there as its normal.
  settle(v: number, steps = 2): void {
    const { pos, f } = this;
    let x = pos[3 * v]!;
    let y = pos[3 * v + 1]!;
    let z = pos[3 * v + 2]!;
    const middle = z === 0;
    for (let i = 0; i < steps; i++) {
      const c = f(x, y, z);
      const gx = (f(x + H, y, z) - c) / H;
      const gy = (f(x, y + H, z) - c) / H;
      const gz = middle ? 0 : (f(x, y, z + H) - c) / H;
      const g = gx * gx + gy * gy + gz * gz;
      if (g < 1e-6) break;
      const k = Math.max(-0.02, Math.min(0.02, c / g));
      x -= k * gx;
      y -= k * gy;
      z = middle ? 0 : Math.max(0, z - k * gz);
    }
    pos[3 * v] = x;
    pos[3 * v + 1] = y;
    pos[3 * v + 2] = z;
  }

  // The normal at a point, seen a little to one side of an edge when the
  // skin is creased there.
  normalAt(v: number, dx = 0, dy = 0, dz = 0): void {
    const { pos, nor, f } = this;
    const x = pos[3 * v]! + dx;
    const y = pos[3 * v + 1]! + dy;
    const z = pos[3 * v + 2]! + dz;
    const h = 0.002;
    let nx = f(x + h, y, z) - f(x - h, y, z);
    let ny = f(x, y + h, z) - f(x, y - h, z);
    let nz = pos[3 * v + 2] === 0 ? 0 : f(x, y, z + h) - f(x, y, z - h);
    const l = Math.hypot(nx, ny, nz) || 1;
    nx /= l;
    ny /= l;
    nz /= l;
    nor[3 * v] = nx;
    nor[3 * v + 1] = ny;
    nor[3 * v + 2] = nz;
  }

  add(x: number, y: number, z: number): number {
    this.pos.push(x, y, z);
    this.nor.push(0, 1, 0);
    return this.vertices - 1;
  }

  clone(v: number): number {
    const { pos, nor } = this;
    pos.push(pos[3 * v]!, pos[3 * v + 1]!, pos[3 * v + 2]!);
    nor.push(nor[3 * v]!, nor[3 * v + 1]!, nor[3 * v + 2]!);
    return this.vertices - 1;
  }
}

// Surface nets: one vertex in every cell the skin passes through, one square
// for every edge of the grid that crosses it. Blocks of cells far from the
// skin are skipped whole; slack is how much steeper than a distance the field
// may be without losing cells to that. Under the windows of a flat car it is
// about twice as steep: at 1.35 a Corvette had 288 open edges there.
export function meshField(f: Field, bounds: Bounds3, cell: number, slack = 2.1): Skin {
  const skin = new Skin(f);
  const [x0, y0] = bounds.min;
  const nx = Math.ceil((bounds.max[0] - x0) / cell) + 1;
  const ny = Math.ceil((bounds.max[1] - y0) / cell) + 1;
  const nz = Math.ceil(bounds.max[2] / cell) + 2;
  // The first layer of cells straddles the middle of the car.
  const z0 = -cell / 2;
  const values = new Float32Array(nx * ny * nz).fill(NaN);
  const at = (i: number, j: number, k: number) => {
    const n = (i * ny + j) * nz + k;
    let v = values[n]!;
    if (v !== v) {
      v = f(x0 + i * cell, y0 + j * cell, z0 + k * cell);
      if (v === 0) v = 1e-9;
      values[n] = v;
    }
    return v;
  };
  const cells: number[] = [];
  const vertexOf = new Map<number, number>();
  const visit = (i: number, j: number, k: number, size: number) => {
    if (i >= nx - 1 || j >= ny - 1 || k >= nz - 1) return;
    if (size === 1) {
      cells.push(i, j, k);
      return;
    }
    const half = (size * cell) / 2;
    const v = f(x0 + i * cell + half, y0 + j * cell + half, z0 + k * cell + half);
    if (Math.abs(v) > half * 1.732 * slack + 0.004) return;
    const s = size / 2;
    for (let a = 0; a < 2; a++) for (let b = 0; b < 2; b++) for (let c = 0; c < 2; c++) visit(i + a * s, j + b * s, k + c * s, s);
  };
  for (let i = 0; i < nx; i += 8) for (let j = 0; j < ny; j += 8) for (let k = 0; k < nz; k += 8) visit(i, j, k, 8);

  const corner = new Float64Array(8);
  for (let n = 0; n < cells.length; n += 3) {
    const i = cells[n]!;
    const j = cells[n + 1]!;
    const k = cells[n + 2]!;
    let inside = 0;
    for (let c = 0; c < 8; c++) {
      corner[c] = at(i + (c & 1), j + ((c >> 1) & 1), k + (c >> 2));
      if (corner[c]! < 0) inside++;
    }
    if (inside === 0 || inside === 8) continue;
    let sx = 0;
    let sy = 0;
    let sz = 0;
    let count = 0;
    for (let c = 0; c < 8; c++) {
      for (const bit of [1, 2, 4]) {
        if (c & bit) continue;
        const a = corner[c]!;
        const b = corner[c | bit]!;
        if (a < 0 === b < 0) continue;
        const t = a / (a - b);
        sx += (c & 1) + (bit === 1 ? t : 0);
        sy += ((c >> 1) & 1) + (bit === 2 ? t : 0);
        sz += (c >> 2) + (bit === 4 ? t : 0);
        count++;
      }
    }
    const v = skin.add(x0 + (i + sx / count) * cell, y0 + (j + sy / count) * cell, k === 0 ? 0 : z0 + (k + sz / count) * cell);
    skin.settle(v);
    vertexOf.set((i * ny + j) * nz + k, v);
  }

  const quad = (a: number | undefined, b: number | undefined, c: number | undefined, d: number | undefined, flip: boolean) => {
    if (a === undefined || b === undefined || c === undefined || d === undefined) return;
    const q = flip ? [a, d, c, b] : [a, b, c, d];
    // Along the shorter diagonal.
    const p = skin.pos;
    const len = (s: number, t: number) => (p[3 * s]! - p[3 * t]!) ** 2 + (p[3 * s + 1]! - p[3 * t + 1]!) ** 2 + (p[3 * s + 2]! - p[3 * t + 2]!) ** 2;
    if (len(q[0]!, q[2]!) <= len(q[1]!, q[3]!)) skin.tri.push(q[0]!, q[1]!, q[2]!, q[0]!, q[2]!, q[3]!);
    else skin.tri.push(q[1]!, q[2]!, q[3]!, q[1]!, q[3]!, q[0]!);
    skin.label.push(0, 0);
  };
  const vo = (i: number, j: number, k: number) => vertexOf.get((i * ny + j) * nz + k);
  for (let n = 0; n < cells.length; n += 3) {
    const i = cells[n]!;
    const j = cells[n + 1]!;
    const k = cells[n + 2]!;
    if (k === 0 || i === 0 || j === 0) continue;
    const a = at(i, j, k);
    const ex = at(i + 1, j, k);
    const ey = at(i, j + 1, k);
    const ez = at(i, j, k + 1);
    if (a < 0 !== ex < 0) quad(vo(i, j - 1, k - 1), vo(i, j, k - 1), vo(i, j, k), vo(i, j - 1, k), a >= 0);
    if (a < 0 !== ey < 0) quad(vo(i - 1, j, k - 1), vo(i - 1, j, k), vo(i, j, k), vo(i, j, k - 1), a >= 0);
    if (a < 0 !== ez < 0) quad(vo(i - 1, j - 1, k), vo(i, j - 1, k), vo(i, j, k), vo(i - 1, j, k), a >= 0);
  }
  for (let v = 0; v < skin.vertices; v++) skin.normalAt(v);
  return skin;
}

export interface Cut {
  // Negative inside the cut out piece, about the distance to its edge.
  g: Field;
  // Which labels it cuts, and what the inside becomes.
  from: number[];
  to: number;
  // Half the width of the joint in metres; 0 for a crease or a change of
  // material without a gap.
  gap?: number;
  // An edge pressed into one panel: both sides keep their label.
  crease?: boolean;
}

// Cuts the skin along g = 0. Vertices close to the curve slide on to it, so
// no slivers are left; the two sides get their own vertices, and with a gap
// they move apart by it.
export function cut(skin: Skin, c: Cut): void {
  const { tri, label, pos } = skin;
  const { g } = c;
  const picked = new Uint8Array(256);
  for (const l of c.from) picked[l] = 1;
  const wanted = (l: number) => picked[l] === 1;
  const count = skin.vertices;
  const value = new Float64Array(count).fill(NaN);
  const val = (v: number) => {
    let q = value[v]!;
    if (q !== q) q = value[v] = g(pos[3 * v]!, pos[3 * v + 1]!, pos[3 * v + 2]!);
    return q;
  };
  // Vertices a cut may not move: on a boundary of the labels it cuts.
  const touched = new Uint8Array(count);
  const hit: number[] = [];
  for (let t = 0; t < label.length; t++) {
    const mine = wanted(label[t]!);
    for (let e = 0; e < 3; e++) touched[tri[3 * t + e]!]! |= mine ? 1 : 2;
    if (!mine) continue;
    const a = val(tri[3 * t]!);
    const b = val(tri[3 * t + 1]!);
    const d = val(tri[3 * t + 2]!);
    const lo = Math.min(a, b, d);
    const hi = Math.max(a, b, d);
    if (hi <= 0) label[t] = c.to;
    else if (lo < 0) hit.push(t);
  }
  if (!hit.length) return;

  // Where an edge crosses the curve: a few secant steps on the skin itself.
  const crossing = (a: number, b: number): [number, number, number, number] => {
    let ta = 0;
    let tb = 1;
    let ga = val(a);
    let gb = val(b);
    let t = 0.5;
    let x = 0;
    let y = 0;
    let z = 0;
    for (let i = 0; i < 4; i++) {
      t = ta + (tb - ta) * Math.min(0.97, Math.max(0.03, ga / (ga - gb)));
      x = pos[3 * a]! + (pos[3 * b]! - pos[3 * a]!) * t;
      y = pos[3 * a + 1]! + (pos[3 * b + 1]! - pos[3 * a + 1]!) * t;
      z = pos[3 * a + 2]! + (pos[3 * b + 2]! - pos[3 * a + 2]!) * t;
      const q = g(x, y, z);
      if (Math.abs(q) < 1e-5) break;
      if (q < 0 === ga < 0) {
        ta = t;
        ga = q;
      } else {
        tb = t;
        gb = q;
      }
    }
    return [t, x, y, z];
  };

  // Slide the nearest vertices on to the curve.
  const nearest = new Map<number, [number, number, number, number]>();
  for (const t of hit) {
    for (let e = 0; e < 3; e++) {
      const a = tri[3 * t + e]!;
      const b = tri[3 * t + ((e + 1) % 3)]!;
      const ga = val(a);
      const gb = val(b);
      if (ga === 0 || gb === 0 || ga < 0 === gb < 0) continue;
      const [s, x, y, z] = crossing(a, b);
      const v = s < 0.3 ? a : s > 0.7 ? b : -1;
      if (v < 0 || touched[v] === 3 || skin.root.has(v) || skin.fixed?.has(v)) continue;
      if ((pos[3 * v + 2] === 0) !== (z === 0)) continue;
      const d = Math.hypot(x - pos[3 * v]!, y - pos[3 * v + 1]!, z - pos[3 * v + 2]!);
      const old = nearest.get(v);
      if (!old || d < old[0]) nearest.set(v, [d, x, y, z]);
    }
  }
  for (const [v, [, x, y, z]] of nearest) {
    pos[3 * v] = x;
    pos[3 * v + 1] = y;
    pos[3 * v + 2] = z;
    skin.settle(v, 1);
    skin.normalAt(v);
    value[v] = 0;
  }

  // Split what still crosses. New vertices are shared between neighbours.
  const mids = new Map<number, number>();
  const rootMids = new Map<number, number>();
  const { root } = skin;
  const onCurve = new Set<number>(nearest.keys());
  const mid = (a: number, b: number): number => {
    const key = a < b ? a * 4194304 + b : b * 4194304 + a;
    let m = mids.get(key);
    if (m === undefined) {
      const [, x, y, z] = crossing(a, b);
      m = skin.add(x, y, z);
      const ra = root.get(a);
      const rb = root.get(b);
      if (ra !== undefined && rb !== undefined) {
        // On a crease: both sides get the same place, each its own normal.
        const k = ra < rb ? ra * 4194304 + rb : rb * 4194304 + ra;
        const first = rootMids.get(k);
        if (first === undefined) {
          rootMids.set(k, m);
          root.set(m, m);
        } else {
          for (let i = 0; i < 3; i++) pos[3 * m + i] = pos[3 * first + i]!;
          root.set(m, first);
        }
        for (let i = 0; i < 3; i++) skin.nor[3 * m + i] = (skin.nor[3 * a + i]! + skin.nor[3 * b + i]!) / 2;
      } else {
        skin.settle(m, 1);
        skin.normalAt(m);
      }
      mids.set(key, m);
      onCurve.add(m);
    }
    return m;
  };
  const sign = (v: number) => (v >= count || value[v] === 0 ? 0 : val(v) < 0 ? -1 : 1);
  // Neighbours outside the cut labels that share a split edge are split with
  // it, so the skin stays closed.
  const splitEdges = new Set<number>();
  for (const t of hit) {
    for (let e = 0; e < 3; e++) {
      const a = tri[3 * t + e]!;
      const b = tri[3 * t + ((e + 1) % 3)]!;
      if (sign(a) * sign(b) < 0) splitEdges.add(a < b ? a * 4194304 + b : b * 4194304 + a);
    }
  }
  const total = label.length;
  for (let t = 0; t < total; t++) {
    const v = [tri[3 * t]!, tri[3 * t + 1]!, tri[3 * t + 2]!];
    if (v[0]! >= count || v[1]! >= count || v[2]! >= count) continue;
    const mine = wanted(label[t]!);
    const s = v.map(sign);
    const cross = [0, 1, 2].map((e) => {
      const a = v[e]!;
      const b = v[(e + 1) % 3]!;
      return s[e]! * s[(e + 1) % 3]! < 0 && splitEdges.has(a < b ? a * 4194304 + b : b * 4194304 + a);
    });
    const n = cross.filter(Boolean).length;
    const l = label[t]!;
    const side = (list: number[]) => (mine && list.some((q) => sign(q) < 0) ? c.to : l);
    if (n === 0) {
      if (mine && s.some((q) => q < 0) && !s.some((q) => q > 0)) label[t] = c.to;
      continue;
    }
    const pieces: number[][] = [];
    if (n === 1) {
      const e = cross.indexOf(true);
      const m = mid(v[e]!, v[(e + 1) % 3]!);
      const o = v[(e + 2) % 3]!;
      pieces.push([v[e]!, m, o], [m, v[(e + 1) % 3]!, o]);
    } else {
      // The corner alone on its side.
      const e = [0, 1, 2].find((q) => cross[q]! && cross[(q + 2) % 3]!)!;
      const a = v[e]!;
      const b = v[(e + 1) % 3]!;
      const d = v[(e + 2) % 3]!;
      const ab = mid(a, b);
      const da = mid(d, a);
      pieces.push([a, ab, da], [ab, b, d], [ab, d, da]);
    }
    pieces.forEach((q, i) => {
      if (i === 0) {
        tri[3 * t] = q[0]!;
        tri[3 * t + 1] = q[1]!;
        tri[3 * t + 2] = q[2]!;
        label[t] = side(q);
      } else {
        tri.push(q[0]!, q[1]!, q[2]!);
        label.push(side(q));
      }
    });
  }

  // Both sides get their own vertices along the curve.
  const twin = new Map<number, number>();
  const usedOutside = new Set<number>();
  for (let t = 0; t < label.length; t++) if (label[t] !== c.to) for (let e = 0; e < 3; e++) usedOutside.add(tri[3 * t + e]!);
  for (let t = 0; t < label.length; t++) {
    if (label[t] !== c.to) continue;
    for (let e = 0; e < 3; e++) {
      const v = tri[3 * t + e]!;
      if (!onCurve.has(v) || !usedOutside.has(v)) continue;
      let w = twin.get(v);
      if (w === undefined) {
        w = skin.clone(v);
        twin.set(v, w);
        skin.fixed?.add(v).add(w);
        const base = root.get(v);
        if (base !== undefined) root.set(w, base);
        else if (c.crease) {
          root.set(v, v);
          root.set(w, v);
        }
      }
      tri[3 * t + e] = w;
    }
  }

  // The direction across the curve, and the sides moved apart along it;
  // vertices near the curve follow, so nothing folds over.
  const gap = c.gap ?? 0;
  const reach = 0.012;
  const across = (v: number): [number, number, number] => {
    const x = pos[3 * v]!;
    const y = pos[3 * v + 1]!;
    const z = pos[3 * v + 2]!;
    const q = g(x, y, z);
    let dx = (g(x + H, y, z) - q) / H;
    let dy = (g(x, y + H, z) - q) / H;
    let dz = z === 0 ? 0 : (g(x, y, z + H) - q) / H;
    const { nor } = skin;
    const n = dx * nor[3 * v]! + dy * nor[3 * v + 1]! + dz * nor[3 * v + 2]!;
    dx -= n * nor[3 * v]!;
    dy -= n * nor[3 * v + 1]!;
    dz -= n * nor[3 * v + 2]!;
    const len = Math.hypot(dx, dy, dz) || 1;
    return [dx / len, dy / len, dz / len];
  };
  for (const v of onCurve) {
    const [dx, dy, dz] = across(v);
    const inner = twin.get(v);
    // The normals of a crease: each side's own.
    if (c.crease) {
      skin.normalAt(v, dx * 0.004, dy * 0.004, dz * 0.004);
      if (inner !== undefined) skin.normalAt(inner, -dx * 0.004, -dy * 0.004, -dz * 0.004);
    }
    if (gap > 0) {
      pos[3 * v]! += dx * gap;
      pos[3 * v + 1]! += dy * gap;
      pos[3 * v + 2]! = Math.max(0, pos[3 * v + 2]! + dz * gap);
      if (inner !== undefined) {
        pos[3 * inner]! -= dx * gap;
        pos[3 * inner + 1]! -= dy * gap;
        pos[3 * inner + 2]! = Math.max(0, pos[3 * inner + 2]! - dz * gap);
      }
    }
  }
  if (c.crease) for (let t = 0; t < label.length; t++) if (label[t] === c.to) label[t] = c.from[0]!;
  if (gap > 0) {
    for (let v = 0; v < count; v++) {
      const q = value[v]!;
      if (q !== q || q === 0 || Math.abs(q) > reach) continue;
      const [dx, dy, dz] = across(v);
      const k = Math.sign(q) * gap * (1 - Math.abs(q) / reach);
      pos[3 * v]! += dx * k;
      pos[3 * v + 1]! += dy * k;
      pos[3 * v + 2]! = Math.max(0, pos[3 * v + 2]! + dz * k);
    }
  }
}

export interface Panel {
  label: number;
  position: Float32Array;
  normal: Float32Array;
  index: Uint32Array;
  // Its edges as pairs of points: joints, openings and creases, for the
  // thin lines of the drawing.
  edges: Float32Array;
  // Creases within it, the same way.
  creases: Float32Array;
}

// One panel out of the skin. flange: how deep its edges turn inwards (a
// sheet of metal with a rolled edge, not a cut in paper); 0 for none.
export function panel(skin: Skin, labels: number[], flange: number, inward = false): Panel | null {
  const { tri, label, pos, nor } = skin;
  const map = new Map<number, number>();
  const position: number[] = [];
  const normal: number[] = [];
  const index: number[] = [];
  const take = (v: number) => {
    let n = map.get(v);
    if (n === undefined) {
      n = position.length / 3;
      map.set(v, n);
      position.push(pos[3 * v]!, pos[3 * v + 1]!, pos[3 * v + 2]!);
      normal.push(nor[3 * v]!, nor[3 * v + 1]!, nor[3 * v + 2]!);
    }
    return n;
  };
  // Edges by the roots of their ends, so the two sides of a crease meet.
  const same = (v: number) => skin.root.get(v) ?? v;
  const open = new Map<number, [number, number, number]>();
  const creases: number[] = [];
  for (let t = 0; t < label.length; t++) {
    if (!labels.includes(label[t]!)) continue;
    const v = [take(tri[3 * t]!), take(tri[3 * t + 1]!), take(tri[3 * t + 2]!)];
    if (v[0] === v[1] || v[1] === v[2] || v[2] === v[0]) continue;
    index.push(...v);
    for (let e = 0; e < 3; e++) {
      const a = v[e]!;
      const b = v[(e + 1) % 3]!;
      const ra = same(tri[3 * t + e]!);
      const rb = same(tri[3 * t + ((e + 1) % 3)]!);
      const back = rb * 4194304 + ra;
      const other = open.get(back);
      if (other) {
        if (other[1] !== a && other[0] !== b) for (const q of [a, b]) creases.push(position[3 * q]!, position[3 * q + 1]!, position[3 * q + 2]!);
        open.delete(back);
      } else open.set(ra * 4194304 + rb, [a, b, v[(e + 2) % 3]!]);
    }
  }
  if (!index.length) return null;
  const edges: number[] = [];
  // The middle of the car is no edge: the other half goes on there.
  const border = [...open.values()].filter(([a, b]) => position[3 * a + 2]! > 1e-6 || position[3 * b + 2]! > 1e-6);
  for (const [a, b] of border) edges.push(...position.slice(3 * a, 3 * a + 3), ...position.slice(3 * b, 3 * b + 3));
  if (flange > 0) {
    // Outwards across the edge, averaged over its two neighbours.
    const out = new Map<number, [number, number, number]>();
    for (const [a, b] of border) {
      const ex = position[3 * b]! - position[3 * a]!;
      const ey = position[3 * b + 1]! - position[3 * a + 1]!;
      const ez = position[3 * b + 2]! - position[3 * a + 2]!;
      const nx = normal[3 * a]!;
      const ny = normal[3 * a + 1]!;
      const nz = normal[3 * a + 2]!;
      const ox = ey * nz - ez * ny;
      const oy = ez * nx - ex * nz;
      const oz = ex * ny - ey * nx;
      const l = Math.hypot(ox, oy, oz) || 1;
      for (const v of [a, b]) {
        const o = out.get(v) ?? [0, 0, 0];
        out.set(v, [o[0] + ox / l, o[1] + oy / l, o[2] + oz / l]);
      }
    }
    const rings = new Map<number, [number, number]>();
    const roll = Math.min(0.0016, flange / 3);
    const ring = (v: number): [number, number] => {
      let r = rings.get(v);
      if (!r) {
        const [qx, qy, qz] = out.get(v)!;
        const l = Math.hypot(qx, qy, qz) || 1;
        const o = [qx / l, qy / l, qz / l];
        const n = [normal[3 * v]!, normal[3 * v + 1]!, normal[3 * v + 2]!];
        const p = [position[3 * v]!, position[3 * v + 1]!, position[3 * v + 2]!];
        const first = position.length / 3;
        for (let i = 0; i < 3; i++) position.push(p[i]! + o[i]! * roll - n[i]! * roll);
        for (let i = 0; i < 3; i++) normal.push(o[i]! * 0.9 + n[i]! * 0.44);
        for (let i = 0; i < 3; i++) position.push(p[i]! + o[i]! * roll * (inward ? -2 : 1) - n[i]! * flange);
        for (let i = 0; i < 3; i++) normal.push(o[i]!);
        r = [first, first + 1];
        rings.set(v, r);
      }
      return r;
    };
    for (const [a, b] of border) {
      const [a1, a2] = ring(a);
      const [b1, b2] = ring(b);
      index.push(a, a1, b, b, a1, b1, a1, a2, b1, b1, a2, b2);
    }
  }
  return {
    label: labels[0]!,
    position: new Float32Array(position),
    normal: new Float32Array(normal),
    index: new Uint32Array(index),
    edges: new Float32Array(edges),
    creases: new Float32Array(creases),
  };
}

// Skins of large flat bodies. A truck's or bus's side is flat over metres
// and bends within centimetres at its edges, so the mesh starts coarse and
// is refined only where the surface bends and where a curve cuts it: the
// same crisp edges as on a car with a tenth of the triangles.
import { cut, meshField, panel, type Bounds3, type Cut, type Field, type Panel, Skin } from "../mesh";
import type { BodyPanel, Finish } from "../panels";

// How fine everything is, 1 on a computer, larger on a phone.
export interface Fine {
  k: number;
}

const KEY = 4194304;
const keyOf = (a: number, b: number) => (a < b ? a * KEY + b : b * KEY + a);

// Splits the marked edges in their middle; triangles with one, two or three
// of them fall into two, three or four, so the skin stays closed.
function split(skin: Skin, marks: Set<number>): void {
  const { tri, label, pos } = skin;
  const mids = new Map<number, number>();
  const mid = (a: number, b: number): number => {
    const key = keyOf(a, b);
    if (!marks.has(key)) return -1;
    let m = mids.get(key);
    if (m === undefined) {
      m = skin.add((pos[3 * a]! + pos[3 * b]!) / 2, (pos[3 * a + 1]! + pos[3 * b + 1]!) / 2, (pos[3 * a + 2]! + pos[3 * b + 2]!) / 2);
      skin.settle(m);
      skin.normalAt(m);
      mids.set(key, m);
    }
    return m;
  };
  const far = (a: number, b: number) => (pos[3 * a]! - pos[3 * b]!) ** 2 + (pos[3 * a + 1]! - pos[3 * b + 1]!) ** 2 + (pos[3 * a + 2]! - pos[3 * b + 2]!) ** 2;
  const total = label.length;
  for (let t = 0; t < total; t++) {
    const v = [tri[3 * t]!, tri[3 * t + 1]!, tri[3 * t + 2]!];
    const m = [mid(v[0]!, v[1]!), mid(v[1]!, v[2]!), mid(v[2]!, v[0]!)];
    const n = m.filter((q) => q >= 0).length;
    if (n === 0) continue;
    const pieces: number[] = [];
    if (n === 3) pieces.push(v[0]!, m[0]!, m[2]!, m[0]!, v[1]!, m[1]!, m[2]!, m[1]!, v[2]!, m[0]!, m[1]!, m[2]!);
    else {
      // Turned so that the first edge is split and, of two, the second as well.
      let e = n === 1 ? m.findIndex((q) => q >= 0) : [0, 1, 2].find((q) => m[q]! >= 0 && m[(q + 1) % 3]! >= 0)!;
      const a = v[e]!;
      const b = v[(e + 1) % 3]!;
      const c = v[(e + 2) % 3]!;
      const ab = m[e]!;
      if (n === 1) pieces.push(a, ab, c, ab, b, c);
      else {
        e = (e + 1) % 3;
        const bc = m[e]!;
        pieces.push(ab, b, bc);
        if (far(a, bc) < far(ab, c)) pieces.push(a, ab, bc, a, bc, c);
        else pieces.push(a, ab, c, ab, bc, c);
      }
    }
    for (let i = 0; i < 3; i++) tri[3 * t + i] = pieces[i]!;
    for (let i = 3; i < pieces.length; i += 3) {
      tri.push(pieces[i]!, pieces[i + 1]!, pieces[i + 2]!);
      label.push(label[t]!);
    }
  }
}

const length = (pos: number[], a: number, b: number) => Math.hypot(pos[3 * a]! - pos[3 * b]!, pos[3 * a + 1]! - pos[3 * b + 1]!, pos[3 * a + 2]! - pos[3 * b + 2]!);

// Splits edges until the normals at their ends differ by less than about
// seven degrees.
function smooth(skin: Skin, fine: Fine): void {
  const { tri, pos, nor } = skin;
  const least = 0.007 * fine.k;
  const limit = Math.cos(0.13 * fine.k);
  for (let pass = 0; pass < 5; pass++) {
    const marks = new Set<number>();
    for (let i = 0; i < tri.length; i += 3) {
      for (let e = 0; e < 3; e++) {
        const a = tri[i + e]!;
        const b = tri[i + ((e + 1) % 3)]!;
        const d = nor[3 * a]! * nor[3 * b]! + nor[3 * a + 1]! * nor[3 * b + 1]! + nor[3 * a + 2]! * nor[3 * b + 2]!;
        if (d < limit && length(pos, a, b) > least * 2) marks.add(keyOf(a, b));
      }
    }
    if (!marks.size) return;
    split(skin, marks);
  }
}

export function skinOf(f: Field, bounds: Bounds3, cell: number, fine: Fine): Skin {
  const skin = meshField(f, bounds, cell * fine.k, 2);
  skin.fixed = new Set();
  smooth(skin, fine);
  return skin;
}

// Splits what lies within a triangle's size of near = 0 until its edges are
// short enough. For strips narrower than the mesh, which a cut would lose:
// the one point inside slides onto an edge.
export function refine(skin: Skin, from: number[], near: Field, least: number): void {
  const { tri, label, pos } = skin;
  for (let pass = 0; pass < 6; pass++) {
    const marks = new Set<number>();
    for (let t = 0; t < label.length; t++) {
      if (!from.includes(label[t]!)) continue;
      const v = [tri[3 * t]!, tri[3 * t + 1]!, tri[3 * t + 2]!];
      const size = Math.max(length(pos, v[0]!, v[1]!), length(pos, v[1]!, v[2]!), length(pos, v[2]!, v[0]!));
      if (size <= least || Math.min(...v.map((q) => Math.abs(near(pos[3 * q]!, pos[3 * q + 1]!, pos[3 * q + 2]!)))) > size) continue;
      for (let e = 0; e < 3; e++) if (length(pos, v[e]!, v[(e + 1) % 3]!) > least) marks.add(keyOf(v[e]!, v[(e + 1) % 3]!));
    }
    if (!marks.size) return;
    split(skin, marks);
  }
}

// Cuts along g = 0 like mesh.ts, after refining the triangles the curve
// bends in. Straight joints on a flat side need none.
export function cutFine(skin: Skin, c: Cut, fine: Fine): void {
  const { tri, label, pos } = skin;
  const { g } = c;
  const picked = new Uint8Array(256);
  for (const l of c.from) picked[l] = 1;
  const least = 0.008 * fine.k;
  const off = 0.0006 * fine.k * fine.k;
  const value: number[] = [];
  const val = (v: number) => (value[v] ??= g(pos[3 * v]!, pos[3 * v + 1]!, pos[3 * v + 2]!));
  for (let pass = 0; pass < 6; pass++) {
    const marks = new Set<number>();
    for (let t = 0; t < label.length; t++) {
      if (!picked[label[t]!]) continue;
      const v = [tri[3 * t]!, tri[3 * t + 1]!, tri[3 * t + 2]!];
      const q = v.map(val);
      const size = Math.max(length(pos, v[0]!, v[1]!), length(pos, v[1]!, v[2]!), length(pos, v[2]!, v[0]!));
      if (size < least * 1.5 || Math.min(...q.map(Math.abs)) > size * 1.2) continue;
      let bends = false;
      const on: number[] = [];
      for (let e = 0; e < 3 && !bends; e++) {
        const a = v[e]!;
        const b = v[(e + 1) % 3]!;
        const ga = q[e]!;
        const gb = q[(e + 1) % 3]!;
        const at = (s: number) => {
          const p = [0, 1, 2].map((i) => pos[3 * a + i]! + (pos[3 * b + i]! - pos[3 * a + i]!) * s) as [number, number, number];
          return [g(...p), p] as const;
        };
        if (ga < 0 === gb < 0) {
          // It may enter and leave through one edge.
          if (at(0.5)[0] < 0 !== ga < 0) bends = true;
          continue;
        }
        let lo = 0;
        let hi = 1;
        let gl = ga;
        let gh = gb;
        let p: [number, number, number] = [0, 0, 0];
        for (let i = 0; i < 5; i++) {
          const s = lo + (hi - lo) * Math.min(0.95, Math.max(0.05, gl / (gl - gh)));
          const [gs, ps] = at(s);
          p = ps;
          if (Math.abs(gs) < off * 0.2) break;
          if (gs < 0 === gl < 0) {
            lo = s;
            gl = gs;
          } else {
            hi = s;
            gh = gs;
          }
        }
        on.push(...p);
      }
      if (!bends && on.length === 6) {
        for (const s of [0.5, 0.25, 0.75]) {
          const d = g(on[0]! + (on[3]! - on[0]!) * s, on[1]! + (on[4]! - on[1]!) * s, on[2]! + (on[5]! - on[2]!) * s);
          if (Math.abs(d) > off) bends = true;
        }
      }
      if (!bends) continue;
      for (let e = 0; e < 3; e++) {
        const a = v[e]!;
        const b = v[(e + 1) % 3]!;
        if (length(pos, a, b) > least) marks.add(keyOf(a, b));
      }
    }
    if (!marks.size) break;
    split(skin, marks);
  }
  cut(skin, c);
}

// A second copy of the triangles of a label under a new one, for a piece
// that differs between left and right.
export function copyLabel(skin: Skin, from: number, to: number): void {
  const { tri, label } = skin;
  const twin = new Map<number, number>();
  const total = label.length;
  for (let t = 0; t < total; t++) {
    if (label[t] !== from) continue;
    for (let e = 0; e < 3; e++) {
      const v = tri[3 * t + e]!;
      let w = twin.get(v);
      if (w === undefined) {
        twin.set(v, (w = skin.clone(v)));
        if (skin.fixed?.has(v)) skin.fixed.add(w);
      }
      tri.push(w);
    }
    label.push(to);
  }
}

// The panels of a skin: label, finish and how deep its edge is turned in.
export function panelsOf(skin: Skin, list: readonly (readonly [number, Finish, number])[]): BodyPanel[] {
  const out: BodyPanel[] = [];
  for (const [label, finish, flange] of list) {
    const p: Panel | null = panel(skin, [label], flange);
    if (p) out.push({ ...p, finish });
  }
  return out;
}

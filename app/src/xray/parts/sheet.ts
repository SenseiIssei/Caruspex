// Bodywork of the parts: panels cut out of a smooth skin like the body of a
// car (body/mesh.ts), drawn in the same clear lacquer with thin lines along
// their joints. A sheet collects the panels of one part in the coordinates
// of the vehicle. The same skins, taken into a kit, make cast and moulded
// pieces: a seat, a swingarm, the spokes of a wheel.
import type { Vec3 } from "../layout";
import { cut, meshField, panel, type Field, type Skin } from "../body/mesh";
import { FINISHES } from "../body/panels";
import { Kit, type Finish } from "./kit";

// The surfaces of the lacquer (body/look.ts); not those of the kit.
export const S = {
  Paint: FINISHES.indexOf("paint"),
  Glass: FINISHES.indexOf("glass"),
  Trim: FINISHES.indexOf("trim"),
  Lens: FINISHES.indexOf("lamp"),
  Tail: FINISHES.indexOf("taillamp"),
  Dark: FINISHES.indexOf("opening"),
};

// Triangles with this label are left out.
export const HOLE = 99;

export interface PackedSheet {
  position: Float32Array;
  look: Int16Array;
  index: Uint16Array | Uint32Array;
  // Joints and pressed lines, as pairs of points.
  joints: Float32Array;
  pressed: Float32Array;
}

// Which labels of a skin make one panel, its surface, how deep its edges
// turn inwards.
export type Piece = [labels: number | number[], surface: number, flange?: number];

export class Sheet {
  readonly quality: number;
  private pos: number[] = [];
  private nor: number[] = [];
  private fin: number[] = [];
  private idx: number[] = [];
  private joints: number[] = [];
  private pressed: number[] = [];

  constructor(quality: number) {
    this.quality = quality;
  }

  mesh(position: ArrayLike<number>, normal: ArrayLike<number>, index: ArrayLike<number>, surface: number, mirror = false): this {
    const base = this.pos.length / 3;
    const side = mirror ? -1 : 1;
    for (let i = 0; i < position.length; i += 3) {
      const l = Math.hypot(normal[i]!, normal[i + 1]!, normal[i + 2]!) || 1;
      this.pos.push(position[i]!, position[i + 1]!, position[i + 2]! * side);
      this.nor.push(normal[i]! / l, normal[i + 1]! / l, (normal[i + 2]! / l) * side);
      this.fin.push(surface);
    }
    for (let i = 0; i < index.length; i += 3) this.idx.push(base + index[i]!, base + index[i + (mirror ? 2 : 1)]!, base + index[i + (mirror ? 1 : 2)]!);
    return this;
  }

  // The panels of a skin; both: with their mirror image on the right.
  skin(skin: Skin, pieces: Piece[], both = true): this {
    for (const [labels, surface, flange = 0.01] of pieces) {
      const p = panel(skin, Array.isArray(labels) ? labels : [labels], flange);
      if (!p) continue;
      for (const mirror of both ? [false, true] : [false]) {
        this.mesh(p.position, p.normal, p.index, surface, mirror);
        const z = mirror ? -1 : 1;
        for (const [from, to] of [[p.edges, this.joints], [p.creases, this.pressed]] as const) for (let i = 0; i < from.length; i += 3) to.push(from[i]!, from[i + 1]!, from[i + 2]! * z);
      }
    }
    return this;
  }

  // Pieces of the kit in the lacquer: give k.finish(surface as never).
  kit(build: (k: Kit) => void): this {
    const k = new Kit(this.quality);
    build(k);
    if (!k.triangles) return this;
    const g = k.build();
    const p = g.getAttribute("position").array;
    const n = g.getAttribute("normal");
    const a = g.getAttribute("aFinish");
    const base = this.pos.length / 3;
    for (let i = 0; i < n.count; i++) {
      this.pos.push(p[3 * i]!, p[3 * i + 1]!, p[3 * i + 2]!);
      this.nor.push(n.getX(i), n.getY(i), n.getZ(i));
      this.fin.push(Math.round(a.getX(i)));
    }
    const index = g.index!.array;
    for (let i = 0; i < index.length; i++) this.idx.push(base + index[i]!);
    g.dispose();
    return this;
  }

  // A smooth sheet through rows of points.
  loft(rows: Vec3[][], surface: number, o: LoftOptions = {}): this {
    const q = loft(rows, o);
    return this.mesh(q.position, q.normal, q.index, surface);
  }

  // Everything of another sheet, or its mirror image on the right.
  take(o: Sheet, mirror = false): this {
    const base = this.pos.length / 3;
    const z = mirror ? -1 : 1;
    const copy = (from: number[], to: number[]) => {
      for (let i = 0; i < from.length; i += 3) to.push(from[i]!, from[i + 1]!, from[i + 2]! * z);
    };
    copy(o.pos, this.pos);
    copy(o.nor, this.nor);
    copy(o.joints, this.joints);
    copy(o.pressed, this.pressed);
    for (const f of o.fin) this.fin.push(f);
    for (let i = 0; i < o.idx.length; i += 3) this.idx.push(base + o.idx[i]!, base + o.idx[i + (mirror ? 2 : 1)]!, base + o.idx[i + (mirror ? 1 : 2)]!);
    return this;
  }

  // A line along points; faint for one pressed into a panel.
  line(points: Vec3[], closed = false, faint = false): this {
    const to = faint ? this.pressed : this.joints;
    for (let i = 0; i + (closed ? 0 : 1) < points.length; i++) to.push(...points[i]!, ...points[(i + 1) % points.length]!);
    return this;
  }

  get triangles(): number {
    return this.idx.length / 3;
  }

  // Everything round the centre of the part, ready for the graphics card.
  pack(center: Vec3): PackedSheet {
    const around = (list: number[]) => Float32Array.from(list, (q, i) => q - center[i % 3]!);
    const n = this.pos.length / 3;
    const look = new Int16Array(n * 4);
    for (let i = 0; i < n; i++) {
      for (let q = 0; q < 3; q++) look[i * 4 + q] = Math.round(this.nor[i * 3 + q]! * 32767);
      look[i * 4 + 3] = this.fin[i]!;
    }
    return { position: around(this.pos), look, index: n > 65535 ? Uint32Array.from(this.idx) : Uint16Array.from(this.idx), joints: around(this.joints), pressed: around(this.pressed) };
  }
}

// --- Skins ---------------------------------------------------------------------------

// A skin over a form. The form may be steeper than a distance; it is evened
// out here, as the mesher needs it.
export function skinOf(form: Field, min: Vec3, max: Vec3, cell: number): Skin {
  const h = 0.002;
  const f: Field = (x, y, z) => {
    const v = form(x, y, z);
    const g = Math.hypot(form(x + h, y, z) - v, form(x, y + h, z) - v, form(x, y, z + h) - v) / h;
    // A little less than the distance: the mesher may skip nothing near it.
    return (0.85 * v) / Math.max(1, g);
  };
  return meshField(f, { min, max }, cell, 1.35);
}

// Cuts a piece out of the skin and gives it a label; gap: half the width of
// the joint.
export function carve(skin: Skin, from: number | number[], to: number, g: Field, gap = 0): void {
  cut(skin, { g, from: Array.isArray(from) ? from : [from], to, gap });
}

export function crease(skin: Skin, on: number | number[], g: Field): void {
  for (const l of Array.isArray(on) ? on : [on]) cut(skin, { g, from: [l], to: 50, crease: true });
}

// The panels of a skin as solid pieces of a part, in the surfaces of the kit.
export function solid(k: Kit, skin: Skin, pieces: [labels: number | number[], finish: Finish, flange?: number][], both = true): void {
  for (const [labels, finish, flange = 0] of pieces) {
    const p = panel(skin, Array.isArray(labels) ? labels : [labels], flange);
    if (!p) continue;
    k.finish(finish);
    for (const side of both ? [1, -1] : [1]) k.with([0, 0, 0], () => k.finish(finish).mesh(p.position, p.normal, p.index), [0, 0, 0], [1, 1, side]);
  }
}

// --- Lofts ---------------------------------------------------------------------------

export interface LoftOptions {
  // The rows are rings.
  closed?: boolean;
  // The first and the last ring are filled.
  caps?: boolean;
  // Which way the outside is at a point; for rings it is away from their
  // middle.
  out?: (p: Vec3, row: number) => Vec3;
}

export interface Loft {
  position: number[];
  normal: number[];
  index: number[];
}

// A smooth skin through rows of points.
export function loft(rows: Vec3[][], o: LoftOptions = {}): Loft {
  const n = rows.length;
  const m = rows[0]!.length;
  const closed = o.closed ?? false;
  const mids = rows.map((r): Vec3 => [0, 1, 2].map((q) => r.reduce((s, p) => s + p[q]!, 0) / m) as Vec3);
  const position = rows.flat(2);
  const normal: number[] = new Array<number>(position.length).fill(0);
  const index: number[] = [];
  let sign = 0;
  const wide = closed ? m : m - 1;
  for (let i = 0; i + 1 < n; i++) {
    for (let j = 0; j < wide; j++) {
      const [a, b, c, d] = [i * m + j, (i + 1) * m + j, (i + 1) * m + ((j + 1) % m), i * m + ((j + 1) % m)];
      const at = (v: number, q: number) => position[3 * v + q]!;
      const u = [0, 1, 2].map((q) => at(c, q) - at(a, q));
      const w = [0, 1, 2].map((q) => at(d, q) - at(b, q));
      const f = [u[1]! * w[2]! - u[2]! * w[1]!, u[2]! * w[0]! - u[0]! * w[2]!, u[0]! * w[1]! - u[1]! * w[0]!];
      const l = Math.hypot(...f);
      if (l < 1e-14) continue;
      const p = rows[i]![j]!;
      const look = o.out ? o.out(p, i) : [p[0] - mids[i]![0], p[1] - mids[i]![1], p[2] - mids[i]![2]];
      sign += f[0]! * look[0]! + f[1]! * look[1]! + f[2]! * look[2]!;
      // Weighted by the root of the area: large faces lead, small ones on a
      // rounded edge still count.
      for (const v of [a, b, c, d]) for (let q = 0; q < 3; q++) normal[3 * v + q]! += f[q]! / Math.sqrt(l);
      index.push(a, b, c, a, c, d);
    }
  }
  if (sign < 0) {
    for (let i = 0; i < normal.length; i++) normal[i]! *= -1;
    for (let i = 0; i < index.length; i += 3) [index[i + 1], index[i + 2]] = [index[i + 2]!, index[i + 1]!];
  }
  if (o.caps) {
    for (const [i, next] of [[0, 1], [n - 1, n - 2]] as const) {
      const d = [0, 1, 2].map((q) => mids[i]![q]! - mids[next]![q]!);
      const base = position.length / 3;
      position.push(...mids[i]!);
      normal.push(...d);
      for (const p of rows[i]!) {
        position.push(...p);
        normal.push(...d);
      }
      for (let j = 0; j < wide; j++) {
        const [b, c] = [rows[i]![j]!, rows[i]![(j + 1) % m]!];
        const u = [0, 1, 2].map((q) => b[q]! - mids[i]![q]!);
        const w = [0, 1, 2].map((q) => c[q]! - mids[i]![q]!);
        const turn = (u[1]! * w[2]! - u[2]! * w[1]!) * d[0]! + (u[2]! * w[0]! - u[0]! * w[2]!) * d[1]! + (u[0]! * w[1]! - u[1]! * w[0]!) * d[2]!;
        const [s, t] = [base + 1 + j, base + 1 + ((j + 1) % m)];
        index.push(base, ...(turn > 0 ? [s, t] : [t, s]));
      }
    }
  }
  return { position, normal, index };
}

export const surface = (k: Kit, rows: Vec3[][], o: LoftOptions = {}): void => {
  const q = loft(rows, o);
  k.mesh(q.position, q.normal, q.index);
};

// Seats, dashboard, steering, and what the body stands on: the ladder frame,
// a pickup's bed, the spare wheel, a truck's fifth wheel.
// Own work from general knowledge of how such parts are built; no drawing,
// scan or model of a maker went into it.
import * as THREE from "three";
import { BodyType } from "../../api/types";
import type { CarLayout, Part, Tube, Vec3 } from "../layout";
import { F, circle, type Finish, type Kit, type P2 } from "./kit";

// Builds a part round the origin (its centre), within its size. False for a
// part this file does not know.
export function buildCabin(k: Kit, part: Part, layout: CarLayout): boolean {
  if (part.layer !== "body" || layout.vehicle !== "car") return false;
  const id = part.id;
  const side = id.endsWith("--1") ? -1 : 1;
  if (id.startsWith("seat-front-")) frontCushion(k, part, layout, side);
  else if (id.startsWith("back-front-")) frontBack(k, part, layout, side);
  else if (id === "seat-rear") rearCushion(k, part, layout);
  else if (id === "back-rear") rearBack(k, part, layout);
  else if (id.startsWith("row-back-")) busBack(k, part, side);
  else if (id.startsWith("row-")) busCushion(k, part, side);
  else if (id === "bunk") bunk(k, part);
  else if (id === "dashboard") k.with([0, -underScreen(layout), 0], () => dashboard(k, part, layout));
  else if (id === "steering-wheel") steeringWheel(k, part, layout);
  else if (id.startsWith("frame-rail-")) frameRail(k, part, layout, side);
  else if (id.startsWith("frame-cross-")) frameCross(k, part);
  else if (id === "spare-wheel") spareTyre(k, part);
  else if (id === "spare-wheel-rim") spareRim(k, part);
  else if (id === "bed-floor") bedFloor(k, part);
  else if (id.startsWith("bed-side-")) bedSide(k, part, side);
  else if (id.startsWith("bed-tub-")) bedTub(k, part, side);
  else if (id === "tailgate") tailgate(k, part);
  else if (id === "fifth-wheel") fifthWheel(k, part);
  else if (id === "fifth-wheel-mount") fifthWheelMount(k, part);
  else if (id === "underrun-guard") underrunGuard(k, part);
  else if (id === "subframe") subframe(k, part);
  else return false;
  return true;
}

// Builds a pipe or cable at its place in the car. The cabin has none.
export function buildCabinTube(k: Kit, tube: Tube, layout: CarLayout): boolean {
  void k;
  void tube;
  void layout;
  return false;
}

// --- Forms ------------------------------------------------------------------------

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const step = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a), 0, 1);
  return t * t * (3 - 2 * t);
};
// A seam: 1 on its line, 0 at w beside it.
const seam = (d: number, w: number) => (Math.abs(d) < w ? (Math.cos((Math.PI * d) / w) + 1) / 2 : 0);

// Places to cut a surface between two ends: even steps, and close together
// where a seam runs.
function cuts(lo: number, hi: number, gap: number, seams: [number, number][] = [], fine = true): number[] {
  const out: number[] = [];
  const at = fine ? [-1, -0.5, 0, 0.5, 1] : [-1, 0, 1];
  for (const [s, w] of seams) for (const o of at) if (s + o * w > lo && s + o * w < hi) out.push(s + o * w);
  const n = Math.max(1, Math.round((hi - lo) / gap));
  for (let i = 0; i <= n; i++) {
    const v = lo + ((hi - lo) * i) / n;
    if (i === 0 || i === n || !seams.some(([s, w]) => Math.abs(v - s) < w + gap * 0.3)) out.push(v);
  }
  out.sort((a, b) => a - b);
  return out.filter((v, i) => i === 0 || v - out[i - 1]! > 1e-6);
}

interface Skin {
  // The rings are closed (default) or open strips.
  closed?: boolean;
  // The first and last ring are filled with a flat face.
  caps?: [boolean, boolean];
  // The rows close to a ring themselves (a steering wheel's rim).
  round?: boolean;
  // The surface per field between ring i and i + 1, point j and j + 1.
  paint?: (i: number, j: number) => Finish;
  // The normals at an end that runs together in a line or point.
  tips?: [Vec3 | null, Vec3 | null];
  // The other face of the strip.
  flip?: boolean;
}

// A smooth skin over rings of points, the faces turned outwards.
function skin(k: Kit, rows: Vec3[][], o: Skin = {}): void {
  const n = rows.length;
  const m = rows[0]!.length;
  const closed = o.closed ?? true;
  const fields = closed ? m : m - 1;
  const spans = o.round ? n : n - 1;
  const pos = new Float64Array(n * m * 3);
  const nor = new Float64Array(n * m * 3);
  const mid = [0, 0, 0];
  rows.forEach((r, i) => r.forEach((p, j) => {
    for (let q = 0; q < 3; q++) {
      pos[(i * m + j) * 3 + q] = p[q]!;
      mid[q]! += p[q]! / (n * m);
    }
  }));
  let out = 0;
  for (let i = 0; i < spans; i++) {
    for (let j = 0; j < fields; j++) {
      const a = i * m + j;
      const b = ((i + 1) % n) * m + j;
      const c = ((i + 1) % n) * m + ((j + 1) % m);
      const d = i * m + ((j + 1) % m);
      const u = [0, 1, 2].map((q) => pos[c * 3 + q]! - pos[a * 3 + q]!);
      const v = [0, 1, 2].map((q) => pos[d * 3 + q]! - pos[b * 3 + q]!);
      const f = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
      for (let q = 0; q < 3; q++) {
        out += f[q]! * ((pos[a * 3 + q]! + pos[c * 3 + q]!) / 2 - mid[q]!);
        for (const p of [a, b, c, d]) nor[p * 3 + q]! += f[q]!;
      }
    }
  }
  const turned = (out < 0) !== !!o.flip;
  const sign = turned ? -1 : 1;
  for (let i = 0; i < n * m; i++) {
    const l = Math.hypot(nor[i * 3]!, nor[i * 3 + 1]!, nor[i * 3 + 2]!) || 1;
    for (let q = 0; q < 3; q++) nor[i * 3 + q] = (sign * nor[i * 3 + q]!) / l;
  }
  for (const [end, i] of [[0, 0], [1, n - 1]] as const) {
    const tip = o.tips?.[end];
    if (tip) for (let j = 0; j < m; j++) for (let q = 0; q < 3; q++) nor[(i * m + j) * 3 + q] = tip[q]!;
  }
  // One mesh per surface, each with the points it uses.
  const groups = new Map<Finish | -1, number[]>();
  for (let i = 0; i < spans; i++) {
    for (let j = 0; j < fields; j++) {
      const f = o.paint ? o.paint(i, j) : -1;
      let list = groups.get(f);
      if (!list) groups.set(f, (list = []));
      const a = i * m + j;
      const b = ((i + 1) % n) * m + j;
      const c = ((i + 1) % n) * m + ((j + 1) % m);
      const d = i * m + ((j + 1) % m);
      if (turned) list.push(a, c, b, a, d, c);
      else list.push(a, b, c, a, c, d);
    }
  }
  k.with([0, 0, 0], () => {
    for (const [f, list] of groups) {
      if (f !== -1) k.finish(f);
      const at = new Map<number, number>();
      const p: number[] = [];
      const q: number[] = [];
      const index = list.map((v) => {
        let w = at.get(v);
        if (w === undefined) {
          at.set(v, (w = p.length / 3));
          for (let e = 0; e < 3; e++) {
            p.push(pos[v * 3 + e]!);
            q.push(nor[v * 3 + e]!);
          }
        }
        return w;
      });
      k.mesh(p, q, index);
    }
  });
  for (const [end, i, next] of [[0, 0, 1], [1, n - 1, n - 2]] as const) {
    if (!o.caps?.[end]) continue;
    const ring = rows[i]!;
    const c: Vec3 = [0, 0, 0];
    const away: Vec3 = [0, 0, 0];
    ring.forEach((p, j) => {
      for (let q = 0; q < 3; q++) {
        c[q]! += p[q]! / m;
        away[q]! += (p[q]! - rows[next]![j]![q]!) / m;
      }
    });
    const f = [0, 0, 0];
    ring.forEach((p, j) => {
      const r = ring[(j + 1) % m]!;
      const u = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
      const v = [r[0] - c[0], r[1] - c[1], r[2] - c[2]];
      f[0]! += u[1]! * v[2]! - u[2]! * v[1]!;
      f[1]! += u[2]! * v[0]! - u[0]! * v[2]!;
      f[2]! += u[0]! * v[1]! - u[1]! * v[0]!;
    });
    const l = Math.hypot(f[0]!, f[1]!, f[2]!) || 1;
    const s = f[0]! * away[0] + f[1]! * away[1] + f[2]! * away[2] < 0 ? -1 : 1;
    const nn = f.map((q) => (q * s) / l);
    const p: number[] = [...c];
    const nrm: number[] = [...nn];
    const index: number[] = [];
    ring.forEach((q, j) => {
      p.push(...q);
      nrm.push(...nn);
      const e = 1 + ((j + 1) % m);
      if (s > 0) index.push(0, 1 + j, e);
      else index.push(0, e, 1 + j);
    });
    k.with([0, 0, 0], () => {
      if (o.paint) k.finish(o.paint(Math.min(i, n - 2), 0));
      k.mesh(p, nrm, index);
    });
  }
}

// A cushion: a body along a line in the side view, with a shaped upper face,
// a plain lower one and soft edges all round.
interface Pad {
  // Point and heading (radians) of the line at t metres.
  line: (t: number) => [number, number, number];
  length: number;
  // Which side of the line the upper face is on.
  up?: 1 | -1;
  half: (t: number) => number;
  // Distances of the faces from the line; q runs from -1 to 1 across.
  top: (q: number, t: number) => number;
  bottom: (q: number, t: number) => number;
  // Radius of the long edges (upper, lower) and of the two ends.
  edge: [number, number];
  ends: [number, number];
  seams?: { across?: [number, number][]; along?: [number, number][] };
  gap?: [number, number];
  paint: (q: number, t: number, top: boolean) => Finish;
}

function pad(k: Kit, z: number, p: Pad, coarse = false): void {
  const rough = coarse || k.quality < 0.7;
  const arc = rough ? 3 : 6;
  const wide = p.half(p.length / 2);
  const grow = coarse ? 1 : rough ? 1.6 : 1;
  const edgeCuts = (r: number, n: number) => Array.from({ length: n }, (_, i) => 1 - (r * (1 - Math.cos((i / n) * (Math.PI / 2)))) / wide);
  // Across: the upper face from right to left, then the lower one back.
  const eu = edgeCuts(p.edge[0], arc);
  const el = edgeCuts(p.edge[1], rough ? 2 : 3);
  const inner = cuts(-(1 - p.edge[0] / wide), 1 - p.edge[0] / wide, ((p.gap?.[0] ?? 0.03) * grow) / wide, p.seams?.along, !rough);
  const upper = [...eu.map((q) => -q), ...inner, ...eu.slice().reverse()];
  const lower = [...el, ...[0.4, -0.4], ...el.map((q) => -q).reverse()];
  const ring = [...upper.map((q) => ({ q, top: true })), ...lower.map((q) => ({ q, top: false }))];
  // Along: rounded ends, and close cuts at the seams.
  const ts: { t: number; s: number }[] = [];
  const [r0, r1] = p.ends;
  for (let i = 0; i < arc; i++) ts.push({ t: r0 * (1 - Math.cos((i / arc) * (Math.PI / 2))), s: Math.sin((i / arc) * (Math.PI / 2)) });
  // The first cut of an end stands where the roundness begins.
  ts.forEach((e) => (e.t = r0 - Math.sqrt(Math.max(0, r0 * r0 - (r0 * e.s) ** 2))));
  for (const t of cuts(r0, p.length - r1, (p.gap?.[1] ?? 0.035) * grow, p.seams?.across, !rough)) ts.push({ t, s: 1 });
  for (let i = arc - 1; i >= 0; i--) {
    const s = Math.sin((i / arc) * (Math.PI / 2));
    ts.push({ t: p.length - (r1 - Math.sqrt(Math.max(0, r1 * r1 - (r1 * s) ** 2))), s });
  }
  const up = p.up ?? 1;
  const drop = (d: number, r: number) => (d >= r ? 0 : r - Math.sqrt(Math.max(0, r * r - (r - d) ** 2)));
  const rows = ts.map(({ t, s }) => {
    const [x, y, a] = p.line(t);
    const nx = -Math.sin(a) * up;
    const ny = Math.cos(a) * up;
    const half = p.half(t);
    const mid = (p.top(0, t) + p.bottom(0, t)) / 2;
    return ring.map(({ q, top }): Vec3 => {
      const d = (1 - Math.abs(q)) * half;
      const h = top ? p.top(q, t) - drop(d, p.edge[0]) : p.bottom(q, t) + drop(d, p.edge[1]);
      const g = mid + (h - mid) * s;
      const w = q * (half - Math.min(p.edge[0], half * 0.2) * 0.6 * (1 - s));
      return [x + nx * g, y + ny * g, z + w];
    });
  });
  const first = p.line(0)[2];
  const last = p.line(p.length)[2];
  skin(k, rows, {
    paint: (i, j) => {
      const e = ring[j]!;
      const f = ring[(j + 1) % ring.length]!;
      return p.paint((e.q + f.q) / 2, (ts[i]!.t + ts[i + 1]!.t) / 2, e.top && f.top);
    },
    tips: [[-Math.cos(first), -Math.sin(first), 0], [Math.cos(last), Math.sin(last), 0]],
  });
}

// A straight line for a pad.
const straight = (x: number, y: number, a: number) => (t: number): [number, number, number] => [x + Math.cos(a) * t, y + Math.sin(a) * t, a];

// A line whose heading changes over its length, with its points added up.
function bent(x: number, y: number, length: number, heading: (t: number) => number): (t: number) => [number, number, number] {
  const n = 48;
  const pts: [number, number][] = [[x, y]];
  for (let i = 0; i < n; i++) {
    const a = heading(((i + 0.5) / n) * length);
    const [px, py] = pts[i]!;
    pts.push([px + (Math.cos(a) * length) / n, py + (Math.sin(a) * length) / n]);
  }
  return (t) => {
    const u = clamp((t / length) * n, 0, n);
    const i = Math.min(n - 1, Math.floor(u));
    const w = u - i;
    return [pts[i]![0] + (pts[i + 1]![0] - pts[i]![0]) * w, pts[i]![1] + (pts[i + 1]![1] - pts[i]![1]) * w, heading(t)];
  };
}

// A rectangle with round corners as an outline.
function card(w: number, h: number, r: number, n = 5, cx = 0, cy = 0): P2[] {
  const c = Math.min(r, w / 2 - 1e-4, h / 2 - 1e-4);
  const out: P2[] = [];
  for (const [i, [sx, sy]] of ([[1, 1], [-1, 1], [-1, -1], [1, -1]] as P2[]).entries()) {
    for (let j = 0; j <= n; j++) {
      const a = ((i + j / n) * Math.PI) / 2;
      out.push([cx + sx * (w / 2 - c) + Math.cos(a) * c, cy + sy * (h / 2 - c) + Math.sin(a) * c]);
    }
  }
  return out;
}

// --- Seats --------------------------------------------------------------------------

// The floor under a seat, seen from the seat's centre.
function floorBelow(part: Part, layout: CarLayout): number {
  if (layout.heavy) return -0.45;
  return clamp(layout.hull.profile.clearance + 0.12 - part.center[1], -0.4, -part.size[1] / 2 - 0.05);
}

const PANEL = 0.55; // where the side bolsters of a seat begin, of its half width

// The raised sides of a seat, 0 on the centre panel.
const bolster = (q: number, from = PANEL) => step(from - 0.02, from + (1 - from) * 0.62, Math.abs(q));

function frontCushion(k: Kit, part: Part, layout: CarLayout, side: number): void {
  const [L, H, W] = part.size;
  const floor = floorBelow(part, layout);
  const heavy = !!layout.heavy;
  const half = W / 2 - 0.02;
  const length = L * 0.96;
  // From the round front edge back to the joint, falling a little.
  const line = bent(L / 2, -H * 0.1, length, (t) => Math.PI + 0.07 - 0.5 * (1 - step(0, 0.16, t)));
  const across: [number, number][] = [0.135, 0.195, 0.255, 0.315, 0.375].filter((t) => t < length - 0.06).map((t) => [t, 0.007]);
  const lines = across.map((a) => a[0]);
  pad(k, 0, {
    line,
    length,
    up: -1,
    half: (t) => half * (1 - 0.05 * step(0.12, 0, t)),
    top: (q, t) => {
      const b = bolster(q);
      const between = lines.length > 1 && t > lines[0]! && t < lines[lines.length - 1]! ? Math.sin((Math.PI * (t - lines[0]!)) / 0.06) ** 2 : 0;
      let h = H * 0.2 + b * H * 0.3 * (0.55 + 0.45 * step(0.02, 0.2, t));
      h -= (1 - b) * 0.006 * step(0.1, 0.25, t);
      if (Math.abs(q) < PANEL) h += 0.0035 * between - Math.max(...lines.map((s) => seam(t - s, 0.007))) * 0.004;
      return h - seam(Math.abs(q) - PANEL, 0.03) * 0.007 - seam(Math.abs(q) - 0.84, 0.02) * 0.0025;
    },
    bottom: () => -H * 0.3,
    edge: [0.026, 0.012],
    ends: [0.036, 0.02],
    seams: { across, along: [[-PANEL, 0.03], [PANEL, 0.03], [-0.84, 0.02], [0.84, 0.02]] },
    gap: [0.03, 0.03],
    paint: (q, t, top) => (!top ? F.Black : Math.abs(q) < PANEL && t > 0.075 ? F.Fabric : F.Leather),
  });
  // The pan under it, the side trim with the levers, the recliner covers.
  const outer = side;
  k.finish(F.Black).with([0, -H * 0.36, 0], () => k.box(L * 0.86, H * 0.28, W * 0.84, 0.012), [0, 0, 0.04]);
  const pivot: P2 = [-L * 0.47, H * 0.06];
  const trim: P2[] = [
    [pivot[0] - 0.035, pivot[1] - 0.045], [pivot[0] - 0.038, pivot[1] + 0.01], [pivot[0] - 0.015, pivot[1] + 0.045], [pivot[0] + 0.03, pivot[1] + 0.04],
    [pivot[0] + 0.1, pivot[1] + 0.005], [L * 0.05, -H * 0.1], [L * 0.28, -H * 0.12], [L * 0.33, -H * 0.22], [L * 0.31, -H * 0.44], [L * 0.2, -H * 0.54], [pivot[0] + 0.08, -H * 0.54], [pivot[0] - 0.01, -H * 0.5],
  ];
  k.with([0, 0, outer * (W / 2 - 0.013)], () => {
    k.finish(F.Black).plate(smoothed(trim, 4), 0.018, "z", 0.005);
    // Height lever and backrest wheel.
    k.with([L * 0.12, -H * 0.3, outer * 0.012], () => k.finish(F.Black).plate(smoothed([[-0.075, -0.008], [-0.07, 0.01], [0.055, 0.013], [0.075, 0.002], [0.06, -0.012]], 6), 0.01, "z", 0.003));
    k.with([L * 0.12 - 0.055, -H * 0.3, outer * 0.018], () => k.finish(F.Alu).cyl(0.006, 0.004, "z"));
    k.with([pivot[0], pivot[1], outer * 0.014], () => {
      k.finish(F.Black).cyl(0.034, 0.014, "z");
      k.finish(F.Alu).with([0, 0, outer * 0.006], () => k.ring(0.026, 0.022, 0.005, "z"));
    });
  });
  k.with([pivot[0], pivot[1] - 0.004, -outer * (W / 2 - 0.013)], () => k.finish(F.Black).cyl(0.036, 0.018, "z"));
  // The belt buckle on its stalk beside the tunnel.
  k.with([-L * 0.4, -H * 0.1, -outer * (W / 2 - 0.004)], () => {
    k.finish(F.Black).with([0, 0.03, 0], () => k.box(0.03, 0.1, 0.008, 0.003));
    k.with([0, 0.1, 0], () => {
      k.finish(F.Black).box(0.034, 0.056, 0.02, 0.005);
      k.finish(F.Red).with([0, 0.027, 0], () => k.box(0.026, 0.006, 0.013, 0.002));
    });
    k.finish(F.Steel).with([0, -0.02, 0], () => k.cyl(0.009, 0.014, "z"));
  }, [0, 0, 0.15]);
  if (heavy) suspension(k, part, floor);
  else seatRails(k, part, floor);
}

// Rails on the floor and the links of the height adjuster.
function seatRails(k: Kit, part: Part, floor: number): void {
  const [L, H, W] = part.size;
  const top = -H * 0.46;
  const z = W * 0.36;
  for (const s of [1, -1]) {
    k.with([0, floor, s * z], () => {
      k.finish(F.Steel).with([-0.005, 0.022, 0], () => k.box(L * 0.96, 0.018, 0.034, 0.003));
      k.finish(F.Iron).with([-0.02, 0.038, 0], () => k.box(L * 0.82, 0.018, 0.02, 0.003));
      for (const e of [1, -1]) {
        k.finish(F.Black).with([e * L * 0.44, 0.008, 0], () => k.box(0.06, 0.016, 0.044, 0.004));
        k.finish(F.Steel).with([e * L * 0.44, 0.03, 0], () => k.bolt(0.0075));
      }
      // Two links on each side, leaning back.
      for (const x of [L * 0.24, -L * 0.26]) {
        const h = top - floor - 0.046;
        const lean = Math.atan2(0.035, h);
        k.finish(F.Steel).with([x - 0.016, 0.046 + h / 2, -s * 0.016], () => k.plate(slot(Math.hypot(h, 0.035), 0.015), 0.005, "z", 0.001), [0, 0, Math.PI / 2 + lean]);
        k.finish(F.Alu).with([x, 0.046, -s * 0.02], () => k.cyl(0.008, 0.008, "z"));
      }
    });
  }
  k.finish(F.Steel);
  for (const x of [L * 0.24 - 0.033, -L * 0.26 - 0.033]) k.with([x, top, 0], () => k.cyl(0.011, 2 * z - 0.02, "z"));
  // The bow that frees the rails.
  k.tube([[L * 0.18, floor + 0.04, z - 0.03], [L * 0.52, floor + 0.05, z - 0.05], [L * 0.52, floor + 0.05, -z + 0.05], [L * 0.18, floor + 0.04, -z + 0.03]], 0.0055, 0.03);
}

// A truck's or bus driver's seat floats on air: base plate, bellows, frame.
function suspension(k: Kit, part: Part, floor: number): void {
  const [L, H, W] = part.size;
  const top = -H * 0.5;
  k.finish(F.Iron).with([0, floor + 0.01, 0], () => k.box(L * 0.92, 0.02, W * 0.8, 0.004));
  for (const x of [1, -1]) for (const z of [1, -1]) k.finish(F.Steel).with([x * L * 0.42, floor + 0.02, z * W * 0.35], () => k.bolt(0.008));
  k.finish(F.Black).with([0, floor + 0.045, 0], () => k.box(L * 0.8, 0.05, W * 0.7, 0.012));
  k.finish(F.Steel);
  for (const s of [1, -1]) k.with([0, top - 0.035, s * W * 0.34], () => k.box(L * 0.88, 0.022, 0.036, 0.003));
  k.finish(F.Black).with([0, top - 0.012, 0], () => k.box(L * 0.84, 0.024, W * 0.76, 0.006));
  // The rubber boot, folded.
  const from = floor + 0.07;
  const to = top - 0.046;
  const folds = Math.max(3, Math.round((to - from) / 0.036));
  const rows: Vec3[][] = [];
  for (let i = 0; i <= folds * 4; i++) {
    const w = (1 - Math.cos((i / 4) * Math.PI * 2)) / 2;
    const s = 1 - 0.09 * (1 - w);
    rows.push(card(L * 0.76 * s, W * 0.66 * s, 0.05, 4).map(([x, z]): Vec3 => [x, from + ((to - from) * i) / (folds * 4), z]));
  }
  k.finish(F.Rubber);
  skin(k, rows);
}

// Round corners for an outline (Catmull-Rom through its points).
function smoothed(points: P2[], n: number): P2[] {
  const out: P2[] = [];
  const c = points.length;
  for (let i = 0; i < c; i++) {
    const [a, b, d, e] = [points[(i + c - 1) % c]!, points[i]!, points[(i + 1) % c]!, points[(i + 2) % c]!];
    for (let j = 0; j < n; j++) {
      const t = j / n;
      const f = (u: 0 | 1) => 0.5 * (2 * b[u] + (d[u] - a[u]) * t + (2 * a[u] - 5 * b[u] + 4 * d[u] - e[u]) * t * t + (3 * b[u] - a[u] - 3 * d[u] + e[u]) * t * t * t);
      out.push([f(0), f(1)]);
    }
  }
  return out;
}

// An outline with half round ends, long along x.
function slot(length: number, width: number, cx = 0, cy = 0, n = 5): P2[] {
  return card(length, width, width / 2, n, cx, cy);
}

// A headrest: a soft body on two steel posts. The origin is where the posts
// leave the backrest; a is the lean of the backrest.
function headrest(k: Kit, w: number, h: number, thick: number, gap: number, a: number, forward: number): void {
  k.finish(F.Chrome);
  const post = w * 0.27;
  for (const s of [1, -1]) {
    k.finish(F.Chrome).tube([[0, -0.03, s * post], [0, gap + 0.01, s * post], [forward * 0.8, gap + h * 0.4, s * post]], 0.0058, 0.03, false);
    k.with([0, 0, s * post], () => k.finish(F.Black).turn([[-0.006, 0], [-0.006, 0.0135], [0.007, 0.0135], [0.01, 0.01], [0.01, 0]], "y", 16));
  }
  pad(k, 0, {
    line: bent(forward * 0.4, gap, h, (t) => Math.PI / 2 + a * 0.2 - 0.5 * step(h * 0.5, 0, t) + 0.35 * step(h * 0.55, h, t)),
    length: h,
    up: -1,
    half: (t) => {
      const d = Math.min(t, h - t) / (h * 0.42);
      return (w / 2) * (1 - 0.06 * step(h * 0.4, 0, t)) - (d < 1 ? h * 0.2 * (1 - Math.sqrt(1 - (1 - d) ** 2)) : 0);
    },
    top: (q) => thick * 0.5 - 0.012 * (1 - q * q) + 0.004 - seam(Math.abs(q) - 0.72, 0.05) * 0.0025,
    bottom: (q) => -thick * 0.5 * (1 - 0.15 * q * q),
    edge: [thick * 0.36, thick * 0.36],
    ends: [thick * 0.42, thick * 0.45],
    seams: { along: [[-0.72, 0.05], [0.72, 0.05]] },
    gap: [0.035, 0.011],
    paint: (q, _t, top) => (top && Math.abs(q) < 0.72 ? F.Fabric : F.Leather),
  });
}

// How far a headrest may stand above its box: under the roof, if there is one.
function headroom(part: Part, layout: CarLayout): number {
  if (layout.heavy) return 0.06;
  if (layout.shape.body === BodyType.Convertible || layout.shape.body === BodyType.Roadster) return 0.05;
  const roof = layout.hull.top(layout.hull.station(part.center[0] - 0.05)) - 0.05;
  return clamp(roof - part.center[1] - part.size[1] / 2, -0.14, 0.06);
}

function frontBack(k: Kit, part: Part, layout: CarLayout, side: number): void {
  const [D, H, W] = part.size;
  const heavy = !!layout.heavy;
  const lean = 0.14;
  const top = H / 2 + headroom(part, layout);
  const head = H * 0.27;
  const gap = 0.022;
  const low = -H / 2 - 0.03; // tucked in behind the cushion
  const length = (top - head - gap - low) / Math.cos(lean);
  const half = W / 2 - 0.004;
  const x0 = D * 0.1;
  // Lumbar support below, shoulders falling back a little.
  const line = bent(x0, low, length, (t) => Math.PI / 2 + lean + 0.1 * step(length * 0.35, length, t) - 0.12 * step(length * 0.4, 0, t));
  const first = length * 0.2;
  const pitch = 0.058;
  const lines = Array.from({ length: Math.max(1, Math.round((length * 0.62) / pitch)) }, (_, i) => first + i * pitch).filter((t) => t < length - 0.075);
  const across = lines.map((t): [number, number] => [t, 0.007]);
  const corner = 0.1;
  pad(k, 0, {
    line,
    length,
    up: -1,
    half: (t) => {
      const base = half * (0.93 + 0.07 * step(0, length * 0.45, t) - 0.1 * step(length * 0.55, length, t));
      const d = length - t;
      return base - (d < corner ? 0.045 * (1 - Math.sqrt(Math.max(0, 1 - (1 - d / corner) ** 2))) : 0);
    },
    top: (q, t) => {
      const b = bolster(q);
      const strong = 0.65 + 0.35 * step(0, length * 0.3, t) - 0.6 * step(length * 0.55, length * 0.95, t);
      const inside = t > lines[0]! && t < lines[lines.length - 1]!;
      let h = D * 0.36 + b * 0.034 * strong + 0.008 * Math.exp(-(((t - length * 0.28) / 0.09) ** 2));
      h -= (1 - b) * 0.006;
      if (Math.abs(q) < PANEL) h += (inside ? 0.0035 * Math.sin((Math.PI * (t - first)) / pitch) ** 2 : 0) - Math.max(...lines.map((s) => seam(t - s, 0.007))) * 0.004;
      return h - seam(Math.abs(q) - PANEL, 0.03) * 0.007 - seam(Math.abs(q) - 0.84, 0.02) * 0.0025;
    },
    bottom: (q) => -D * 0.3 + 0.012 * q * q,
    edge: [0.028, 0.022],
    ends: [0.02, 0.032],
    seams: { across, along: [[-PANEL, 0.03], [PANEL, 0.03], [-0.84, 0.02], [0.84, 0.02]] },
    gap: [0.03, 0.032],
    paint: (q, t, up) => (up && Math.abs(q) < PANEL && t < length - 0.05 ? F.Fabric : F.Leather),
  });
  // The hard shell on its back with a pocket.
  const [mx, my, ma] = line(length * 0.45);
  k.with([mx, my, 0], () => {
    k.finish(F.Black).with([-D * 0.3 - 0.002, 0, 0], () => k.plate(card(W * 0.72, length * 0.72, 0.05, 6), 0.012, "x", 0.004));
    k.finish(F.Leather).with([-D * 0.3 - 0.011, -length * 0.12, 0], () => k.plate(card(W * 0.6, length * 0.4, 0.03, 5), 0.008, "x", 0.003));
  }, [0, 0, ma - Math.PI / 2]);
  // The recliner's side plates down to the joint.
  for (const s of [1, -1]) {
    k.finish(F.Steel).with([x0 + 0.005, -H / 2 + 0.02, s * (half * 0.9)], () => k.plate(slot(0.12, 0.05), 0.006, "z", 0.0015), [0, 0, Math.PI / 2 + lean]);
  }
  const [hx, hy, ha] = line(length);
  k.with([hx, hy - 0.004, 0], () => headrest(k, W * 0.56, head, 0.085, gap, 0, 0.02), [0, 0, (ha - Math.PI / 2) * 0.35]);
  if (heavy) {
    // Folding armrests, and the belt coming out of the shoulder.
    for (const s of [1, -1]) {
      k.with([x0 + 0.03, -H * 0.1, s * (W / 2 + 0.022)], () => {
        k.finish(F.Black).cyl(0.024, 0.03, "z");
        k.finish(F.Leather).with([0.13, 0.012, 0], () => k.box(0.27, 0.038, 0.042, 0.014));
      });
    }
    k.finish(F.Black).with([hx, hy - 0.008, side * W * 0.29], () => k.box(0.05, 0.03, 0.06, 0.008));
  }
}

// The seats of a rear bench across its width, from right to left.
function places(width: number): number[] {
  const n = width > 0.95 ? 3 : 2;
  return Array.from({ length: n }, (_, i) => (i - (n - 1) / 2) * (width / n) * (n === 3 ? 1.02 : 1));
}

// The hollow of each place on a bench: 0 between the places, 1 in them.
function hollow(z: number, at: number[], width: number): number {
  const w = width / at.length;
  let h = 0;
  for (const c of at) h = Math.max(h, 1 - step(w * 0.24, w * 0.47, Math.abs(z - c)));
  return h;
}

// Whether a point lies on the middle panel of a place.
const onPlace = (z: number, at: number[], width: number) => at.some((c) => Math.abs(z - c) < (width / at.length) * 0.3);

function rearCushion(k: Kit, part: Part, layout: CarLayout): void {
  const [L, H, W] = part.size;
  const floor = floorBelow(part, layout);
  const at = places(W);
  const half = W / 2;
  const w = W / at.length;
  const line = bent(L / 2, -H * 0.06, L * 0.97, (t) => Math.PI + 0.05 - 0.45 * (1 - step(0, 0.15, t)));
  const across: [number, number][] = [0.13, 0.2, 0.27, 0.34].map((t) => [t, 0.007]);
  const lines = across.map((a) => a[0]);
  const edges = at.flatMap((c) => [c - w * 0.3, c + w * 0.3]);
  const outer = at.length === 3 ? (z: number) => Math.abs(z) > w * 0.5 : () => true;
  pad(k, 0, {
    line,
    length: L * 0.97,
    up: -1,
    half: () => half,
    top: (q, t) => {
      const z = q * half;
      const h = hollow(z, at, W);
      const deep = outer(z) ? 1 : 0.45;
      const panel = onPlace(z, at, W);
      const between = t > lines[0]! && t < lines[3]! ? Math.sin((Math.PI * (t - lines[0]!)) / 0.07) ** 2 : 0;
      let y = H * 0.44 - h * 0.02 * deep * step(0.02, 0.2, t);
      if (panel) y += 0.0035 * between - Math.max(...lines.map((s) => seam(t - s, 0.007))) * 0.004;
      return y - Math.max(...edges.map((e) => seam(z - e, 0.012))) * 0.006;
    },
    bottom: () => -H * 0.34,
    edge: [0.028, 0.014],
    ends: [0.038, 0.02],
    seams: { across, along: edges.map((e) => [e / half, 0.012 / half]) },
    gap: [0.034, 0.035],
    paint: (q, t, top) => (!top ? F.Black : onPlace(q * half, at, W) && t > 0.075 ? F.Fabric : F.Leather),
  });
  // The seat base: a pressed panel from the front edge down to the floor,
  // with ribs, and the wire frame in the cushion's lower edge.
  const x = L * 0.36;
  const h = -H * 0.34 - floor;
  k.finish(F.Iron).with([x, floor + h / 2, 0], () => {
    k.box(0.012, h + 0.02, W * 0.94, 0.004);
    k.with([-0.03, -h / 2 + 0.005, 0], () => k.box(0.07, 0.01, W * 0.94, 0.003));
    k.row(Math.max(3, Math.round(W / 0.2)), [0, 0, W / Math.max(3, Math.round(W / 0.2))], () => k.with([0.007, 0, 0], () => k.plate(slot(h * 0.72, 0.05), 0.01, "x", 0.004), [Math.PI / 2, 0, 0]));
  }, [0, 0, -0.12]);
  // Buckles between the places and the covers of the child seat mounts.
  const buckles = at.length === 3 ? [-w * 0.5 - 0.02, -w * 0.5 + 0.035, w * 0.5 + 0.02] : [-0.03, 0.03];
  for (const z of buckles) {
    k.with([-L * 0.4, H * 0.42, z], () => {
      k.finish(F.Black).with([0, 0.012, 0], () => k.box(0.018, 0.05, 0.03, 0.004));
      k.finish(F.Red).with([0, 0.037, 0], () => k.box(0.012, 0.005, 0.022, 0.0015));
    }, [0, 0, -0.35]);
  }
}

function rearBack(k: Kit, part: Part, layout: CarLayout): void {
  const [D, H, W] = part.size;
  const at = places(W);
  const w = W / at.length;
  const lean = 0.14;
  const top = H / 2 + headroom(part, layout);
  const head = H * 0.24;
  const gap = 0.018;
  const low = -H / 2 - 0.02;
  const length = (top - head - gap - low) / Math.cos(lean);
  const x0 = D * 0.12;
  const line = bent(x0, low, length, (t) => Math.PI / 2 + lean + 0.08 * step(length * 0.4, length, t) - 0.08 * step(length * 0.35, 0, t));
  const first = length * 0.22;
  const lines = Array.from({ length: 6 }, (_, i) => first + i * 0.066).filter((t) => t < length - 0.075);
  const across = lines.map((t): [number, number] => [t, 0.007]);
  // Split 60/40 between the middle place and the right one.
  const split = at.length === 3 ? -w * 0.5 : 0;
  for (const [from, to] of [[-W / 2, split - 0.002], [split + 0.002, W / 2]] as const) {
    const mid = (from + to) / 2;
    const half = (to - from) / 2;
    const edges = at.flatMap((c) => [c - w * 0.3, c + w * 0.3]).filter((e) => e > from && e < to);
    pad(k, mid, {
      line,
      length,
      up: -1,
      half: (t) => half - (length - t < 0.06 ? 0.018 * (1 - Math.sqrt(Math.max(0, 1 - (1 - (length - t) / 0.06) ** 2))) : 0),
      top: (q, t) => {
        const z = mid + q * half;
        const h = hollow(z, at, W);
        const deep = at.length === 3 && Math.abs(z) < w * 0.5 ? 0.35 : 1;
        const inside = t > lines[0]! && t < lines[lines.length - 1]!;
        let y = D * 0.5 - h * 0.024 * deep * step(length * 0.98, length * 0.6, t);
        if (onPlace(z, at, W)) y += (inside ? 0.0035 * Math.sin((Math.PI * (t - first)) / 0.066) ** 2 : 0) - Math.max(...lines.map((s) => seam(t - s, 0.007))) * 0.004;
        return y - Math.max(...edges.map((e) => seam(z - e, 0.012))) * 0.006;
      },
      bottom: () => -D * 0.26,
      edge: [0.022, 0.01],
      ends: [0.024, 0.03],
      seams: { across, along: edges.map((e) => [(e - mid) / half, 0.012 / half]) },
      gap: [0.036, 0.04],
      paint: (q, t, up) => (up && onPlace(mid + q * half, at, W) && t < length - 0.05 ? F.Fabric : F.Leather),
    });
    // The steel panel on its back.
    const [mx, my, ma] = line(length * 0.48);
    k.with([mx, my, mid], () => {
      k.finish(F.Cast).with([-D * 0.26 - 0.003, 0, 0], () => k.plate(card(2 * half - 0.05, length * 0.8, 0.03, 5), 0.014, "x", 0.003));
      const ribs = Math.max(2, Math.round((2 * half) / 0.17));
      k.row(ribs, [0, 0, (2 * half - 0.06) / ribs], () => k.with([-D * 0.26 - 0.009, 0, 0], () => k.plate(slot(length * 0.62, 0.05), 0.014, "x", 0.004), [Math.PI / 2, 0, 0]));
    }, [0, 0, ma - Math.PI / 2]);
    // The catch at the outer shoulder.
    const s = mid > split ? 1 : -1;
    const [cx, cy] = line(length);
    k.finish(F.Black).with([cx - 0.004, cy + 0.002, mid + s * (half - 0.075)], () => k.box(0.03, 0.014, 0.055, 0.004));
  }
  // Hinge brackets at the lower corners and beside the split.
  for (const z of [W / 2 - 0.01, split, -W / 2 + 0.01]) k.finish(F.Steel).with([x0 - 0.02, -H / 2 + 0.006, z], () => k.cyl(0.016, 0.014, "z"));
  const [hx, hy, ha] = line(length);
  for (const z of at) {
    const middle = at.length === 3 && Math.abs(z) < 0.01;
    k.with([hx, hy - 0.004, z], () => headrest(k, w * (middle ? 0.52 : 0.62), head * (middle ? 0.72 : 1), 0.075, gap, 0, 0.012), [0, 0, (ha - Math.PI / 2) * 0.35]);
  }
}

// --- Bus seats and a truck's bunk -----------------------------------------------------

// A double seat, light because a bus has dozens: side is the side of the car.
function busCushion(k: Kit, part: Part, side: number): void {
  const [L, H, W] = part.size;
  const w = W / 2 - 0.006;
  const wall = side;
  for (const s of [1, -1]) {
    pad(k, s * (W / 4), {
      line: bent(L / 2, -H * 0.05, L * 0.94, (t) => Math.PI + 0.05 - 0.4 * (1 - step(0, 0.14, t))),
      length: L * 0.94,
      up: -1,
      half: () => w / 2,
      top: (q) => H * 0.36 + 0.012 * step(0.5, 0.85, Math.abs(q)),
      bottom: () => -H * 0.2,
      edge: [0.022, 0.012],
      ends: [0.03, 0.02],
      gap: [0.11, 0.13],
      paint: (q, _t, top) => (!top ? F.Black : Math.abs(q) < 0.62 ? F.Fabric : F.Leather),
    }, true);
  }
  const floor = -0.45;
  const y = -H * 0.2 - 0.016;
  k.finish(F.Steel);
  for (const x of [L * 0.26, -L * 0.3]) k.with([x, y, 0], () => k.box(0.034, 0.032, W * 0.96, 0));
  // One leg at the aisle, the wall carries the other end.
  k.with([-L * 0.02, (y + floor) / 2, -wall * W * 0.22], () => k.plate([[-0.17, (y - floor) / 2], [0.17, (y - floor) / 2], [0.06, 0], [0.13, -(y - floor) / 2 + 0.012], [-0.15, -(y - floor) / 2 + 0.012], [-0.05, 0]], 0.03, "z", 0.003));
  k.with([-L * 0.02, floor + 0.006, -wall * W * 0.22], () => k.box(0.34, 0.012, 0.07, 0));
}

function busBack(k: Kit, part: Part, side: number): void {
  const [D, H, W] = part.size;
  const lean = 0.12;
  const length = H * 1.08;
  const line = bent(D * 0.1, -H / 2, length, (t) => Math.PI / 2 + lean + 0.1 * step(length * 0.4, length, t));
  for (const s of [1, -1]) {
    pad(k, s * (W / 4), {
      line,
      length,
      up: -1,
      half: (t) => (W / 4 - 0.004) * (1 - 0.3 * step(length * 0.62, length * 0.84, t)),
      top: (q, t) => D * 0.3 + 0.014 * step(0.5, 0.85, Math.abs(q)) + 0.01 * step(length * 0.72, length * 0.85, t),
      bottom: () => -D * 0.24,
      edge: [0.022, 0.014],
      ends: [0.02, 0.028],
      gap: [0.11, 0.09],
      paint: (q, t, top) => (!top ? F.Black : Math.abs(q) < 0.62 && t < length * 0.72 ? F.Fabric : F.Leather),
    }, true);
  }
  // The handle at the aisle.
  const [x, y] = line(length * 0.86);
  const z = -side * (W / 2 - 0.05);
  k.finish(F.Chrome).tube([[x - 0.01, y - 0.09, z], [x - 0.015, y + 0.03, z], [x - 0.015, y + 0.03, z + side * 0.05]], 0.011, 0.03);
}

function bunk(k: Kit, part: Part): void {
  const [L, H, W] = part.size;
  const z: [number, number][] = [-0.5, 0, 0.5].map((q) => [q, 0.012 / (W / 2)]);
  const across: [number, number][] = [1, 2, 3, 4].map((i) => [(L * i) / 5, 0.012]);
  pad(k, 0, {
    line: straight(L / 2, H * 0.1, Math.PI),
    length: L,
    up: -1,
    half: () => W / 2,
    top: (q, t) => H * 0.4 - 0.008 * Math.max(...z.map(([s, w]) => seam(q - s, w)), ...across.map(([s, w]) => seam(t - s, w))),
    bottom: () => -H * 0.32,
    edge: [0.03, 0.03],
    ends: [0.03, 0.03],
    seams: { along: z, across },
    gap: [0.12, 0.08],
    paint: (_q, _t, top) => (top ? F.Fabric : F.Leather),
  });
  // The tray it lies on, with its lattice.
  k.finish(F.Black).with([0, -H * 0.38, 0], () => k.box(L * 0.98, H * 0.22, W * 0.985, 0.01));
  k.finish(F.Alu).with([L / 2 - 0.004, -H * 0.38, 0], () => k.box(0.014, H * 0.26, W * 0.985, 0.004));
  // The locker under it: two ends and a front with two flaps.
  const h = 0.5 - H * 0.49;
  const y = -H * 0.49 - h / 2;
  for (const s of [1, -1]) {
    k.finish(F.Black).with([0, y, s * (W / 2 - 0.03)], () => k.box(L * 0.92, h, 0.018, 0.004));
    k.with([L * 0.46 + 0.006, y + 0.01, s * W * 0.235], () => {
      k.finish(F.Leather).plate(card(W * 0.44, h * 0.8, 0.03, 5), 0.012, "x", 0.004);
      k.finish(F.Alu).with([0.007, h * 0.28, 0], () => k.plate(card(0.12, 0.024, 0.01, 4), 0.006, "x", 0.002));
    });
  }
  k.finish(F.Black).with([L * 0.46 - 0.006, y, 0], () => k.box(0.014, h, W * 0.97, 0.004));
}

// --- Dashboard ----------------------------------------------------------------------------

// A flat wedge of a sports car has its windscreen where the dashboard of the
// layout stands: how far dashboard and steering wheel sit lower there.
function underScreen(layout: CarLayout): number {
  const dash = layout.parts.find((p) => p.id === "dashboard");
  const wheel = layout.parts.find((p) => p.id === "steering-wheel");
  if (!dash || !wheel || layout.heavy) return 0;
  const { hull } = layout;
  const open = layout.shape.body === BodyType.Convertible || layout.shape.body === BodyType.Roadster;
  const spots: Vec3[] = [
    [dash.center[0] + 0.11, dash.center[1] + 0.07, dash.size[2] * 0.47],
    [dash.center[0] - 0.02, dash.center[1] + 0.18, wheel.center[2] + 0.12],
  ];
  if (!open) spots.push([wheel.center[0] + 0.08, wheel.center[1] + 0.17, wheel.center[2]], [wheel.center[0] + 0.06, wheel.center[1] + 0.13, wheel.center[2] + 0.13]);
  let sink = 0;
  for (const [x, y, z] of spots) {
    const u = hull.station(x);
    let top = hull.top(u);
    while (top > y - 0.15 && hull.halfWidth(u, top) < Math.abs(z)) top -= 0.005;
    sink = Math.max(sink, y + 0.012 - top);
  }
  return Math.min(0.13, sink);
}

function dashboard(k: Kit, part: Part, layout: CarLayout): void {
  const [D, H, W] = part.size;
  const hw = W / 2;
  const wheel = layout.parts.find((p) => p.id === "steering-wheel");
  const zd = wheel ? clamp(wheel.center[2] - part.center[2], -hw + 0.2, hw - 0.2) : hw * 0.5;
  const heavy = !!layout.heavy;
  // A bus driver sits in the middle of a short dashboard.
  const short = Math.abs(zd) < 0.2;
  const zc = short ? -hw + 0.17 : 0;
  const yTop = H / 2;
  const xr = -D / 2 + 0.012; // the rear edge of the pad
  const xf = D / 2 - 0.004;

  // The upper pad, soft and curved, with the seam of the airbag.
  const bag = short ? null : { z: -zd, half: 0.16, x0: -D * 0.16, x1: D * 0.16 };
  const nose = 0.021;
  const zSeams: [number, number][] = bag ? [[bag.z - bag.half, 0.006], [bag.z + bag.half, 0.006]] : [];
  const xSeams: [number, number][] = [[xr + 0.045, 0.006], ...(bag ? ([[bag.x0, 0.006], [bag.x1, 0.006]] as [number, number][]) : [])];
  const fine = k.quality > 0.7;
  const xs = cuts(xr + nose, xf - 0.012, fine ? 0.024 : 0.04, xSeams, fine).reverse();
  const crown = (x: number) => yTop - 1.1 * Math.max(0, x + 0.03) ** 2 - 0.6 * Math.max(0, -0.05 - x) ** 2;
  const pad0 = (z: number): Vec3[] => {
    const u = Math.abs(z) / hw;
    const s = Math.sqrt(Math.max(0.02, 1 - Math.max(0, (Math.abs(z) - (hw - 0.03)) / 0.0302) ** 2));
    const at = (x: number, y: number): Vec3 => [x - (0.05 * u * u * u + 0.05 * (1 - s)) * step(0, xf, x) + (0.018 * u * u + 0.014 * (1 - s)) * step(0, xr, x), yTop - 0.032 + (y - (yTop - 0.032)) * s, z];
    const out: Vec3[] = [at(xf, crown(xf) - 0.014)];
    for (const x of xs) {
      let y = crown(x) - seam(x - (xr + 0.045), 0.006) * 0.0025;
      if (bag) {
        const inZ = 1 - step(bag.half - 0.004, bag.half + 0.004, Math.abs(z - bag.z));
        const inX = step(bag.x0 - 0.004, bag.x0 + 0.004, x) * (1 - step(bag.x1 - 0.004, bag.x1 + 0.004, x));
        y -= 0.0035 * Math.max(inZ * Math.max(seam(x - bag.x0, 0.006), seam(x - bag.x1, 0.006)), inX * Math.max(...zSeams.map(([p]) => seam(z - p, 0.006))));
      }
      out.push(at(x, y));
    }
    const cy = crown(xr + nose) - nose;
    const n = fine ? 8 : 4;
    for (let i = 1; i <= n; i++) {
      const a = Math.PI / 2 + (i / n) * Math.PI;
      out.push(at(xr + nose + Math.cos(a) * nose, cy + Math.sin(a) * nose));
    }
    out.push(at(0, yTop - 0.05), at(xf - 0.01, crown(xf) - 0.03));
    return out;
  };
  const zs = cuts(-hw + 0.03, hw - 0.03, fine ? 0.06 : 0.1, zSeams, fine);
  const round = [1, 0.97, 0.87, 0.7, 0.5, 0.26].map((e) => hw - 0.03 + 0.03 * e);
  k.finish(F.Leather);
  skin(k, [...round.map((z) => pad0(-z)), ...zs.map(pad0), ...round.slice().reverse().map(pad0)], { caps: [true, true] });

  // The panel under it: the band with the vents, then sloping away to the
  // knees; a shell, so the beam shows behind it.
  const yBand = yTop - 0.05;
  const yLow = yBand - 0.062;
  const yEnd = Math.min(-H / 2 - 0.02, yLow - 0.145);
  const xb = xr + 0.012;
  const xe = xb + (heavy ? 0.08 : 0.05);
  const sweep = (z: number) => 0.018 * (z / hw) ** 2;
  const face: P2[] = [[xb + 0.02, yBand + 0.01], [xb + 0.002, yBand], [xb, yBand - 0.02], [xb, yLow + 0.02], [xb + 0.002, yLow + 0.004], [xb + 0.008, yLow], [xb + 0.008, yLow - 0.006], [xb + 0.002, yLow - 0.01], [xb + (xe - xb) * 0.35, (yLow + yEnd) / 2 - 0.005], [xe, yEnd + 0.012], [xe + 0.012, yEnd]];
  const inside: P2[] = [[xe + 0.016, yEnd + 0.01], [xb + (xe - xb) * 0.35 + 0.02, (yLow + yEnd) / 2], [xb + 0.02, yLow]];
  const ends = hw - 0.02;
  const zp = cuts(-ends, ends, 0.12);
  skin(k, zp.map((z) => [...face, ...inside].map(([x, y]): Vec3 => [x + sweep(z), y, z])), {
    caps: [true, true],
    paint: (_i, j) => (j >= 1 && j <= 3 ? F.Own : F.Black),
  });

  // The covers that close it towards the doors.
  for (const s of [1, -1]) {
    const cover: P2[] = [[xb + 0.01 + sweep(hw), yBand + 0.012], [D * 0.02, yBand + 0.012], [D * 0.05, yLow], [xe + 0.075, yEnd + 0.02], [xe + 0.02 + sweep(hw), yEnd + 0.004], [xb + (xe - xb) * 0.35 + 0.006 + sweep(hw), (yLow + yEnd) / 2]];
    k.finish(F.Black).with([0, 0, s * (hw - 0.025)], () => k.plate(smoothedCorners(cover, 0.012), 0.01, "z", 0.002));
  }
  // The slot that clears the windscreen, with its louvres.
  if (!short) {
    const x = D * 0.33;
    k.with([x, crown(x) - 0.0005, 0], () => {
      k.finish(F.Rubber).plate(card(0.017, 2 * hw * 0.62, 0.007, 4), 0.003, "y", 0.0008);
      const n = Math.round((2 * hw * 0.6) / 0.03);
      k.finish(F.Black).row(n, [0, 0, 0.03], () => k.with([0, 0.0012, 0], () => k.box(0.016, 0.003, 0.004, 0)));
    }, [0, 0, -Math.atan(2.2 * (x + 0.03))]);
  }

  const slope = Math.atan2(xe - xb, yLow - yEnd);
  const onPanel = (z: number, t: number, build: () => void) => {
    const y = yLow - 0.01 + (yEnd - yLow + 0.02) * t;
    k.with([xb + 0.002 + (xe - xb) * t + sweep(z) - 0.003, y, z], build, [0, 0, slope]);
  };
  const lidH = Math.hypot(yLow - yEnd, xe - xb) * 0.78;
  // Glovebox lid with its seam and grip on the passenger's side.
  if (!short) {
    onPanel(-zd, 0.52, () => {
      k.finish(F.Rubber).with([0.004, 0, 0], () => k.plate(card(0.376, lidH + 0.008, 0.018, 5), 0.008, "x", 0.001));
      k.finish(F.Black).with([-0.003, 0, 0], () => k.plate(card(0.368, lidH, 0.015, 5), 0.014, "x", 0.004));
      k.finish(F.Alu).with([-0.011, lidH * 0.28, 0], () => k.plate(card(0.09, 0.014, 0.006, 4), 0.005, "x", 0.0015));
    });
  }
  // Knee cover, light switch beside the column.
  onPanel(zd, 0.52, () => k.finish(F.Black).with([-0.002, 0, 0], () => k.plate(card(0.3, lidH, 0.02, 5), 0.012, "x", 0.004)));
  if (hw - zd > 0.2) {
    onPanel(zd + 0.19, 0.3, () => {
      k.finish(F.Black).with([-0.004, 0, 0], () => k.cyl(0.021, 0.016, "x"));
      k.finish(F.Alu).with([-0.013, 0, 0], () => k.ring(0.019, 0.016, 0.004, "x"));
    });
  }

  // Vents: outside, and a pair in the middle.
  const yv = (yBand + yLow) / 2 + 0.002;
  const vents: [number, number][] = short ? [[hw - 0.1, 0.13], [zc, 0.13]] : [[hw - 0.1, 0.13], [-hw + 0.1, 0.13], [zc + 0.062, 0.112], [zc - 0.062, 0.112]];
  for (const [z, w] of vents) k.with([xb + sweep(z) - 0.0015, yv, z], () => vent(k, w, 0.05), [0, Math.atan((0.036 * z) / hw ** 2), 0]);

  // The display above them, thin, on its foot.
  const show = heavy ? [0.24, 0.14] as const : [0.23, 0.115] as const;
  k.with([xr + 0.004, yTop + 0.012, zc], () => {
    k.finish(F.Black).box(0.014, show[1], show[0], 0.005);
    k.finish(F.Alu).with([0.0015, 0, 0], () => k.plate(card(show[0] + 0.005, show[1] + 0.005, 0.008, 4), 0.006, "x", 0.0015));
    k.finish(F.Black).with([0.022, -0.02, 0], () => k.box(0.036, 0.05, 0.08, 0.006));
  }, [0, 0, -0.14]);

  // Climate controls: two wheels and a row of keys.
  onPanel(zc, 0.3, () => {
    k.finish(F.Black).with([-0.004, 0, 0], () => k.plate(card(0.24, 0.046, 0.01, 4), 0.016, "x", 0.003));
    for (const s of [1, -1]) {
      k.with([-0.018, 0, s * 0.092], () => {
        k.finish(F.Black).turn([[-0.012, 0], [-0.012, 0.0135], [-0.01, 0.0155], [0.008, 0.0165], [0.008, 0]], "x", 24);
        k.finish(F.Alu).ring(0.0178, 0.0165, 0.006, "x");
        k.finish(F.Light).with([-0.0125, 0.0085, 0], () => k.box(0.0015, 0.007, 0.0018, 0));
      });
    }
    k.finish(F.Leather).row(5, [0, 0, 0.0265], () => k.with([-0.0135, 0, 0], () => k.box(0.006, 0.019, 0.0235, 0.002)));
  });
  console_(k, xb, xe, yLow, yEnd, zc, short);

  binnacle(k, heavy, yTop, zd, D);

  // Behind it: the steel beam from door to door with its brackets, the
  // blower and air box, the airbag's housing.
  const bx = D * 0.16;
  const by = yTop - 0.105;
  k.finish(F.Steel).with([bx, by, 0], () => k.cyl(0.024, 2 * hw - 0.03, "z", 0.024, 0.002));
  for (const s of [1, -1]) {
    k.finish(F.Steel).with([bx, by, s * (hw - 0.012)], () => {
      k.plate(card(0.1, 0.12, 0.02, 4), 0.006, "z", 0.001);
      for (const c of [[0.035, 0.045], [-0.035, 0.045], [0.035, -0.045], [-0.035, -0.045]] as P2[]) k.with([c[0], c[1], s * 0.002], () => k.bolt(0.006, "z"), s < 0 ? [0, Math.PI, 0] : [0, 0, 0]);
    });
  }
  // The column hangs on two plates.
  for (const s of [1, -1]) k.finish(F.Steel).with([bx - 0.03, by + 0.005, zd + s * 0.05], () => k.plate([[-0.07, 0.03], [0.05, 0.035], [0.055, -0.03], [0, -0.035]], 0.006, "z", 0.001));
  if (!short) {
    for (const s of [1, -1]) k.finish(F.Steel).with([bx - 0.01, (by + yEnd) / 2 - 0.01, zc + s * 0.15], () => k.box(0.03, by - yEnd, 0.008, 0.002));
    airBox(k, bx, by, yTop, yEnd, D, zd);
  }
  if (bag) {
    k.with([(bag.x0 + bag.x1) / 2, yTop - 0.075, bag.z], () => {
      k.finish(F.Alu).box(D * 0.3, 0.05, bag.half * 1.7, 0.008);
      k.finish(F.Steel).with([0, 0.02, 0], () => k.box(D * 0.36, 0.004, bag.half * 1.86, 0));
    });
  }
}

// An air vent: a bright frame, slats, the vanes behind them and the tab.
function vent(k: Kit, w: number, h: number): void {
  k.finish(F.Alu).with([-0.003, 0, 0], () => k.plate(card(w, h, 0.012, 5), 0.01, "x", 0.002, [card(w - 0.008, h - 0.008, 0.009, 5)]));
  k.finish(F.Rubber).with([0.002, 0, 0], () => k.plate(card(w - 0.006, h - 0.006, 0.01, 4), 0.003, "x", 0));
  k.finish(F.Black);
  k.row(4, [0, (h - 0.012) / 4, 0], () => k.with([-0.003, 0, 0], () => k.box(0.011, 0.0022, w - 0.009, 0.0008), [0, 0, 0.35]));
  k.finish(F.Alu).with([-0.0095, 0, 0], () => k.box(0.005, 0.013, 0.009, 0.0015));
}

// The console below the middle: a tray, the tunnel's beginning, the selector.
function console_(k: Kit, xb: number, xe: number, yLow: number, yEnd: number, zc: number, short: boolean): void {
  if (short) return;
  const y0 = yEnd + 0.012;
  const side: P2[] = [[xe + 0.05, yLow - 0.03], [xb + 0.03, yLow - 0.055], [xb - 0.008, y0 - 0.005], [xb - 0.09, y0 - 0.03], [xb - 0.1, y0 - 0.045], [xb - 0.1, y0 - 0.075], [xe + 0.05, y0 - 0.075]];
  const outline = smoothedCorners(side, 0.014);
  const rows: Vec3[][] = [];
  const half = 0.1;
  for (const [z, s] of [[-half, 0.94], [-half + 0.003, 0.975], [-half + 0.01, 1], [half - 0.01, 1], [half - 0.003, 0.975], [half, 0.94]] as const) {
    const cx = (xb + xe) / 2 - 0.01;
    const cy = y0 - 0.03;
    rows.push(outline.map(([x, y]): Vec3 => [cx + (x - cx) * s, cy + (y - cy) * s, zc + z]));
  }
  k.finish(F.Black);
  skin(k, rows, { caps: [true, true] });
  k.with([xb - 0.05, y0 - 0.018, zc], () => {
    k.finish(F.Alu).plate(card(0.066, 0.1, 0.012, 5), 0.006, "y", 0.002);
    k.finish(F.Leather).with([0, 0.004, 0], () => k.turn([[0, 0], [0, 0.026], [0.008, 0.022], [0.02, 0.011], [0.03, 0.007], [0.03, 0]], "y", 20));
    k.finish(F.Leather).with([-0.003, 0.042, 0], () => k.sphere(0.0165, [1, 1.15, 1]));
  }, [0, 0, 0.33]);
}

// Corners of an outline cut round with radius r.
function smoothedCorners(points: P2[], r: number, n = 4): P2[] {
  const out: P2[] = [];
  points.forEach((p, i) => {
    const a = points[(i + points.length - 1) % points.length]!;
    const b = points[(i + 1) % points.length]!;
    const la = Math.hypot(a[0] - p[0], a[1] - p[1]);
    const lb = Math.hypot(b[0] - p[0], b[1] - p[1]);
    const d = Math.min(r, la * 0.45, lb * 0.45);
    const s: P2 = [p[0] + ((a[0] - p[0]) / la) * d, p[1] + ((a[1] - p[1]) / la) * d];
    const e: P2 = [p[0] + ((b[0] - p[0]) / lb) * d, p[1] + ((b[1] - p[1]) / lb) * d];
    for (let j = 0; j <= n; j++) {
      const t = j / n;
      const f = (u: 0 | 1) => (1 - t) * (1 - t) * s[u] + 2 * t * (1 - t) * p[u] + t * t * e[u];
      out.push([f(0), f(1)]);
    }
  });
  return out;
}

// The hood over the instruments with two dials and a display between them.
function binnacle(k: Kit, heavy: boolean, yTop: number, zd: number, D: number): void {
  const x0 = heavy ? -D * 0.12 : -D * 0.34;
  const deep = D * 0.62;
  const h = heavy ? 0.125 : 0.105;
  const half = 0.172;
  const base = yTop - 0.012;
  const n = k.quality > 0.7 ? 28 : 16;
  // The arch as a closed ring: flat below, high and round above.
  const arch = (s: number, high: number, x: (y: number) => number): Vec3[] =>
    Array.from({ length: n + 1 }, (_, i): Vec3 => {
      const a = (i / n) * Math.PI;
      const c = Math.cos(a);
      const y = high * Math.pow(Math.sin(a), 0.55);
      return [x(y), base + y, zd + Math.sign(c) * Math.pow(Math.abs(c), 0.62) * half * s];
    });
  const lean = (y: number) => y * 0.22;
  const rows: Vec3[][] = [];
  for (const [u, s, g] of [[1, 0.62, 0.05], [0.85, 0.72, 0.3], [0.65, 0.83, 0.6], [0.45, 0.92, 0.83], [0.25, 0.97, 0.95], [0.1, 0.995, 1], [0.03, 1, 1]] as const) rows.push(arch(s, h * g, (y) => x0 - lean(y) * (1 - u) + deep * u));
  rows.push(arch(0.997, h * 0.995, (y) => x0 - lean(y)), arch(0.975, h * 0.965, (y) => x0 - lean(y) - 0.002), arch(0.955, h * 0.93, (y) => x0 - lean(y) + 0.002));
  const inner = rows.length;
  rows.push(arch(0.93, h * 0.89, (y) => x0 - lean(y) * 0.8 + 0.02), arch(0.9, h * 0.86, (y) => x0 - lean(y) * 0.5 + 0.055));
  skin(k, rows, { caps: [false, true], paint: (i) => (i >= inner - 1 ? F.Black : F.Leather) });
  // Dials and display on the leaning face.
  const r = Math.min(0.043, h * 0.4);
  k.with([x0 + 0.05 - lean(h * 0.45) * 0.5, base + h * 0.46, zd], () => {
    for (const s of [1, -1]) k.with([0, 0, s * 0.088], () => dial(k, r, s > 0 ? 2.2 : 0.9));
    k.finish(F.Alu).with([-0.004, 0, 0], () => k.plate(card(0.074, r * 1.7, 0.006, 4), 0.006, "x", 0.0015));
    k.finish(F.Black).with([-0.007, 0, 0], () => k.plate(card(0.068, r * 1.58, 0.005, 4), 0.004, "x", 0.001));
    k.finish(F.Own).with([-0.0095, r * 0.32, 0], () => k.box(0.0012, 0.004, 0.044, 0));
    k.with([-0.0095, -r * 0.1, 0], () => k.box(0.0012, 0.004, 0.03, 0));
  }, [0, 0, -0.12]);
}

function dial(k: Kit, r: number, needle: number): void {
  k.finish(F.Black).turn([[0.004, 0], [-0.004, 0], [-0.004, r * 0.92]], "x", 32);
  k.finish(F.Chrome).turn([[0.004, r], [-0.012, r], [-0.013, r * 0.97], [-0.012, r * 0.94], [-0.003, r * 0.9]], "x", 36);
  k.finish(F.Light);
  const n = 17;
  for (let i = 0; i < n; i++) {
    const a = (-0.72 + (1.44 * i) / (n - 1)) * Math.PI;
    const long = i % 2 === 0;
    k.with([-0.0048, Math.cos(a) * r * 0.78, Math.sin(a) * r * 0.78], () => k.box(0.0012, r * (long ? 0.2 : 0.11), 0.0017, 0), [a, 0, 0]);
  }
  k.finish(F.Red).with([-0.0075, 0, 0], () => k.with([0, r * 0.32, 0], () => k.box(0.0015, r * 0.86, 0.0022, 0)), [needle, 0, 0]);
  k.finish(F.Black).with([-0.008, 0, 0], () => k.cyl(r * 0.16, 0.006, "x"));
}

// The air box behind the middle and the blower beside it.
function airBox(k: Kit, bx: number, by: number, yTop: number, yEnd: number, D: number, zd: number): void {
  const s = zd >= 0 ? -1 : 1;
  const h = Math.min(0.2, by - yEnd + 0.03);
  k.finish(F.Black).with([bx + 0.03, by - 0.03 - h * 0.42, 0], () => {
    k.box(D * 0.36, h * 0.8, 0.25, 0.014);
    k.row(4, [0, 0, 0.06], () => k.box(D * 0.38, h * 0.82, 0.005, 0.002));
  });
  k.with([bx + 0.035, by - 0.03 - h * 0.42, s * 0.215], () => {
    k.finish(F.Black).turn([[-h * 0.4, 0], [-h * 0.4, 0.05], [-h * 0.34, 0.066], [h * 0.3, 0.07], [h * 0.36, 0.064], [h * 0.36, 0]], "y", 32);
    k.finish(F.Cast).with([0, -h * 0.4, 0], () => k.turn([[-0.022, 0], [-0.022, 0.026], [-0.016, 0.031], [0.002, 0.031], [0.002, 0]], "y", 24));
    k.finish(F.Black).with([-0.02, 0.0, -s * 0.06], () => k.box(0.07, h * 0.5, 0.09, 0.01));
  });
  // The duct along the band to the outer vents.
  k.finish(F.Black).with([-D / 2 + 0.062, yTop - 0.079, 0], () => k.box(0.045, 0.036, 2 * Math.abs(zd) + 0.34, 0.01));
}

// --- Steering -----------------------------------------------------------------------------

// A step in the car, as seen by a part the scene turns by its tilt.
const turned = (p: Vec3, a: number): Vec3 => [p[0] * Math.cos(a) - p[1] * Math.sin(a), p[0] * Math.sin(a) + p[1] * Math.cos(a), p[2]];

function steeringWheel(k: Kit, part: Part, layout: CarLayout): void {
  const R = part.size[1] / 2;
  const heavy = !!layout.heavy;
  // How steeply the column falls towards the front. The scene turns the part
  // by its tilt afterwards (and a truck's stands on the y axis), so that much
  // is taken off here.
  const fall = heavy ? 0.92 : 0.43;
  k.with(turned([0, -underScreen(layout), 0], -(part.tilt ?? 0)), () => {
    rim(k, R);
    hub(k, R);
    column(k, heavy, R);
  }, [0, 0, -fall - (part.tilt ?? 0)]);
}

// The rim: leather, oval, thicker where the thumbs rest.
function rim(k: Kit, R: number): void {
  const n = k.quality > 0.7 ? 72 : 40;
  const m = k.quality > 0.7 ? 16 : 10;
  const rows: Vec3[][] = [];
  for (let i = 0; i < n; i++) {
    const a = (i / n) * Math.PI * 2;
    // Thumb rests above the side spokes.
    const grip = Math.exp(-(((Math.abs(Math.atan2(Math.sin(a), Math.cos(a)) - Math.PI / 2) - 0.75) / 0.28) ** 2)) * 0.0018;
    const across = 0.0135 + grip;
    const deep = 0.0165 + grip * 0.6;
    const r = R - 0.0145;
    rows.push(Array.from({ length: m }, (_, j): Vec3 => {
      const b = (j / m) * Math.PI * 2;
      const q = r + Math.cos(b) * across;
      return [Math.sin(b) * deep, Math.sin(a) * q, Math.cos(a) * q];
    }));
  }
  k.finish(F.Leather);
  skin(k, rows, { round: true });
}

function hub(k: Kit, R: number): void {
  const s = R / 0.19;
  // Spokes: left, right and down, falling from the rim to the hub.
  const spoke = (a: number, w0: number, w1: number, finish: Finish) => {
    const rows: Vec3[][] = [];
    const m = 12;
    const c = Math.cos(a);
    const q = Math.sin(a);
    for (let i = 0; i <= 8; i++) {
      const t = i / 8;
      const r = (0.045 + (0.19 - 0.02 - 0.045) * t) * s;
      const w = (w0 + (w1 - w0) * t + 0.01 * step(0.7, 1, t)) * s;
      const x = 0.02 - 0.016 * step(0.1, 1, t);
      rows.push(Array.from({ length: m }, (_, j): Vec3 => {
        const b = (j / m) * Math.PI * 2;
        const u = Math.sign(Math.cos(b)) * Math.pow(Math.abs(Math.cos(b)), 0.7) * (w / 2);
        const v = Math.sin(b) * 0.0085;
        return [x + v, c * r - q * u, q * r + c * u];
      }));
    }
    k.finish(finish);
    skin(k, rows);
  };
  spoke(Math.PI / 2 + 0.06, 0.06, 0.034, F.Black);
  spoke(-Math.PI / 2 - 0.06, 0.06, 0.034, F.Black);
  for (const e of [1, -1]) spoke(Math.PI + e * 0.17, 0.02, 0.013, F.Cast);
  // The airbag cover: a soft shield with a seam round it.
  const outline = (f: number, x: number, n: number): Vec3[] =>
    Array.from({ length: n }, (_, i): Vec3 => {
      const a = (i / n) * Math.PI * 2;
      const c = Math.cos(a);
      const q = Math.sin(a);
      const y = Math.sign(q) * Math.pow(Math.abs(q), 0.72) * 0.052;
      const z = Math.sign(c) * Math.pow(Math.abs(c), 0.72) * (0.068 - 0.012 * step(0.01, -0.052, y));
      return [x, (y - 0.004) * f * s, z * f * s];
    });
  const n = k.quality > 0.7 ? 40 : 24;
  const cover: [number, number][] = [[0.02, 0.965], [0.004, 1], [-0.006, 0.995], [-0.012, 0.965], [-0.0155, 0.9], [-0.0162, 0.87], [-0.0125, 0.85], [-0.0168, 0.83], [-0.019, 0.76], [-0.0222, 0.58], [-0.0242, 0.38], [-0.025, 0.2], [-0.0252, 0.05]];
  k.finish(F.Leather);
  skin(k, cover.map(([x, f]) => outline(f, x, n)), { caps: [false, true] });
  // The body of the hub behind it.
  k.finish(F.Black);
  skin(k, ([[0.018, 1.02], [0.026, 1.0], [0.04, 0.8], [0.046, 0.62]] as P2[]).map(([x, f]) => outline(f, x, n)), { caps: [false, true] });
  // Keys on the side spokes.
  for (const e of [1, -1]) {
    k.with([0.004, 0.004 * s, e * 0.094 * s], () => {
      k.finish(F.Alu).plate(card(0.044 * s, 0.036 * s, 0.009, 4), 0.012, "x", 0.002);
      k.finish(F.Black).with([-0.007, 0, 0], () => {
        k.with([0, 0.0095 * s, 0], () => k.box(0.005, 0.0125 * s, 0.037 * s, 0.002));
        k.with([0, -0.0095 * s, 0], () => k.box(0.005, 0.0125 * s, 0.037 * s, 0.002));
      });
      k.finish(F.Black).with([-0.008, 0, 0], () => k.cyl(0.0048, 0.011, "z"));
    }, [e * -0.06, 0, 0]);
  }
}

function column(k: Kit, heavy: boolean, R: number): void {
  const s = Math.min(1.1, R / 0.19);
  // Clock spring and switch housing.
  k.finish(F.Black).turn([[0.044, 0], [0.044, 0.036 * s], [0.052, 0.039 * s], [0.064, 0.039 * s], [0.068, 0.035 * s], [0.068, 0]], "x", 36);
  // The shroud: two halves with a seam at half height.
  const n = 28;
  const ring = (x: number, w: number, h: number, dy: number): Vec3[] =>
    Array.from({ length: n }, (_, i): Vec3 => {
      const a = (i / n) * Math.PI * 2;
      const c = Math.cos(a);
      const q = Math.sin(a);
      const cut = Math.abs(q) < 0.05 ? 0.965 : 1;
      return [x, dy + Math.sign(q) * Math.pow(Math.abs(q), 0.75) * h * cut, Math.sign(c) * Math.pow(Math.abs(c), 0.75) * w * cut];
    });
  const long = heavy ? 0.13 : 0.165;
  k.finish(F.Black);
  skin(k, [ring(0.068, 0.04 * s, 0.036 * s, -0.004), ring(0.071, 0.046 * s, 0.041 * s, -0.005), ring(0.085, 0.049 * s, 0.043 * s, -0.007), ring(long * 0.75, 0.047 * s, 0.041 * s, -0.008), ring(long, 0.041 * s, 0.035 * s, -0.006), ring(long + 0.004, 0.036 * s, 0.03 * s, -0.005)], { caps: [true, true] });
  // Stalks for the lights and the wipers.
  for (const e of [1, -1]) {
    k.with([0.086, 0.012, e * 0.045 * s], () => {
      k.finish(F.Black).with([0, 0, e * 0.004], () => k.cyl(0.011, 0.02, "z"));
      const rows: Vec3[][] = [];
      for (const [t, w, h] of [[0, 0.0065, 0.0065], [0.03, 0.006, 0.006], [0.06, 0.0075, 0.0065], [0.1, 0.0095, 0.007], [0.12, 0.0095, 0.007], [0.126, 0.008, 0.006]] as const) {
        rows.push(Array.from({ length: 12 }, (_, j): Vec3 => [-t * 0.16 + Math.sin((j / 12) * Math.PI * 2) * h, 0.12 * t + Math.cos((j / 12) * Math.PI * 2) * w, e * t * s]));
      }
      skin(k, rows, { caps: [false, true] });
      k.finish(F.Light).with([-0.107 * 0.16, 0.0128, e * 0.107 * s], () => k.cyl(0.0098, 0.0016, "z", 0.0098, 0.0002));
    });
  }
  // The jacket tube with its bracket, a joint, the shaft to the bulkhead and
  // the boot where it goes through.
  const end = heavy ? 0.44 : 0.36;
  k.finish(F.Steel).with([(long + end) / 2, 0, 0], () => k.cyl(0.021, end - long, "x"));
  k.finish(F.Cast).with([end - 0.055, 0, 0], () => k.box(0.07, 0.03, 0.09, 0.006));
  const kink = heavy ? -0.42 : -0.2;
  k.with([end + 0.02, 0, 0], () => {
    joint(k, kink);
    k.with([0, 0, 0], () => {
      const far = heavy ? 0.42 : 0.2;
      k.finish(F.Steel).with([0.03 + far * 0.3, 0, 0], () => k.cyl(0.0125, far * 0.6, "x"));
      k.finish(F.Alu).with([0.03 + far * 0.74, 0, 0], () => k.cyl(0.0095, far * 0.55, "x"));
      k.finish(F.Rubber).with([far * 0.86, 0, 0], () => k.turn([[-0.036, 0], [-0.036, 0.016], [-0.026, 0.018], [-0.022, 0.026], [-0.014, 0.024], [-0.01, 0.034], [0, 0.032], [0.004, 0.046], [0.012, 0.048], [0.012, 0]], "x", 32));
    }, [0, 0, kink]);
  });
}

// A universal joint in the origin: two forks at right angles and the cross.
function joint(k: Kit, kink: number): void {
  const fork = () => {
    k.finish(F.Steel).with([-0.024, 0, 0], () => k.cyl(0.017, 0.016, "x"));
    for (const s of [1, -1]) k.with([-0.006, 0, s * 0.0145], () => k.box(0.03, 0.02, 0.006, 0.002));
  };
  fork();
  k.with([0, 0, 0], fork, [Math.PI / 2, 0, Math.PI + kink]);
  k.finish(F.Alu).cyl(0.0055, 0.04, "z").cyl(0.0055, 0.04, "y");
}

// --- Ladder frame --------------------------------------------------------------------------

// One bay of a web with holes: both faces and the walls of the holes. The
// ends stay open, the next bay goes on there.
function sheet(k: Kit, x0: number, x1: number, h: number, t: number, holes: P2[][]): void {
  const v2 = (p: P2) => new THREE.Vector2(...p);
  const outline: P2[] = [[x0, -h / 2], [x1, -h / 2], [x1, h / 2], [x0, h / 2]];
  // The filler wants the outline one way round and the holes the other.
  const rings = holes.map((r) => (THREE.ShapeUtils.isClockWise(r.map(v2)) ? r : r.slice().reverse()));
  const faces = THREE.ShapeUtils.triangulateShape(outline.map(v2), rings.map((r) => r.map(v2)));
  const flat = [...outline, ...rings.flat()];
  for (const s of [1, -1]) {
    k.mesh(flat.flatMap(([x, y]) => [x, y, (s * t) / 2]), flat.flatMap(() => [0, 0, s]), faces.flatMap(([a, b, c]) => (s > 0 ? [a!, b!, c!] : [a!, c!, b!])));
  }
  for (const r of rings) {
    const cx = r.reduce((sum, p) => sum + p[0], 0) / r.length;
    const cy = r.reduce((sum, p) => sum + p[1], 0) / r.length;
    const pos: number[] = [];
    const nor: number[] = [];
    const index: number[] = [];
    r.forEach(([x, y], i) => {
      const l = Math.hypot(cx - x, cy - y) || 1;
      for (const s of [1, -1]) {
        pos.push(x, y, (s * t) / 2);
        nor.push((cx - x) / l, (cy - y) / l, 0);
      }
      const a = i * 2;
      const b = ((i + 1) % r.length) * 2;
      index.push(a, a + 1, b, b, a + 1, b + 1);
    });
    k.mesh(pos, nor, index);
  }
}

function frameRail(k: Kit, part: Part, layout: CarLayout, side: number): void {
  const [L, H, W] = part.size;
  const heavy = !!layout.heavy;
  const t = heavy ? 0.01 : 0.006;
  const web = side * (W / 2 - t / 2);
  const crosses = layout.parts.filter((p) => p.id.startsWith("frame-cross-")).map((p) => p.center[0] - part.center[0]);
  // Holes along the web, clear of the cross members.
  const holes: P2[][] = [];
  const joints = Math.max(1, Math.round(L / 0.6));
  const clear = (x: number, r: number) => {
    const u = ((x + L / 2) / L) * joints;
    return Math.abs(u - Math.round(u)) * (L / joints) > r;
  };
  const free = (x: number, w: number) => Math.abs(x) < L / 2 - w && clear(x, heavy ? 0.011 : 0.038) && crosses.every((c) => Math.abs(c - x) > w);
  if (heavy) {
    for (let x = -L / 2 + 0.15; x < L / 2 - 0.1; x += 0.1) {
      if (!free(x, 0.1)) continue;
      const i = Math.round((x + L / 2) / 0.1);
      for (const y of i % 3 === 0 ? [0.075, 0, -0.075] : [0.075, -0.075]) holes.push(circle(0.008, 8, x, y));
    }
  } else {
    for (let x = -L / 2 + 0.2; x < L / 2 - 0.15; x += 0.24) {
      if (free(x, 0.1)) holes.push(slot(0.07, 0.034, x, 0, 4));
      if (free(x + 0.12, 0.07)) holes.push(circle(0.009, 10, x + 0.12, 0.022), circle(0.009, 10, x + 0.12, -0.022));
    }
  }
  // Cut in bays: one plate with all the holes takes far longer to fill.
  const bay = L / joints;
  const inBay = (h: P2[], b: number) => {
    const x = h.reduce((sum, p) => sum + p[0], 0) / h.length;
    return Math.floor((x + L / 2) / bay) === b;
  };
  k.finish(F.Iron);
  for (let b = 0; b < joints; b++) {
    const x0 = -L / 2 + b * bay;
    k.with([0, 0, web], () => sheet(k, x0, -L / 2 + (b + 1) * bay, H, t, holes.filter((h) => inBay(h, b))));
  }
  for (const s of [1, -1]) {
    k.with([0, s * (H / 2 - t / 2), 0], () => k.box(L, t, W, t * 0.3));
    // The lips a car's frame turns in for stiffness.
    if (!heavy) k.with([0, s * (H / 2 - 0.013), -side * (W / 2 - t / 2)], () => k.box(L, 0.026, t, t * 0.3));
  }
  // The plates of the cross members with their rivets, on the outside.
  for (const c of crosses) {
    const x = clamp(c, -L / 2 + 0.05, L / 2 - 0.05);
    const [w, h] = heavy ? [0.16, H * 0.72] : [0.1, H * 0.72];
    k.finish(F.Cast).with([x, 0, side * (W / 2 + 0.002)], () => k.plate(card(w, h, 0.012, 3), 0.005, "z", 0.001));
    k.finish(F.Steel);
    for (const u of [1, -1]) for (const v of [1, -1]) k.with([x + u * w * 0.34, v * h * 0.34, side * (W / 2 + 0.004)], () => k.bolt(heavy ? 0.009 : 0.0065, "z"), side < 0 ? [0, Math.PI, 0] : [0, 0, 0]);
  }
  // Outriggers with the rubber mounts the cab stands on.
  const mounts = heavy ? [] : [L * 0.36, L * 0.16, -L * 0.04, -L * 0.24, -L * 0.42];
  for (const x of mounts) {
    k.with([x, 0, side * W * 0.5], () => {
      k.finish(F.Iron).with([0, H * 0.2, side * 0.04], () => k.plate([[-0.055, 0.02], [0.055, 0.02], [0.03, -0.055], [-0.03, -0.055]], 0.006, "z", 0.001));
      k.with([0, H * 0.36, side * 0.036], () => k.plate(card(0.11, 0.075, 0.02, 4), 0.007, "y", 0.001));
      k.with([0, H * 0.36 + 0.004, side * 0.04], () => {
        k.finish(F.Rubber).turn([[0, 0], [0, 0.028], [0.01, 0.03], [0.02, 0.026], [0.024, 0.02], [0.024, 0]], "y", 20);
        k.finish(F.Steel).with([0, 0.024, 0], () => k.bolt(0.008));
      });
    });
  }
}

function frameCross(k: Kit, part: Part): void {
  const [D, H, W] = part.size;
  const i = Number(part.id.slice("frame-cross-".length)) || 0;
  if (H > 0.14) {
    // A truck's: a channel with holes and broad feet bolted to the rails.
    const t = 0.008;
    const holes = [-0.24, 0, 0.24].map((z) => circle(H * 0.2, 16, z * W, 0));
    k.finish(F.Iron).plate(card(W, H, 0.004, 2), t, "x", 0.0015, holes);
    for (const z of [-0.24, 0, 0.24]) k.with([0, 0, z * W], () => k.ring(H * 0.23, H * 0.19, t * 2.2, "x"));
    for (const s of [1, -1]) k.with([-D * 0.2, s * (H / 2 - t / 2), 0], () => k.box(D * 0.6, t, W, 0.002));
    for (const s of [1, -1]) {
      k.finish(F.Cast).with([-D * 0.1, 0, s * (W / 2 - 0.004)], () => k.box(D * 1.5, H * 0.98, 0.01, 0.003));
      k.with([D * 0.12, 0, s * (W / 2 - 0.05)], () => k.plate([[-0.045, H * 0.46], [0.045, H * 0.46], [0.045, -H * 0.46], [-0.045, -H * 0.46], [-0.02, 0]].map(([z, y]) => [z! * s, y!] as P2), 0.008, "x", 0.001));
      k.finish(F.Steel);
      for (const y of [0.3, 0, -0.3]) k.with([D * 0.12 + 0.004, y * H, s * (W / 2 - 0.03)], () => k.bolt(0.008, "x"));
    }
    return;
  }
  if (i % 2 === 0) {
    // A tube with collars welded into the rails.
    k.finish(F.Iron).cyl(H * 0.42, W - 0.004, "z", H * 0.42, 0.001);
    for (const s of [1, -1]) {
      k.with([0, 0, s * (W / 2 - 0.03)], () => k.turn([[-0.028, H * 0.42], [-0.02, H * 0.5], [0.03, H * 0.62], [0.034, H * 0.62], [0.034, H * 0.4]].map(([a, r]): P2 => [a! , r!]), "z", 24), s < 0 ? [0, Math.PI, 0] : [0, 0, 0]);
    }
  } else {
    // A pressed hat section with holes and flared ends.
    const t = 0.005;
    const holes = [-0.3, -0.15, 0, 0.15, 0.3].map((z) => circle(D * 0.24, 14, 0, z * W).map(([x, y]): P2 => [x, y]));
    k.finish(F.Iron).with([0, H / 2 - t / 2, 0], () => k.plate(card(D * 0.96, W, 0.003, 2), t, "y", 0.001, holes));
    for (const s of [1, -1]) {
      k.with([s * (D * 0.48 - t / 2), 0, 0], () => k.box(t, H * 0.96, W, 0.0015));
      k.with([s * (D * 0.48 + 0.008), -H / 2 + t / 2, 0], () => k.box(0.022, t, W, 0.0015));
      k.with([0, 0, s * (W / 2 - 0.004)], () => k.plate(card(D * 1.6, H * 1.02, 0.012, 3), 0.006, "z", 0.001));
    }
  }
  // Bosses of the bracket that carries what hangs on it.
  if (i === 1 || i === 3) k.finish(F.Steel).row(2, [0, 0, W * 0.6], () => k.with([0, -H / 2, 0], () => k.with([0, 0, 0], () => k.bolt(0.008), [Math.PI, 0, 0])));
}

// --- Spare wheel ------------------------------------------------------------------------------

function spareTyre(k: Kit, part: Part): void {
  const [w, d] = part.size;
  const r = d / 2;
  const h = w / 2;
  const bead = r * 0.62;
  // The section of a tyre from bead to bead: bulging walls with a rib, the
  // shoulder, the tread with four grooves.
  const profile: P2[] = [[-h * 0.7, bead * 0.97], [-h * 0.78, bead], [-h * 0.8, bead * 1.05]];
  const wall = 7;
  for (let i = 1; i <= wall; i++) {
    const t = i / wall;
    profile.push([-h * (0.8 + 0.2 * Math.sin(Math.PI * Math.min(1, t * 0.95)) ** 0.8), bead * 1.05 + (r * 0.955 - bead * 1.05) * t]);
  }
  profile.push([-h * 0.8, r * 0.985], [-h * 0.72, r * 0.995]);
  for (const g of [-0.45, -0.15]) profile.push([h * (g - 0.055), r], [h * (g - 0.04), r - 0.009], [h * (g + 0.04), r - 0.009], [h * (g + 0.055), r]);
  const all = [...profile, ...profile.slice().reverse().map(([a, q]): P2 => [-a, q])];
  k.finish(F.Rubber).turn(all, "x", Math.min(96, k.seg(r)));
  // Blocks on the shoulders.
  const n = k.quality > 0.7 ? 56 : 28;
  for (const s of [1, -1]) {
    k.round(n, "x", () => k.with([s * h * 0.83, r * 0.985, 0], () => k.box(h * 0.3, r * 0.035, ((Math.PI * 2 * r) / n) * 0.62, 0), [0, 0, s * -0.3]), s > 0 ? 0 : Math.PI / n);
  }
  k.finish(F.Rubber);
  for (const s of [1, -1]) k.with([s * h * 0.985, 0, 0], () => k.torus(r * 0.79, 0.0035, "x"));
}

function spareRim(k: Kit, part: Part): void {
  const [w, d] = part.size;
  const r = d / 2;
  const h = w / 2;
  // The well of a steel wheel, open to both sides, its outer face to the rear.
  const t = 0.005;
  k.finish(F.Cast).turn([
    [-h, r * 0.99], [-h * 0.97, r], [-h * 0.88, r * 0.97], [-h * 0.8, r * 0.9], [-h * 0.45, r * 0.88], [-h * 0.3, r * 0.8], [h * 0.3, r * 0.8], [h * 0.45, r * 0.88], [h * 0.8, r * 0.9], [h * 0.88, r * 0.97], [h * 0.97, r], [h, r * 0.99],
    [h * 0.92, r * 0.94], [h * 0.8, r * 0.9 - t], [h * 0.45, r * 0.88 - t], [h * 0.3, r * 0.8 - t], [-h * 0.3, r * 0.8 - t], [-h * 0.45, r * 0.88 - t], [-h * 0.8, r * 0.9 - t], [-h * 0.92, r * 0.94], [-h, r * 0.99],
  ], "x");
  // The dish: a ring of round holes, raised in the middle, five nuts.
  const x = -h * 0.42;
  const rows: P2[] = [[x + 0.014, r * 0.83], [x + 0.004, r * 0.8], [x - 0.012, r * 0.72], [x - 0.016, r * 0.5], [x - 0.004, r * 0.42], [x + 0.004, r * 0.36], [x + 0.004, r * 0.2], [x + 0.002, r * 0.17]];
  k.finish(F.Cast).turn([...rows, ...rows.slice().reverse().map(([a, q]): P2 => [a + t, q]), rows[0]!].reverse(), "x");
  k.round(10, "x", () => k.with([x - 0.0165, r * 0.61, 0], () => {
    k.finish(F.Cast).ring(r * 0.085, r * 0.062, 0.006, "x");
    k.finish(F.Rubber).with([-0.0002, 0, 0], () => k.cyl(r * 0.064, 0.003, "x", r * 0.064, 0));
  }));
  k.finish(F.Steel).round(5, "x", () => k.with([x + 0.004, r * 0.28, 0], () => k.with([0, 0, 0], () => k.bolt(0.0095, "x"), [0, Math.PI, 0])));
  k.finish(F.Black).with([x + 0.002, 0, 0], () => k.turn([[-0.018, 0], [-0.018, r * 0.1], [-0.014, r * 0.15], [0.004, r * 0.17], [0.004, 0]], "x", 28));
  // The carrier behind it.
  k.finish(F.Iron).with([h * 0.35, 0, 0], () => k.cyl(r * 0.34, h * 1.1, "x", r * 0.42));
}

// --- Pickup bed ---------------------------------------------------------------------------------

function bedFloor(k: Kit, part: Part): void {
  const [L, H, W] = part.size;
  const n = Math.max(6, Math.round(W / 0.15));
  // Pressed ribs along the bed.
  const pitch = W / n;
  const outline: P2[] = [[-W / 2, -H * 0.1]];
  for (let i = 0; i < n; i++) {
    const z = -W / 2 + pitch * (i + 0.5);
    outline.push([z - pitch * 0.36, H * 0.16], [z - pitch * 0.28, H / 2], [z + pitch * 0.28, H / 2], [z + pitch * 0.36, H * 0.16]);
  }
  outline.push([W / 2, -H * 0.1]);
  k.finish(F.Own).plate(outline, L, "x", 0.0005);
  k.finish(F.Iron);
  const beams = Math.max(3, Math.round(L / 0.4));
  k.row(beams, [L / beams, 0, 0], () => k.with([0, -H * 0.3, 0], () => k.box(0.06, H * 0.4, W * 0.96, 0.004)));
}

function bedSide(k: Kit, part: Part, side: number): void {
  const [L, H, W] = part.size;
  k.finish(F.Own).with([0, 0, side * W * 0.3], () => k.box(L, H, W * 0.4, 0.006));
  k.with([0, 0, -side * W * 0.4], () => k.box(L, H * 0.98, W * 0.2, 0.003));
  k.with([0, H / 2 - 0.012, 0], () => k.box(L, 0.024, W, 0.008));
  k.finish(F.Black).with([0, H / 2 + 0.002, 0], () => k.box(L * 0.98, 0.006, W * 0.9, 0.002));
  k.finish(F.Own);
  const n = Math.max(2, Math.round(L / 0.5));
  k.row(n, [L / n, 0, 0], () => k.with([0, -H * 0.05, -side * W * 0.5], () => k.box(0.07, H * 0.8, W * 0.12, 0.003)));
  k.finish(F.Steel).row(2, [L * 0.72, 0, 0], () => k.with([0, H * 0.24, -side * W * 0.5], () => k.torus(0.018, 0.004, "z")));
}

function bedTub(k: Kit, part: Part, side: number): void {
  const [L, H, W] = part.size;
  // An arch over the wheel.
  const n = 20;
  const out: P2[] = [];
  for (let i = 0; i <= n; i++) {
    const a = (i / n) * Math.PI;
    out.push([Math.cos(a) * (L / 2), -H / 2 + H * Math.pow(Math.sin(a), 0.62)]);
  }
  void side;
  k.finish(F.Own).plate(out, W, "z", 0.012);
}

function tailgate(k: Kit, part: Part): void {
  const [D, H, W] = part.size;
  k.finish(F.Own).box(D * 0.8, H, W, 0.008);
  // Pressed fields inside, the handle outside, hinges and stays.
  k.row(3, [0, 0, W * 0.31], () => k.with([D * 0.4, -H * 0.03, 0], () => k.plate(card(W * 0.27, H * 0.66, 0.03, 4), D * 0.16, "x", 0.003)));
  k.with([-D * 0.4, H * 0.08, 0], () => {
    k.plate(card(W * 0.8, H * 0.5, 0.04, 5), D * 0.14, "x", 0.003);
    k.finish(F.Black).with([-D * 0.08, H * 0.1, 0], () => k.plate(card(0.17, 0.06, 0.014, 4), 0.01, "x", 0.003));
    k.with([-D * 0.2, H * 0.12, 0], () => k.box(0.012, 0.022, 0.12, 0.005));
  });
  k.finish(F.Black).with([0, H / 2 + 0.002, 0], () => k.box(D * 0.7, 0.008, W * 0.97, 0.002));
  k.finish(F.Steel);
  for (const s of [1, -1]) k.with([0, -H / 2 + 0.02, s * (W / 2 + 0.002)], () => k.cyl(0.012, 0.02, "z"));
}

// --- Behind a truck's cab --------------------------------------------------------------------------

// The coupling plate with its throat to the rear, the jaw and the release.
function fifthWheel(k: Kit, part: Part): void {
  const [H, d] = part.size;
  const r = d / 2;
  const out: P2[] = [];
  const n = 48;
  for (let i = 0; i <= n; i++) {
    const a = -Math.PI + 0.42 + ((Math.PI * 2 - 0.84) * i) / n;
    out.push([Math.cos(a) * r * 0.98, Math.sin(a) * r * 0.9]);
  }
  out.push([-r * 0.99, r * 0.27], [-r * 0.35, 0.052], [-0.02, 0.045]);
  for (let i = 1; i < 8; i++) out.push([Math.sin((i / 8) * Math.PI) * 0.045 - 0.02, Math.cos((i / 8) * Math.PI) * 0.045]);
  out.push([-0.02, -0.045], [-r * 0.35, -0.052], [-r * 0.99, -r * 0.27]);
  k.finish(F.Steel).with([0, H * 0.28, 0], () => k.plate(out, H * 0.42, "y", 0.004));
  k.finish(F.Iron);
  for (const s of [1, -1]) {
    k.with([r * 0.05, -H * 0.14, s * r * 0.5], () => k.box(r * 1.2, H * 0.5, 0.03, 0.005));
    k.with([0, -H * 0.3, s * r * 0.72], () => k.plate([[-0.11, -H * 0.3], [0.11, -H * 0.3], [0.05, H * 0.35], [-0.05, H * 0.35]], 0.05, "z", 0.004));
    k.with([0, -H * 0.1, s * r * 0.72], () => k.cyl(0.024, 0.09, "z"));
  }
  k.with([r * 0.42, -H * 0.14, 0], () => k.box(0.03, H * 0.5, r, 0.005));
  k.finish(F.Steel).with([0.05, -H * 0.08, 0], () => k.box(0.12, H * 0.34, 0.2, 0.01));
  k.finish(F.Red).tube([[0.05, -H * 0.12, 0.1], [0.05, -H * 0.14, r * 0.95], [-0.03, -H * 0.14, r * 1.02]], 0.008, 0.03);
  k.finish(F.Black).round(4, "y", () => k.with([r * 0.7, H * 0.49, 0], () => k.cyl(0.012, 0.004, "y")), Math.PI / 4);
}

function fifthWheelMount(k: Kit, part: Part): void {
  const [L, H, W] = part.size;
  // A ribbed plate, on angles bolted to the frame rails.
  k.finish(F.Iron).with([0, H * 0.3, 0], () => k.box(L, 0.014, W, 0.003));
  const ribs = 6;
  k.row(ribs, [L / ribs, 0, 0], () => k.with([0, H * 0.4, 0], () => k.box(0.05, H * 0.18, W * 0.98, 0.006)));
  for (const s of [1, -1]) {
    k.finish(F.Iron).with([0, -H * 0.12, s * W * 0.43], () => k.box(L * 0.98, H * 0.74, 0.012, 0.003));
    k.finish(F.Steel).row(8, [L / 8.5, 0, 0], () => k.with([0, -H * 0.22, s * (W * 0.43 + 0.006)], () => k.bolt(0.009, "z"), s < 0 ? [0, Math.PI, 0] : [0, 0, 0]));
  }
}

function underrunGuard(k: Kit, part: Part): void {
  const [D, H, W] = part.size;
  k.finish(F.Alu).box(D * 0.7, H, W, 0.012);
  k.finish(F.Iron).with([-D * 0.36, 0, 0], () => k.box(0.004, H * 0.4, W * 0.98, 0.001));
  for (const s of [1, -1]) {
    k.finish(F.Black).with([0, 0, s * (W / 2 + 0.002)], () => k.box(D * 0.74, H * 1.04, 0.02, 0.006));
    k.finish(F.Red).with([-D * 0.37, 0, s * W * 0.36], () => k.box(0.005, H * 0.5, 0.2, 0.001));
    k.finish(F.Iron).with([D * 0.42, H * 0.9, s * 0.43], () => k.plate([[-0.05, 0.13], [0.09, 0.13], [0.05, -0.13], [-0.05, -0.13]], 0.012, "z", 0.002));
    k.finish(F.Steel);
    for (const y of [0.02, -0.02]) k.with([D * 0.42, y + 0.02, s * (0.43 + 0.006)], () => k.bolt(0.008, "z"), s < 0 ? [0, Math.PI, 0] : [0, 0, 0]);
  }
}

function subframe(k: Kit, part: Part): void {
  const [L, H, W] = part.size;
  k.finish(F.Iron);
  for (const s of [1, -1]) {
    k.with([0, -H * 0.1, s * (W / 2 - 0.04)], () => {
      k.with([0, 0, s * 0.03], () => k.box(L, H * 0.8, 0.008, 0.002));
      for (const v of [1, -1]) k.with([0, v * H * 0.36, 0], () => k.box(L, 0.008, 0.066, 0.002));
    });
    const n = Math.max(3, Math.round(L / 1.1));
    k.row(n, [L / n, 0, 0], () => k.with([0, -H * 0.3, s * (W / 2 + 0.002)], () => {
      k.finish(F.Cast).box(0.1, H * 1.1, 0.01, 0.003);
      k.finish(F.Steel).with([0, H * 0.2, s * 0.005], () => k.bolt(0.01, "z"), s < 0 ? [0, Math.PI, 0] : [0, 0, 0]);
    }));
  }
  const n = Math.max(4, Math.round(L / 0.5));
  k.finish(F.Iron).row(n, [L / n, 0, 0], () => {
    k.with([0, H * 0.36, 0], () => k.box(0.05, H * 0.26, W * 1.0, 0.004));
  });
}

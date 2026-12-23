// Behind the cab: the box body of a rigid truck with its frame of profiles
// and its doors, the mudguards over the rear wheels, side fairings or the
// open side guard, and the fins behind a high cab.
import { F } from "../../parts/kit";
import { distanceTo, outline, smax, step01 } from "../curves";
import type { BodyInput, HeavyInput } from "../input";
import type { Field } from "../mesh";
import type { BodyPanel } from "../panels";
import { faceCut, J, type C } from "./cab";
import { guard, marker, rail, trim, type Fittings } from "./fittings";
import { cutFine, panelsOf, skinOf, type Fine } from "./skin";

const Q = { Body: 0, Door: 1, Seal: 2, Hole: 99 };

export function cargoBox(h: HeavyInput, fine: Fine, fit: Fittings): BodyPanel[] {
  const [from, to, bottom, top, half] = h.cargo!;
  const inset = 0.012;
  const f: Field = (x, y, z) => {
    const r = 0.03;
    const d = smax(z - half + inset, smax(y - top + inset, bottom + inset - y, r), r);
    return smax(d, smax(x - to + inset, from + inset - x, r), r);
  };
  const skin = skinOf(f, { min: [from - 0.1, bottom - 0.1, 0], max: [to + 0.1, top + 0.1, half + 0.1] }, 0.09, fine);
  // Two doors that leave the frame free, a seal between them.
  const door: C[] = [[-half, bottom + 0.14], [-half, top - 0.13], [half - 0.085, top - 0.13], [half - 0.085, bottom + 0.14]];
  cutFine(skin, { g: faceCut(door, 0.012, -1, from + 0.05), from: [Q.Body], to: Q.Door, gap: J }, fine);
  cutFine(skin, { g: (_x, _y, z) => z - 0.006, from: [Q.Door], to: Q.Seal }, fine);

  // --- The frame of aluminium profiles -----------------------------------------------
  const { solid } = fit;
  const long = to - from;
  const mid = (from + to) / 2;
  const post = 0.075;
  solid.finish(F.Alu);
  // Along the top and the foot of the side; the lower one is deeper and
  // has a step where the straps hook in.
  solid.with([mid, top - 0.045, half - 0.012], () => solid.box(long - 0.04, 0.09, 0.03, 0.008));
  solid.with([mid, top - 0.013, half - 0.045], () => solid.box(long - 0.04, 0.02, 0.09, 0.007));
  solid.with([mid, bottom + 0.055, half - 0.012], () => solid.box(long - 0.04, 0.11, 0.03, 0.006));
  solid.with([mid, bottom + 0.118, half - 0.008], () => solid.box(long - 0.04, 0.012, 0.026, 0.004));
  // Corner posts, rounded in front.
  for (const [x, w] of [[from + post / 2, post], [to - post / 2, post]] as const) solid.with([x, (bottom + top) / 2, half - post / 2], () => solid.box(w, top - bottom, post, 0.018));
  // The frame round the doors and the head of the front wall, half of each.
  for (const x of [from + 0.02, to - 0.02]) {
    solid.with([x, top - 0.055, (half - post) / 2], () => solid.box(0.042, 0.11, half - post + 0.01, 0.006));
    solid.with([x, bottom + 0.06, (half - post) / 2], () => solid.box(0.042, 0.12, half - post + 0.01, 0.006));
  }
  // Corner castings.
  solid.finish(F.Steel);
  for (const x of [from + 0.045, to - 0.045]) for (const y of [bottom + 0.05, top - 0.05]) solid.with([x, y, half - 0.043], () => solid.box(0.1, 0.106, 0.1, 0.016));

  // --- What is on the doors -----------------------------------------------------------
  const x = from + inset;
  const d0 = bottom + 0.14;
  const d1 = top - 0.13;
  solid.finish(F.Steel);
  // Hinges along the outer edge.
  const hinges = Math.max(3, Math.round((d1 - d0) / 0.55));
  for (let i = 0; i < hinges; i++) {
    const y = d0 + 0.17 + ((d1 - d0 - 0.34) * i) / (hinges - 1);
    solid.finish(F.Steel).with([x - 0.006, y, half - 0.17], () => solid.box(0.012, 0.055, 0.19, 0.003));
    solid.with([x - 0.014, y, half - 0.078], () => solid.cyl(0.013, 0.085, "y"));
    for (const z of [half - 0.14, half - 0.2, half - 0.24]) solid.with([x - 0.012, y, z], () => solid.bolt(0.008, "x"), [0, Math.PI, 0]);
  }
  // Two lock rods per door with cams, guides and the hand lever.
  for (const z of [0.17, half - 0.42]) {
    const o = x - 0.036;
    solid.finish(F.Steel).with([o, (d0 + d1) / 2, z], () => solid.cyl(0.0135, d1 - d0 + 0.17, "y"));
    for (const y of [d0 - 0.06, d1 + 0.06]) {
      const s = y < d0 ? -1 : 1;
      solid.finish(F.Iron).with([o, y, z], () => solid.box(0.036, 0.05, 0.075, 0.007));
      solid.with([o + 0.018, y + s * 0.012, z], () => solid.box(0.03, 0.085, 0.11, 0.006));
    }
    for (const t of [0.1, 0.5, 0.9]) solid.finish(F.Steel).with([o + 0.013, d0 + (d1 - d0) * t, z], () => {
      solid.box(0.03, 0.06, 0.05, 0.006);
      solid.with([0.012, 0, 0], () => solid.box(0.01, 0.06, 0.12, 0.003));
    });
    const ly = Math.min(d0 + 0.62, (d0 + d1) / 2);
    solid.finish(F.Iron).with([o - 0.008, ly, z], () => solid.cyl(0.024, 0.06, "y"));
    rail(solid, [[o - 0.012, ly, z], [o - 0.018, ly - 0.012, z + 0.12], [o - 0.018, ly - 0.012, z + 0.33]], 0.012, 0.03, 0.004);
    solid.finish(F.Steel).with([x - 0.014, ly - 0.012, z + 0.27], () => solid.box(0.03, 0.07, 0.035, 0.006));
  }
  // Bumpers of rubber at the lower corners, lamps up in the frame.
  solid.finish(F.Rubber).with([from - 0.022, bottom + 0.05, half - 0.19], () => solid.box(0.05, 0.08, 0.12, 0.014));
  fit.tail.with([from - 0.004, top - 0.055, half - 0.2], () => fit.tail.box(0.014, 0.028, 0.13, 0.004));
  // Side lamps along the foot.
  const lamps = Math.max(2, Math.round(long / 1.9));
  for (let i = 0; i < lamps; i++) marker(fit, [from + 0.4 + ((long - 0.8) * i) / (lamps - 1), bottom + 0.055, half + 0.006], "z");
  return panelsOf(skin, [[Q.Body, "paint", 0], [Q.Door, "paint", 0.02], [Q.Seal, "trim", 0]]);
}

// Mudguards over the rear wheels: one shell per axle, joined over a tandem.
export function rearGuards(b: BodyInput, h: HeavyInput, fit: Fittings): void {
  const { clear, solid } = fit;
  const under = h.cargo ? h.cargo[2] : 9;
  const rear = h.wheels.filter((w) => !w.front).sort((p, q) => q.x - p.x);
  const r = Math.min(b.wheel + 0.075, under - b.wheel - 0.02);
  rear.forEach((w, i) => {
    const z0 = w.z - w.width / 2 - 0.02;
    const z1 = Math.min(b.width / 2 - 0.004, w.z + w.width / 2 + 0.025);
    const first = i === 0;
    const last = i === rear.length - 1;
    // Between two axles the shells meet over the gap.
    const gap = rear.length > 1 ? Math.abs(rear[0]!.x - rear[1]!.x) / 2 : 9;
    const meet = gap < r ? (Math.acos(gap / r) * 180) / Math.PI : 14;
    guard(clear.finish(trim), w.x, b.wheel, r, first ? 8 : meet, last ? 186 : 180 - meet, z0, z1);
    // The tubes that carry it, from the frame.
    for (const a of [48, 132]) {
      const t = (a * Math.PI) / 180;
      solid.finish(F.Steel).with([w.x + Math.cos(t) * (r + 0.022), b.wheel + Math.sin(t) * (r + 0.022), (0.5 + z1 - 0.1) / 2], () => solid.cyl(0.017, z1 - 0.1 - 0.5, "z"));
    }
    // Spray flap with its ribs behind the last wheel.
    if (last) {
      const y1 = b.wheel - 0.05;
      const y0 = 0.2;
      solid.finish(F.Rubber).with([w.x - r - 0.004, (y0 + y1) / 2, (z0 + z1) / 2], () => {
        solid.box(0.01, y1 - y0, z1 - z0 - 0.03, 0.003);
        for (const k of [-0.36, -0.12, 0.12, 0.36]) solid.with([-0.007, 0, k * (z1 - z0)], () => solid.box(0.006, y1 - y0 - 0.06, 0.014, 0.002));
      });
    }
  });
}

// Round the lamp blocks at the end of the frame (parts of ../../heavy.ts):
// their housing, the bars between the chambers and the rings in them.
export function lampFrames(h: HeavyInput, fit: Fittings): void {
  const { solid } = fit;
  if (!h.lamp) return;
  const [x, y, z0, deep, tall, w] = h.lamp;
  solid.with([x - deep / 2, y, z0], () => {
    solid.finish(F.Black).with([deep + 0.004, 0, 0], () => solid.box(0.03, tall + 0.03, w + 0.03, 0.008));
    for (const s of [-1, 1]) {
      solid.with([0.024, s * (tall / 2 + 0.006), 0], () => solid.box(0.07, 0.014, w + 0.028, 0.004));
      solid.with([0.024, 0, s * (w / 2 + 0.006)], () => solid.box(0.07, tall + 0.02, 0.014, 0.004));
    }
    const c = w / 4;
    const r = Math.min(c, tall) * 0.4;
    for (const i of [-1, 0, 1]) solid.with([-0.001, 0, i * c], () => solid.box(0.008, tall, 0.007, 0.002));
    for (const i of [-1.5, -0.5, 0.5, 1.5]) solid.finish(F.Chrome).with([-0.001, 0, i * c], () => solid.ring(r, r * 0.88, 0.008));
    // The indicator outside, the white lamp inside.
    solid.finish(F.Orange).with([-0.001, 0, 1.5 * c], () => solid.cyl(r * 0.88, 0.006, "x"));
    solid.finish(F.Light).with([-0.001, 0, -1.5 * c], () => solid.cyl(r * 0.88, 0.006, "x"));
  });
}

// A sheet beside the vehicle: an outline cut from a side that stands almost
// upright.
function sheet(z: (x: number, y: number) => number, points: C[], radius: number, fine: Fine, joints: number[], cell = 0.07): BodyPanel[] {
  const xs = points.map((q) => q[0]);
  const ys = points.map((q) => q[1]);
  const x0 = Math.min(...xs) - 0.1;
  const x1 = Math.max(...xs) + 0.1;
  const y0 = Math.min(...ys) - 0.1;
  const y1 = Math.max(...ys) + 0.1;
  const f: Field = (x, y, q) => (q - z(x, y)) * 0.97;
  const skin = skinOf(f, { min: [x0, y0, 0], max: [x1, y1, 1.4] }, cell, fine);
  const d = distanceTo(outline(points, radius));
  cutFine(skin, { g: (x, y) => -d(x, y), from: [0], to: 99, gap: 0 }, fine);
  joints.forEach((x, i) => cutFine(skin, { g: (q) => q - x, from: [0], to: i + 1, gap: J }, fine));
  return panelsOf(skin, [0, ...joints.map((_, i) => i + 1)].map((l) => [l, "paint", 0.022] as const));
}

// Fairings between the axles of a tractor.
export function skirts(b: BodyInput, h: HeavyInput, fine: Fine, fit: Fittings, front: number, top = 1.02): BodyPanel[] {
  const { plan: p } = h;
  const rear = Math.max(...h.wheels.filter((w) => !w.front).map((w) => w.x));
  const a = rear + p.r + 0.17;
  const c = front;
  if (c - a < 0.7) return [];
  const half = b.width / 2;
  const low = p.clearance + 0.06;
  const z = (_x: number, y: number) => half - 0.014 - 0.05 * step01(low + 0.18, low - 0.06, y) - 0.02 * step01(top - 0.12, top + 0.03, y);
  const n = Math.max(2, Math.round((c - a) / 0.95));
  const joints = Array.from({ length: n - 1 }, (_, i) => c - ((c - a) * (i + 1)) / n);
  // Pushed latches, one per flap.
  for (let i = 0; i < n; i++) {
    const x = c - ((c - a) * (i + 0.5)) / n;
    fit.solid.finish(F.Black).with([x, top - 0.13, half - 0.014], () => {
      fit.solid.box(0.11, 0.036, 0.01, 0.004);
      fit.solid.with([0, 0, 0.004], () => fit.solid.box(0.07, 0.018, 0.01, 0.003));
    });
    marker(fit, [x, low + 0.26, half - 0.012], "z", 0.08, 0.03);
  }
  return sheet(z, [[a, low, 0.05], [a, top, 0.07], [c, top, 0.05], [c, low, 0.05]], 0.05, fine, joints);
}

// The open side of a rigid truck: two rails that keep a cyclist out.
export function sideGuard(b: BodyInput, h: HeavyInput, fit: Fittings, front: number): void {
  const { plan: p } = h;
  const rear = Math.max(...h.wheels.filter((w) => !w.front).map((w) => w.x));
  const a = rear + p.r + 0.2;
  const c = front;
  if (c - a < 0.5) return;
  const z = b.width / 2 - 0.045;
  const { solid } = fit;
  solid.finish(F.Alu);
  for (const y of [0.52, 0.83]) {
    solid.with([(a + c) / 2, y, z], () => solid.box(c - a, 0.1, 0.026, 0.008));
    solid.finish(F.Black);
    for (const x of [a, c]) solid.with([x, y, z], () => solid.box(0.016, 0.104, 0.032, 0.006));
    solid.finish(F.Alu);
  }
  const n = Math.max(2, Math.round((c - a) / 1.1));
  for (let i = 0; i < n; i++) {
    const x = a + 0.14 + ((c - a - 0.28) * i) / (n - 1);
    const top = h.cargo ? h.cargo[2] + 0.02 : p.frameTop;
    solid.finish(F.Steel).with([x, (0.46 + top) / 2, z - 0.034], () => solid.box(0.05, top - 0.46, 0.04, 0.006));
    solid.finish(F.Alu);
    for (const y of [0.52, 0.83]) solid.with([x, y, z + 0.013], () => solid.bolt(0.009, "z"));
  }
}

// The fins behind a high cab.
export function fins(z: (y: number) => number, back: number, low: number, top: number, fine: Fine): BodyPanel[] {
  const w = 0.44;
  return sheet((x, y) => z(y) - 0.16 * ((back - x) / w) ** 2 * 0.35, [[back - w * 0.86, low, 0.06], [back - w, low + 0.5, 0.5], [back - w, top - 0.32, 0.4], [back - w * 0.72, top, 0.12], [back - 0.02, top, 0.03], [back - 0.02, low, 0.03]], 0.05, fine, []);
}

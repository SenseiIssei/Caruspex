// Bodywork that hangs on a vehicle besides its closed body: the bed of a
// pickup, the tank, seat covers and fairings of a motorcycle. Drawn like the
// body itself, as clear lacquer with fine joints (sheet.ts); what sits in or
// on it (hooks, lamp housings, brackets) is solid like every other part.
// Own work from general knowledge of how such parts are built; no drawing,
// scan or model of a maker went into it.
import type { CarLayout, Part, Vec3 } from "../layout";
import { distanceTo, outline, smax, step01, stroke } from "../body/curves";
import { bodyInput } from "../body/input";
import type { Field, Skin } from "../body/mesh";
import { carSurface, type CarSurface } from "../body/surface";
import { marksOf, screenOf, type MotoMarks } from "../moto";
import { F, circle, type Kit, type P2 } from "./kit";
import { bowl, lampEyes, seatLine } from "./moto";
import { HOLE, S, Sheet, carve, crease, skinOf, type Piece } from "./sheet";

// The lacquered panels of a part in the coordinates of the vehicle, null for
// a part without any.
export function bodywork(part: Part, layout: CarLayout, quality: number): Sheet | null {
  const s = new Sheet(quality);
  if (layout.vehicle === "car" && !layout.heavy && layout.hull.profile.bed) return bedSheet(s, part, layout) ? s : null;
  if (layout.vehicle === "moto") return motoSheet(s, part, marksOf(layout)) && s.triangles ? s : null;
  return null;
}

// The solid pieces of such a part, round its centre like all others.
export function buildBodywork(k: Kit, part: Part, layout: CarLayout): boolean {
  if (part.material !== "shell" && part.material !== "screen") return false;
  let known = false;
  const [x, y, z] = part.center;
  k.with([-x, -y, -z], () => {
    if (layout.vehicle === "car" && !layout.heavy && layout.hull.profile.bed) known = bedSolid(k, part, layout);
    if (layout.vehicle === "moto") {
      motoSolid(k, part, marksOf(layout));
      known = k.triangles > 0;
    }
  });
  return known;
}

// --- Pickup bed ------------------------------------------------------------------------

const J = 0.0022;

interface Bed {
  s: CarSurface;
  half: number;
  front: number;
  back: number;
  floor: number;
  rim: number;
  // The inner face of the side walls.
  inner: number;
  // Half the width of the outside at a point of the side view.
  side: (x: number, y: number) => number;
  // Lower edges of the tailgate and of the sides behind the wheel.
  gate: number;
  // Middle of the bumper.
  bumper: number;
  lamp: { y: number; low: number; high: number; z: number };
}

function bedOf(layout: CarLayout): Bed {
  const s = carSurface(bodyInput(layout));
  const { hull, rearAxle: wx, frontAxle } = layout;
  const { floor, rim } = hull.profile.bed!;
  const half = hull.width / 2;
  const wall = layout.parts.find((p) => p.id === "bed-side-1")!;
  const front = wall.center[0] + wall.size[0] / 2;
  const back = hull.rear;
  const R = layout.wheels[0]!.radius;
  // The profile of the doors, carried on along the bed: how far the side
  // stands back below and above the light line.
  const mid = (frontAxle + wx) / 2 + 0.1;
  const N = 48;
  const [ml, mb] = [s.light(mid), s.belt(mid)];
  const out = s.side(mid, ml);
  const below = Array.from({ length: N + 1 }, (_, i) => out - s.side(mid, s.sill + ((ml - s.sill) * (i / N) * 1.2 - 0.1 * (ml - s.sill))));
  const above = Array.from({ length: N + 1 }, (_, i) => out - s.side(mid, ml + (mb - ml) * 0.98 * (i / N)));
  const read = (list: number[], t: number) => {
    const q = Math.min(N - 1e-6, Math.max(0, t * N));
    const i = Math.floor(q);
    return list[i]! + (list[i + 1]! - list[i]!) * (q - i);
  };
  const plan = stroke([[back - 0.2, half - 0.075], [back + 0.3, half - 0.03], [wx, half - 0.012], [front - 0.05, half - 0.026], [front + 0.2, half - 0.05]], 0.3);
  const side = (x: number, y: number) => {
    const l = s.light(x);
    const inset = y < l ? read(below, ((y - s.sill) / (l - s.sill) + 0.1) / 1.2) : read(above, (y - l) / Math.max(0.05, rim - l));
    const d = Math.hypot(x - wx, Math.max(0, y - R)) - s.arch;
    const lip = d < 0 ? 1 : d < 0.036 ? 1 - 0.14 * (d / 0.036) : 0.86 * Math.exp(-(((d - 0.036) / 0.055) ** 2));
    return plan(x) - inset + lip * Math.min(0.024, inset + 0.012) * step01(s.sill - 0.1, s.sill + 0.12, y);
  };
  const lampY = (rim + floor) / 2 + 0.05;
  return {
    s, half, front, back, floor, rim, side,
    inner: Math.abs(wall.center[2]) - wall.size[2] / 2,
    gate: floor - 0.06,
    bumper: Math.max(s.sill + 0.24, floor - 0.2),
    lamp: { y: lampY, low: lampY - 0.156, high: Math.min(rim - 0.02, lampY + 0.156), z: half - 0.115 },
  };
}

const beds = new WeakMap<CarLayout, { bed: Bed; skin: Skin }>();
const GATE = 1;
const LAMP = 2;

// The outside of the bed as one skin, cut into the sides with their corner
// posts, the tailgate and the lamps.
function bedSkin(layout: CarLayout, quality: number): { bed: Bed; skin: Skin } {
  const old = beds.get(layout);
  if (old) return old;
  const bed = bedOf(layout);
  const { s, half, front, back, floor, rim, side, gate, bumper, lamp } = bed;
  const wx = layout.rearAxle;
  const R = layout.wheels[0]!.radius;
  const gateZ = half - 0.186;
  // A broad field pressed into the tailgate, a lip along its top.
  const field = distanceTo(outline([[-gateZ + 0.07, gate + 0.07], [gateZ - 0.07, gate + 0.07], [gateZ - 0.05, rim - 0.13], [-gateZ + 0.05, rim - 0.13]], 0.035));
  const tail = (y: number, z: number) => back - 0.005 + 0.012 * z * z - 0.009 * Math.exp(-(((y - rim + 0.02) / 0.035) ** 2)) + 0.009 * step01(0.012, -0.012, field(z, y));
  const skin = skinOf((x, y, z) => {
    let d = smax(z - side(x, y), y - rim, 0.016);
    d = smax(d, tail(y, z) - x, 0.05);
    d = smax(d, x - front, 0.024);
    return smax(d, s.sill - 0.05 - y, 0.02);
  }, [back - 0.06, s.sill - 0.1, 0], [front + 0.05, rim + 0.05, half + 0.06], (quality < 0.7 ? 0.046 : 0.0305) * Math.max(1, (front - back) / 1.6));
  crease(skin, 0, (x, y, z) => Math.max(y - s.light(x), half - 0.25 - z, back + 0.09 - x));
  // Below the sides, over the wheel, the open top, under the headboard.
  const low = stroke([[back, bumper - 0.045], [wx - s.arch - 0.12, bumper - 0.075], [wx, s.sill + 0.01], [wx + 0.3, s.sill + 0.01]], 0.08);
  carve(skin, [0, 50], HOLE, (x, y) => y - low(x));
  carve(skin, [0, 50], HOLE, (x, y, z) => Math.max(y > R ? Math.hypot(x - wx, y - R) - s.arch : Math.abs(x - wx) - s.arch, 0.35 - z));
  carve(skin, 0, HOLE, (_x, y) => rim - 0.012 - y);
  carve(skin, 0, HOLE, (x, y, z) => Math.max(y - floor + 0.07, z - half + 0.1, front - 0.06 - x));
  // The rear face under the tailgate is open; the bumper stands before it.
  carve(skin, 0, HOLE, (x, y, z) => Math.max(y - gate + 0.004, z - gateZ, x - back - 0.12));
  const lens = distanceTo(outline([[lamp.z - 0.062, lamp.low], [lamp.z + 0.3, lamp.low], [lamp.z + 0.3, lamp.high], [lamp.z - 0.062, lamp.high]], 0.022));
  carve(skin, 0, LAMP, (x, y, z) => Math.max(lens(z, y), x - back - 0.085 - 0.03 * step01(lamp.low, lamp.high, y)), 0.0016);
  carve(skin, 0, GATE, (x, _y, z) => Math.max(z - gateZ, x - back - 0.12), J);
  const made = { bed, skin };
  beds.set(layout, made);
  return made;
}

function bedSheet(k: Sheet, part: Part, layout: CarLayout): boolean {
  const id = part.id;
  if (id === "tailgate") tailgate(k, layout);
  else if (id.startsWith("bed-side-")) bedSide(k, layout, part.center[2] < 0 ? -1 : 1);
  else if (id.startsWith("bed-tub-")) bedTub(k, layout, part);
  else if (id === "bed-floor") bedFloor(k, layout);
  else if (id === "bed-bumper") bedBumper(k, layout);
  else return false;
  return true;
}

const range = (n: number, from: number, to: number) => Array.from({ length: n + 1 }, (_, i) => from + ((to - from) * i) / n);

// A strip along the top of a wall: its section [share of the width, height].
const RAIL: P2[] = [[0, -0.014], [-0.012, 0.004], [0.06, 0.012], [0.3, 0.0145], [0.7, 0.0145], [0.94, 0.012], [1.012, 0.004], [1, -0.014]];

function bedSide(k: Sheet, layout: CarLayout, sign: number): void {
  const { bed, skin } = bedSkin(layout, k.quality);
  const { front, back, floor, rim, inner, side } = bed;
  const own = new Sheet(k.quality);
  own.skin(skin, [[[0, 50], S.Paint, 0.014], [LAMP, S.Tail, 0.012]], false);
  // The inner wall with its pressed fields.
  const from = back + 0.062;
  const to = front - 0.045;
  const n = Math.max(2, Math.round((to - from) / 0.42));
  const pitch = (to - from) / n;
  const [y0, y1] = [floor + 0.045, rim - 0.05];
  const fields = Array.from({ length: n }, (_, i) => outline([[from + pitch * i + 0.035, y0], [from + pitch * (i + 1) - 0.035, y0], [from + pitch * (i + 1) - 0.035, y1], [from + pitch * i + 0.035, y1]], 0.03));
  const depth = fields.map((f) => distanceTo(f));
  const press = (x: number, y: number) => 0.014 * step01(0.007, -0.007, Math.min(...depth.map((d) => d(x, y))));
  const xs = range(k.quality < 0.7 ? 24 : 60, from, to);
  const ys = range(k.quality < 0.7 ? 7 : 12, floor - 0.02, rim);
  own.loft(xs.map((x) => ys.map((y): Vec3 => [x, y, inner + press(x, y)])), S.Paint, { out: () => [0, 0, -1] });
  for (const f of fields) own.line(f.map(([x, y]): Vec3 => [x, y, inner + 0.006]), true, true);
  own.line([[from, rim - 0.012, inner], [to, rim - 0.012, inner]]);
  // The rail over both walls, its covers for the stake pockets.
  const line = range(24, back + 0.004, front - 0.004);
  const across = (x: number, t: number, h: number): Vec3 => [x, rim + h, inner + 0.004 + (side(x, rim - 0.015) - 0.006 - inner) * t];
  own.loft(line.map((x) => RAIL.map(([t, h]) => across(x, t, h))), S.Trim, { closed: true, caps: true });
  for (const s of [1, -1]) own.line(line.map((x): Vec3 => {
    const [px, py, pz] = across(x, s > 0 ? 1 : 0, -0.0135);
    return [px, py, pz + s * 0.0025];
  }));
  for (const u of [0.12, 0.5, 0.88]) {
    const x = from + (to - from) * u;
    const pocket = outline([[x - 0.038, 0.3], [x + 0.038, 0.3], [x + 0.038, 0.7], [x - 0.038, 0.7]], 0.008);
    own.line(pocket.map(([px, t]) => across(px, t, 0.0152)), true);
  }
  // Behind the lamp and at the front the two walls are joined.
  for (const x of [back + 0.05, front - 0.03]) {
    own.loft([floor - 0.02, rim - 0.012].map((y): Vec3[] => [[x, y, inner], [x, y, side(x, y) - 0.03]]), S.Paint, { out: () => [x > back + 0.3 ? 1 : -1, 0, 0] });
  }
  k.take(own, sign < 0);
}

// The wheel box over the tyre, inside the bed.
function bedTub(k: Sheet, layout: CarLayout, part: Part): void {
  const { bed } = bedSkin(layout, k.quality);
  const { floor, inner, front } = bed;
  const [cx] = part.center;
  const [L, H] = part.size;
  const z0 = Math.abs(part.center[2]) - part.size[2] / 2;
  const own = new Sheet(k.quality);
  const skin = skinOf((x, y, z) => {
    const a = Math.abs(x - cx);
    return smax(smax(a - L / 2 + 0.16 * Math.max(0, y - floor), y - floor - H, 0.05), z0 + 0.1 * Math.max(0, y - floor) - z, 0.045);
  }, [cx - L / 2 - 0.05, floor - 0.08, 0], [cx + L / 2 + 0.05, floor + H + 0.05, inner + 0.12], k.quality < 0.7 ? 0.048 : 0.034);
  carve(skin, 0, HOLE, (_x, y) => y - floor - 0.004);
  carve(skin, 0, HOLE, (_x, _y, z) => inner - 0.002 - z);
  carve(skin, 0, HOLE, (x) => front - 0.046 - x);
  own.skin(skin, [[0, S.Paint, 0]], false);
  k.take(own, part.center[2] < 0);
}

// Ribs along the bed, pressed upwards.
function bedFloor(k: Sheet, layout: CarLayout): void {
  const { bed } = bedSkin(layout, k.quality);
  const { front, back, floor, rim, inner } = bed;
  const [from, to] = [back + 0.06, front - 0.045];
  const n = Math.max(7, Math.round((inner * 2) / 0.135));
  const pitch = (inner * 2) / n;
  const section: P2[] = [[-inner, -0.012]];
  const rib: P2[] = [[-0.38, -0.012], [-0.345, -0.0105], [-0.285, -0.0015], [-0.25, 0], [0.25, 0], [0.285, -0.0015], [0.345, -0.0105], [0.38, -0.012]];
  for (let i = 0; i < n; i++) for (const [t, h] of rib) section.push([-inner + pitch * (i + 0.5 + t), h]);
  section.push([inner, -0.012]);
  k.loft([from, from + 0.03, from + 0.05, to - 0.05, to - 0.03, to].map((x, i) => section.map(([z, h]): Vec3 => [x, floor + (i === 0 || i === 1 || i === 4 || i === 5 ? -0.012 : h), z])), S.Paint, { out: () => [0, 1, 0] });
  for (let i = 0; i < n; i++) for (const t of [-0.32, 0.32]) {
    const z = -inner + pitch * (i + 0.5 + t);
    k.line([[from + 0.045, floor - 0.005, z], [to - 0.045, floor - 0.005, z]], false, true);
  }
  // The headboard: its inner face with lying ribs, joined to the outer one.
  const x = front - 0.045;
  const high = rim - floor;
  const lying = [0.24, 0.5, 0.76];
  const push = (y: number) => 0.012 * Math.max(...lying.map((t) => step01(0.032, 0.02, Math.abs(y - floor - high * t))));
  const ys = [...new Set([floor - 0.02, rim - 0.01, ...lying.flatMap((t) => [-0.034, -0.03, -0.024, -0.02, 0.02, 0.024, 0.03, 0.034].map((d) => floor + high * t + d))])].filter((y) => y >= floor - 0.02 && y <= rim - 0.01).sort((a, b) => a - b);
  k.loft(ys.map((y) => range(2, -inner, inner).map((z): Vec3 => [x - push(y), y, z])), S.Paint, { out: () => [-1, 0, 0] });
  for (const t of lying) for (const d of [-0.026, 0.026]) k.line([[x - 0.006, floor + high * t + d, -inner + 0.01], [x - 0.006, floor + high * t + d, inner - 0.01]], false, true);
  k.loft([-inner, inner].map((z) => RAIL.map(([t, h]): Vec3 => [x - 0.006 + 0.052 * t, rim + h, z])), S.Trim, { closed: true, caps: true });
  k.line([[x - 0.006, rim - 0.01, -inner], [x - 0.006, rim - 0.01, inner]]);
}

function tailgate(k: Sheet, layout: CarLayout): void {
  const { bed, skin } = bedSkin(layout, k.quality);
  const { back, rim, half, gate } = bed;
  k.skin(skin, [[GATE, S.Paint, 0.014]]);
  const w = half - 0.186 - J;
  // The inner face: a frame round a broad field with standing ribs.
  const x = back + 0.052;
  const [y0, y1] = [gate + 0.008, rim - 0.012];
  const field = distanceTo(outline([[-w + 0.09, y0 + 0.07], [w - 0.09, y0 + 0.07], [w - 0.09, y1 - 0.055], [-w + 0.09, y1 - 0.055]], 0.03));
  const ribs = Math.max(3, Math.round(w / 0.16));
  const rib = (z: number) => Math.min(...range(ribs, -w + 0.09, w - 0.09).slice(1, -1).map((q) => Math.abs(z - q)));
  const press = (z: number, y: number) => 0.013 * step01(0.008, -0.008, field(z, y)) * (1 - 0.8 * step01(0.032, 0.018, rib(z)));
  k.loft(range(k.quality < 0.7 ? 7 : 13, y0, y1).map((y) => range(k.quality < 0.7 ? 30 : 76, -w, w).map((z): Vec3 => [x - press(z, y), y, z])), S.Paint, { out: () => [1, 0, 0] });
  k.line(outline([[-w + 0.09, y0 + 0.07], [w - 0.09, y0 + 0.07], [w - 0.09, y1 - 0.055], [-w + 0.09, y1 - 0.055]], 0.03).map(([z, y]): Vec3 => [x - 0.003, y, z]), true, true);
  k.line([[x, y0, -w], [x, y1, -w], [x, y1, w], [x, y0, w]], true);
  for (const y of [y0]) k.loft([-w, w].map((z): Vec3[] => [[back + 0.006, y, z], [x, y, z]]), S.Paint, { out: () => [0, -1, 0] });
  for (const z of [-w, w]) k.loft([y0, y1].map((y): Vec3[] => [[back + 0.012, y, z], [x, y, z]]), S.Paint, { out: () => [0, 0, Math.sign(z)] });
  k.loft(range(12, -w, w).map((z) => RAIL.map(([t, h]): Vec3 => [back - 0.008 + 0.012 * z * z + (x - back + 0.01 - 0.012 * z * z) * t, rim + h * 0.8, z])), S.Trim, { closed: true, caps: true });
  k.line(range(12, -w, w).map((z): Vec3 => [back - 0.0125 + 0.012 * z * z, rim - 0.011, z]));
  // The handle in its recess.
  k.kit((q) => q.with([back - 0.004, rim - 0.082, 0], () => {
    const plate = (a: number, b: number, r: number): P2[] => outline([[-a, -b], [a, -b], [a, b], [-a, b]], r);
    q.finish(S.Dark as never).with([-0.004, 0, 0], () => q.plate(plate(0.105, 0.034, 0.014), 0.008, "x", 0.002));
    q.finish(S.Trim as never).with([-0.012, 0.007, 0], () => q.box(0.014, 0.03, 0.17, 0.006));
  }));
  k.line(outline([[-0.105, rim - 0.116], [0.105, rim - 0.116], [0.105, rim - 0.048], [-0.105, rim - 0.048]], 0.014).map(([z, y]): Vec3 => [back - 0.0135, y, z]), true);
}

// The step bumper: a beam with a tread on top, a dip for the number plate.
function bedBumper(k: Sheet, layout: CarLayout): void {
  const { bed } = bedSkin(layout, k.quality);
  const { back, half, bumper: by } = bed;
  const w = half - 0.05;
  const dip = distanceTo(outline([[-0.2, by - 0.2], [0.2, by - 0.2], [0.3, by + 0.045], [-0.3, by + 0.045]], 0.02));
  const dipped = (z: number, y: number) => step01(0.012, -0.012, dip(z, y));
  const skin = skinOf((x, y, z) => {
    const out = back - 0.066 + 0.03 * z * z + 0.05 * step01(w - 0.25, w + 0.05, z) - 0.006 * Math.cos((y - by) * 14) + 0.034 * dipped(z, y);
    let d = smax(out - x, Math.abs(y - by + 0.005) - 0.093, 0.028);
    d = smax(d, z - w, 0.05);
    return smax(d, x - back - 0.09 - 0.13 * step01(w - 0.17, w - 0.13, z), 0.02);
  }, [back - 0.12, by - 0.14, 0], [back + 0.28, by + 0.13, half + 0.03], k.quality < 0.7 ? 0.042 : 0.027);
  // The treads: one across the middle, one at each corner.
  const tread = (z0: number, z1: number) => distanceTo(outline([[back - 0.035, z0], [back + 0.055, z0], [back + 0.055, z1], [back - 0.035, z1]], 0.012));
  const [middle, corner] = [tread(-0.33, 0.33), tread(w - 0.3, w - 0.07)];
  carve(skin, 0, 1, (x, y, z) => Math.max(Math.min(middle(x, z), corner(x, z)), by + 0.06 - y), 0.001);
  carve(skin, 0, HOLE, (x, _y, z) => Math.max(back + 0.075 + 0.13 * step01(w - 0.17, w - 0.13, z) - x, 0));
  k.skin(skin, [[0, S.Paint, 0.012], [1, S.Trim, 0.004]]);
  for (const [z0, z1] of [[-0.31, 0.31], [w - 0.28, w - 0.09], [-w + 0.09, -w + 0.28]] as const) {
    for (const x of [-0.018, 0.002, 0.022, 0.042]) k.line([[back + x, by + 0.0905, z0], [back + x, by + 0.0905, z1]], false, true);
  }
}

function bedSolid(k: Kit, part: Part, layout: CarLayout): boolean {
  const { bed } = bedSkin(layout, k.quality);
  const { front, back, floor, rim, inner, half, side, lamp, gate, bumper: by } = bed;
  const sign = part.center[2] < 0 ? -1 : 1;
  const id = part.id;
  if (id === "bed-floor") {
    // Cross members under the floor, on rubber blocks over the frame.
    const n = Math.max(4, Math.round((front - back) / 0.38));
    for (let i = 0; i < n; i++) {
      const x = back + 0.12 + ((front - back - 0.24) * i) / (n - 1);
      // Over the axle they end at the wheel tubs.
      const near = Math.abs(x - layout.rearAxle) < layout.wheels[0]!.radius + 0.12;
      const w = 2 * (near ? inner - 0.2 : inner - 0.01);
      k.finish(F.Black).with([x, floor - 0.034, 0], () => {
        k.box(0.044, 0.034, w, 0.005);
        for (const s of [1, -1]) k.with([s * 0.032, 0.013, 0], () => k.box(0.022, 0.004, w, 0.001));
      });
      if (i % 2 === 0) for (const z of [0.43, -0.43]) k.with([x, floor - 0.075, z], () => {
        k.finish(F.Rubber).cyl(0.034, 0.045, "y");
        k.finish(F.Steel).with([0, -0.023, 0], () => k.cyl(0.04, 0.005, "y"));
      });
    }
    return true;
  }
  if (id.startsWith("bed-side-")) {
    k.with([0, 0, 0], () => {
      // The housing of the lamp: a dark bowl, the clear and amber chambers
      // between their bars.
      const h = lamp.high - lamp.low;
      const y = (lamp.high + lamp.low) / 2;
      k.finish(F.Black).with([back + 0.036, y, lamp.z], () => k.box(0.022, h - 0.012, 0.108, 0.006));
      for (const [t, f] of [[0.18, F.Light], [0.38, F.Orange]] as const) k.with([back + 0.0005, lamp.low + h * t, lamp.z], () => k.finish(f).box(0.004, h * 0.15, 0.088, 0.0015));
      for (const t of [0.08, 0.28, 0.48, 0.72]) k.finish(F.Black).with([back + 0.0002, lamp.low + h * t, lamp.z], () => k.box(0.005, 0.007, 0.102, 0.001));
      // Hooks for lashing on the inner wall, the stay of the tailgate.
      for (const u of [0.14, 0.86]) k.with([back + 0.06 + (front - back - 0.1) * u, floor + (rim - floor) * 0.7, inner], () => {
        k.finish(F.Black).with([0, 0.018, -0.002], () => k.box(0.036, 0.022, 0.008, 0.003));
        k.finish(F.Steel).torus(0.02, 0.0042, "z");
        for (const x of [0.011, -0.011]) k.with([x, 0.018, -0.006], () => k.bolt(0.0036, "z"));
      });
      k.finish(F.Steel).tube([[back + 0.05, rim - 0.05, inner - 0.02], [back + 0.075, gate + 0.13, inner - 0.014], [back + 0.13, rim - 0.075, inner - 0.006]], 0.0035, 0.02);
      k.with([back + 0.13, rim - 0.075, inner - 0.004], () => k.bolt(0.008, "z"));
      // The mudflap behind the wheel.
      const R = layout.wheels[0]!.radius;
      const x = layout.rearAxle - R - 0.07;
      const z = side(x, by) - 0.15;
      if (x > back + 0.12) k.finish(F.Rubber).with([x, by - 0.17, z], () => k.box(0.008, 0.26, 0.22, 0.003), [0, 0, -0.06]);
    }, [0, 0, 0], [1, 1, sign]);
    return true;
  }
  if (id === "tailgate") {
    k.finish(F.Steel);
    for (const s of [1, -1]) k.with([back + 0.028, gate + 0.018, s * (half - 0.186)], () => k.cyl(0.011, 0.03, "z"));
    // The latch bars at the upper corners.
    for (const s of [1, -1]) k.with([back + 0.03, rim - 0.06, s * (half - 0.187)], () => k.cyl(0.007, 0.024, "z"));
    return true;
  }
  if (id === "bed-bumper") {
    // The number plate in its dip under two lamps, the hitch below.
    const x = back - 0.042;
    k.finish(F.Black).with([x, by - 0.022, 0], () => k.box(0.006, 0.116, 0.36, 0.002));
    k.finish(F.Light).with([x - 0.003, by - 0.022, 0], () => k.box(0.003, 0.106, 0.35, 0.001));
    for (const z of [0.1, -0.1]) k.finish(F.Black).with([x - 0.006, by + 0.044, z], () => k.box(0.022, 0.012, 0.05, 0.003));
    k.finish(F.Iron).with([back + 0.11, by - 0.135, 0], () => k.box(0.26, 0.07, 0.07, 0.006));
    k.finish(F.Black).with([back - 0.022, by - 0.135, 0], () => k.plate(outline([[-0.034, -0.034], [0.034, -0.034], [0.034, 0.034], [-0.034, 0.034]], 0.005), 0.012, "x", 0.001, [outline([[-0.025, -0.025], [0.025, -0.025], [0.025, 0.025], [-0.025, 0.025]], 0.003)]));
    k.finish(F.Iron).with([back + 0.1, by - 0.115, 0], () => k.box(0.06, 0.06, 0.92, 0.008));
    // Brackets to the frame.
    for (const s of [1, -1]) k.with([0, 0, s * 0.43], () => {
      k.finish(F.Iron).plate([[back + 0.03, by + 0.05], [back + 0.12, by + 0.05], [back + 0.34, by - 0.1], [back + 0.34, by - 0.2], [back + 0.2, by - 0.2], [back + 0.03, by - 0.06]], 0.012, "z", 0.002);
      for (const x of [0.24, 0.31]) k.with([back + x, by - 0.16, s * 0.007], () => k.finish(F.Steel).bolt(0.009, "z"), s < 0 ? [0, Math.PI, 0] : [0, 0, 0]);
    });
    return true;
  }
  return false;
}

// --- Motorcycle ------------------------------------------------------------------------

const cellOf = (k: Sheet, fine = 0.0105) => (k.quality < 0.7 ? fine * 1.7 : fine);
const JM = 0.0016;

// A long body round the middle of the bike: at every x its upper and lower
// edge and half its width; power: how square it is across.
interface Pod {
  x0: number;
  x1: number;
  top: (x: number) => number;
  bottom: (x: number) => number;
  half: (x: number) => number;
  power?: number;
  ends?: number;
}

function podField(p: Pod): Field {
  const e = p.power ?? 2.6;
  const r = p.ends ?? 0.03;
  return (x, y, z) => {
    const q = Math.min(p.x1 + 0.03, Math.max(p.x0 - 0.03, x));
    const [t, b, w] = [p.top(q), p.bottom(q), Math.max(0.004, p.half(q))];
    const a = Math.max(0.004, (t - b) / 2);
    const s = (Math.abs((y - (t + b) / 2) / a) ** e + Math.abs(z / w) ** e) ** (1 / e);
    return smax(smax((s - 1) * Math.min(a, w), x - p.x1, r), p.x0 - x, r);
  };
}

// A panel on both flanks: an outline seen from the side, and how far out it
// stands there.
function wing(k: Sheet, points: ([number, number] | [number, number, number])[], radius: number, z: (x: number, y: number) => number, o: { surface?: number; flange?: number; cut?: (skin: Skin) => Piece[]; cell?: number } = {}): void {
  const edge = outline(points, radius);
  const inside = distanceTo(edge);
  const xs = edge.map((p) => p[0]);
  const ys = edge.map((p) => p[1]);
  const zs = edge.map(([x, y]) => z(x, y));
  const [x0, x1, y0, y1] = [Math.min(...xs) - 0.02, Math.max(...xs) + 0.02, Math.min(...ys) - 0.02, Math.max(...ys) + 0.02];
  const skin = skinOf((x, y, q) => q - z(x, y), [x0, y0, Math.max(0, Math.min(...zs) - 0.06)], [x1, y1, Math.max(...zs) + 0.08], o.cell ?? cellOf(k));
  const more = o.cut?.(skin) ?? [];
  carve(skin, [0, ...more.flatMap((p) => p[0])], HOLE, (x, y) => -inside(x, y));
  k.skin(skin, [[0, o.surface ?? S.Paint, o.flange ?? 0.012], ...more]);
}

// A mudguard over a tyre, from one angle to the other (0 ahead, a quarter
// turn up); gap over the tread, half its width, how far down its flanks go.
function guard(k: Sheet, axle: Vec3, R: number, from: number, to: number, half: number, gap: number, flank: (a: number) => number, surface = S.Paint, ends = 0.1): Skin {
  const mid = R * 0.846;
  const a = R + gap - mid;
  const form: Field = (x, y, z) => {
    const r = Math.hypot(x - axle[0], y - axle[1]);
    const u = r - mid;
    return u > 0 ? (((u / a) ** 2.3 + (z / half) ** 2.3) ** (1 / 2.3) - 1) * Math.min(a, half) : z - half;
  };
  const B = R + gap + 0.02;
  const skin = skinOf(form, [axle[0] - B, axle[1] - B, 0], [axle[0] + B, axle[1] + B, half + 0.02], cellOf(k));
  const angle = (x: number, y: number) => {
    const t = Math.atan2(y - axle[1], x - axle[0]);
    return t < -Math.PI / 2 ? t + 2 * Math.PI : t;
  };
  // Both ends come to a rounded point.
  carve(skin, 0, HOLE, (x, y, z) => {
    const r = Math.hypot(x - axle[0], y - axle[1]);
    const t = angle(x, y);
    const point = ends * (z / half) ** 2;
    return Math.min((t - from - point) * r, (to - point - t) * r);
  });
  carve(skin, 0, HOLE, (x, y) => Math.hypot(x - axle[0], y - axle[1]) - (R - flank(angle(x, y))));
  k.skin(skin, [[0, surface, 0.006]]);
  return skin;
}

function motoSheet(k: Sheet, part: Part, m: MotoMarks): boolean {
  switch (part.id) {
    case "tank-cover": tankCover(k, m); break;
    case "tank-shrouds": shrouds(k, m); break;
    case "side-covers": sideCovers(k, m); break;
    case "tail": m.style === "cruiser" ? rearGuard(k, m) : tail(k, m); break;
    case "rear-hugger": hugger(k, m); break;
    case "front-fender": frontGuard(k, m); break;
    case "fairing": nose(k, m); break;
    case "fairing-lower": m.style === "sport" ? belly(k, m) : touringSides(k, m); break;
    case "windscreen": windscreen(k, m); break;
    case "leg-shield": legShield(k, m); break;
    case "floor": footboard(k, part, m); break;
    case "rear-body": rearBody(k, m); break;
    case "handlebar-cover": barCover(k, m); break;
    case "headlight": lampGlass(k, m); break;
    default:
      if (!part.id.startsWith("case-")) return false;
      luggage(k, part);
  }
  return true;
}

// --- Tank

function tankPod(m: MotoMarks): Pod {
  const [L, H, W] = m.st.tank;
  const [a, b] = [m.tankFront + 0.015, m.tankRear];
  const s = m.seat;
  const at = (t: number) => a - L * t;
  if (m.style === "cruiser") {
    return {
      x0: b, x1: a, ends: 0.05, power: 2.2,
      top: stroke([[b, s + 0.045], [at(0.6), s + 0.15], [at(0.3), s + 0.195], [a, s + 0.15]], 0.16),
      bottom: stroke([[b, s + 0.02], [at(0.5), s - 0.02], [a, s + 0.02]], 0.16),
      half: stroke([[b, 0.02], [at(0.7), 0.105], [at(0.3), W / 2 + 0.005], [a, 0.085]], 0.17),
    };
  }
  const peak = m.style === "enduro" ? 0.225 : m.style === "sport" ? 0.205 : 0.215;
  return {
    x0: b, x1: a, ends: 0.045, power: 2.7,
    top: stroke([[b, s + 0.03], [at(0.72), s + peak - 0.045], [at(0.34), s + peak], [a, s + (m.style === "sport" ? 0.1 : 0.135)]], 0.15),
    bottom: stroke([[b, s - 0.075], [at(0.55), s - 0.08], [at(0.2), s - 0.03], [a, s - (H - 0.24)]], 0.12),
    half: stroke([[b, 0.074], [at(0.72), 0.098], [at(0.42), W / 2 + 0.008], [at(0.18), W / 2 - 0.012], [a, 0.092]], 0.12),
  };
}

function tankCover(k: Sheet, m: MotoMarks): void {
  const p = tankPod(m);
  const base = podField(p);
  const L = p.x1 - p.x0;
  const cruiser = m.style === "cruiser";
  const s = m.seat;
  // The knees rest in a hollow at the back of both flanks.
  const knee = distanceTo(outline([[p.x0 + 0.02, s - 0.03], [p.x0 + L * 0.42, s - 0.02], [p.x0 + L * 0.56, s + 0.075], [p.x0 + L * 0.3, s + 0.125], [p.x0 + 0.03, s + 0.04]], 0.05));
  const skin = skinOf((x, y, z) => base(x, y, z) + (cruiser ? 0 : 0.011 * step01(0.022, -0.03, knee(x, y)) * step01(0.03, 0.06, z)), [p.x0 - 0.02, s - 0.12, 0], [p.x1 + 0.02, s + 0.27, m.st.tank[2] / 2 + 0.03], cellOf(k));
  // Room for frame and air box below.
  carve(skin, 0, HOLE, (x, y, z) => Math.max(y - p.bottom(x) - 0.02, z - p.half(x) + 0.03));
  const cap: P2 = [p.x0 + L * (cruiser ? 0.52 : 0.62), 0];
  carve(skin, 0, HOLE, (x, y, z) => Math.max(Math.hypot(x - cap[0], z) - 0.041, s + 0.06 - y));
  const pieces: Piece[] = [[[0, 50], S.Paint, 0.012]];
  if (cruiser) {
    // The console along the ridge with the clock's place.
    const ridge = distanceTo(outline([[p.x0 + 0.06, -0.024], [p.x1 - 0.05, -0.042], [p.x1 - 0.05, 0.042], [p.x0 + 0.06, 0.024]], 0.022));
    carve(skin, 0, 1, (x, y, z) => Math.max(ridge(x, z), s + 0.09 - y), JM);
    pieces.push([1, S.Trim, 0.008]);
  } else {
    carve(skin, 0, 1, (x, y, z) => Math.max(knee(x, y) + 0.012, 0.035 - z), JM);
    pieces.push([1, S.Trim, 0.006]);
    // The middle piece between both flanks, and a line pressed along them.
    const seam = stroke([[p.x0, 0.036], [p.x0 + L * 0.5, 0.06], [p.x1, 0.044]], 0.1);
    carve(skin, 0, 2, (x, y, z) => Math.max(z - seam(x), s + 0.02 - y), JM);
    pieces.push([2, S.Paint, 0.01]);
    const line = stroke([[p.x0, s + 0.05], [p.x0 + L * 0.5, s + 0.13], [p.x1, s + 0.075]], 0.12);
    crease(skin, 0, (x, y) => y - line(x));
  }
  k.skin(skin, pieces);
}

function tankCap(k: Kit, m: MotoMarks): void {
  const p = tankPod(m);
  const x = p.x0 + (p.x1 - p.x0) * (m.style === "cruiser" ? 0.52 : 0.62);
  const lean = Math.atan2(p.top(x + 0.02) - p.top(x - 0.02), 0.04);
  k.with([x, p.top(x) - 0.004, 0], () => {
    k.finish(m.style === "cruiser" ? F.Chrome : F.Black).turn([[-0.02, 0.037], [-0.002, 0.0405], [0.003, 0.0405], [0.006, 0.037], [0.006, 0.031], [0.003, 0.03], [0.003, 0]], "y");
    k.finish(F.Alu).turn([[0.003, 0.0285], [0.0075, 0.0275], [0.0085, 0.024], [0.0085, 0]], "y");
    k.finish(F.Black).with([-0.006, 0.0088, 0], () => k.box(0.026, 0.002, 0.013, 0.0008));
    k.finish(F.Steel).round(6, "y", () => k.with([0.0335, 0.005, 0], () => k.bolt(0.0026, "y")));
  }, [0, 0, lean]);
}

// The air scoops beside the tank, down to the radiator.
function shrouds(k: Sheet, m: MotoMarks): void {
  const [hx, hy] = [m.HT[0], m.HT[1]];
  const s = m.seat;
  const W = m.st.tank[2] / 2;
  const enduro = m.style === "enduro";
  const out = W + (enduro ? 0.034 : 0.022);
  const front = enduro ? hx + 0.1 : hx + 0.055;
  const z = (x: number, y: number) => out - 0.9 * Math.max(0, x - hx + 0.12) ** 2 - 0.55 * Math.max(0, hx - 0.14 - x) ** 2 * 2 - 1.1 * Math.max(0, s + 0.08 - y) ** 2 - 1.6 * Math.max(0, y - s - 0.1) ** 2 + (enduro ? 0.0 : 0.006);
  const points: [number, number, number][] = enduro
    ? [[hx - 0.36, s + 0.035, 0.03], [hx - 0.2, s + 0.15, 0.05], [front, hy - 0.055, 0.025], [front - 0.035, hy - 0.16, 0.03], [hx - 0.03, s - 0.24, 0.03], [hx - 0.12, s - 0.22, 0.03], [hx - 0.17, s - 0.03, 0.05]]
    : [[hx - 0.32, s + 0.07, 0.02], [hx - 0.14, s + 0.135, 0.04], [front, hy - 0.055, 0.02], [front - 0.02, hy - 0.125, 0.02], [hx - 0.075, s - 0.14, 0.03], [hx - 0.15, s - 0.11, 0.03], [hx - 0.17, s + 0.0, 0.04]];
  wing(k, points, 0.03, z, {
    cut: (skin) => {
      // A vent behind the leading edge.
      const vent = distanceTo(outline(enduro
        ? [[hx - 0.02, s + 0.06], [hx + 0.045, hy - 0.115], [hx + 0.025, hy - 0.165], [hx - 0.045, s - 0.12]]
        : [[hx - 0.06, s + 0.055], [hx + 0.012, hy - 0.078], [hx + 0.0, hy - 0.112], [hx - 0.085, s - 0.03]], 0.014));
      carve(skin, 0, 1, (x, y) => vent(x, y), JM);
      const line = stroke([[hx - 0.4, s + 0.03], [hx - 0.12, s + 0.09], [front, hy - 0.085]], 0.08);
      crease(skin, 0, (x, y) => y - line(x) - 0.012);
      return [[50, S.Paint, 0.012], [1, S.Dark, 0.004]];
    },
  });
}

// --- Under and behind the seat

function sideCovers(k: Sheet, m: MotoMarks): void {
  const { px, py, seat: s } = m;
  const line = seatLine(m);
  const wide = m.style === "cruiser" ? 0.15 : 0.138;
  const back = Math.max(px - 0.34, m.rx + m.rr * 0.62);
  const top = (x: number) => line.top(x) - 0.066;
  const z = (x: number, y: number) => wide - 0.35 * Math.max(0, px - 0.06 - x) ** 2 - 1.2 * Math.max(0, s - 0.14 - y) ** 2 - (m.style === "cruiser" ? 0 : 0.18 * Math.max(0, x - px + 0.02));
  const front = m.style === "cruiser" ? px + 0.07 : px + 0.1;
  const points: [number, number, number][] = m.style === "cruiser"
    ? [[back + 0.12, s - 0.075, 0.03], [front, s - 0.075, 0.03], [front, py + 0.09, 0.05], [px - 0.1, py + 0.08, 0.06]]
    : [[back, top(back) - 0.02, 0.02], [px - 0.08, top(px - 0.08) - 0.002, 0.05], [front, s - 0.058, 0.02], [px + 0.075, s - 0.17, 0.03], [px - 0.03, s - 0.225, 0.04], [px - 0.15, s - 0.16, 0.05]];
  wing(k, points, 0.03, z, {
    cut: (skin) => {
      const seam = stroke([[back, s - 0.05], [px, s - 0.115], [front, s - 0.12]], 0.1);
      crease(skin, 0, (x, y) => y - seam(x));
      return [[50, S.Paint, 0.012]];
    },
  });
}

function tail(k: Sheet, m: MotoMarks): void {
  const line = seatLine(m);
  const s = m.seat;
  const x0 = m.tail - 0.012;
  const x1 = Math.max(x0 + 0.34, line.step + 0.1);
  const rise = line.top(line.rear);
  // The upper edge follows the cushion, whose lower part sits in it.
  const lift = m.style === "sport" ? 0.018 : 0.006;
  const pod: Pod = {
    x0, x1, ends: 0.022, power: 3,
    top: stroke([[x0, rise - 0.022 + lift], [line.rear + 0.03, rise - 0.034 + lift], [line.step, line.top(line.step + 0.05) - 0.03], [x1, line.top(x1) - 0.045]], 0.06),
    bottom: stroke([[x0, rise - 0.082], [x0 + 0.14, s - 0.052], [x1, s - 0.088]], 0.08),
    half: stroke([[x0, 0.074], [line.rear + 0.02, line.half(line.rear) + 0.014], [line.step, line.half(line.step) + 0.014], [x1, line.half(x1) + 0.012]], 0.08),
  };
  const skin = skinOf(podField(pod), [x0 - 0.02, s - 0.13, 0], [x1 + 0.02, rise + 0.05, 0.19], cellOf(k, 0.0095));
  // Open under the seat and towards the frame.
  carve(skin, 0, HOLE, (x, y, z) => Math.max(z - line.half(Math.max(line.rear, x)) + 0.006 + 0.03 * step01(line.rear + 0.05, line.rear, x), line.rear - 0.004 - x, (pod.top(x) + pod.bottom(x)) / 2 - y));
  carve(skin, 0, HOLE, (x) => x1 - 0.03 - x);
  carve(skin, 0, HOLE, (x, y, z) => Math.max(y - pod.bottom(x) - 0.016, z - pod.half(x) + 0.03, x0 + 0.1 - x));
  // The lamp across the end.
  const mid = (pod.top(x0) + pod.bottom(x0)) / 2 + 0.003;
  const lens = distanceTo(outline([[-0.09, mid - 0.016], [0.09, mid - 0.016], [0.095, mid + 0.017], [-0.095, mid + 0.017]], 0.012));
  carve(skin, 0, 1, (x, y, z) => Math.max(lens(z, y), x - x0 - 0.08), JM);
  const crest = stroke([[x0, mid + 0.004], [line.step, s - 0.02], [x1, s - 0.045]], 0.1);
  crease(skin, 0, (x, y, z) => Math.max(y - crest(x), x0 + 0.05 - x, 0.05 - z));
  k.skin(skin, [[[0, 50], S.Paint, 0.01], [1, S.Tail, 0.006]]);
}

// --- Mudguards

function frontGuard(k: Sheet, m: MotoMarks): void {
  if (m.style === "enduro") return beak(k, m);
  const axle: Vec3 = [m.fx, m.rf, 0];
  const half = m.ft / 2 + 0.0135;
  if (m.style === "cruiser") {
    guard(k, axle, m.rf, 0.72, 3.35, half, 0.016, (a) => 0.055 + 0.02 * Math.sin(Math.max(0, a - 0.7) * 1.2));
    return;
  }
  // Deepest where the fork holds it.
  const leg = Math.PI / 2 + m.theta;
  guard(k, axle, m.rf, m.scooter ? 0.75 : 1.02, m.scooter ? 3.1 : 2.95, half, 0.014, (a) => 0.042 + 0.052 * Math.exp(-(((a - leg) / 0.3) ** 2)));
}

// High under the lamp of an enduro, long and narrow like a beak.
function beak(k: Sheet, m: MotoMarks): void {
  const [bx, by] = [m.HB[0], m.HB[1]];
  const y0 = Math.max(by - 0.075, 2 * m.rf + 0.085);
  const [x0, x1] = [bx - 0.03, bx + 0.52];
  const pod: Pod = {
    x0, x1, ends: 0.03, power: 2.4,
    top: stroke([[x0, y0 + 0.0], [bx + 0.15, y0 + 0.032], [bx + 0.36, y0 + 0.018], [x1, y0 - 0.045]], 0.16),
    bottom: stroke([[x0, y0 - 0.055], [bx + 0.15, y0 - 0.038], [bx + 0.36, y0 - 0.034], [x1, y0 - 0.068]], 0.16),
    half: stroke([[x0, 0.075], [bx + 0.16, 0.1], [bx + 0.36, 0.075], [x1, 0.026]], 0.14),
  };
  const skin = skinOf(podField(pod), [x0 - 0.02, y0 - 0.12, 0], [x1 + 0.02, y0 + 0.07, 0.13], cellOf(k));
  carve(skin, 0, HOLE, (x, y) => y - (pod.top(x) + pod.bottom(x)) / 2 + 0.012);
  crease(skin, 0, (x, _y, z) => z - pod.half(x) * 0.52);
  k.skin(skin, [[[0, 50], S.Paint, 0.006]]);
  // The narrow guard close over the tyre.
  guard(k, [m.fx, m.rf, 0], m.rf, 1.5, 2.75, m.ft / 2 + 0.012, 0.016, () => 0.03, S.Trim);
}

const hugger = (k: Sheet, m: MotoMarks): void => {
  guard(k, [m.rx, m.rr, 0], m.rr, m.scooter ? 0.35 : 0.2, m.scooter ? 2.5 : 1.55, m.rt / 2 + 0.0125, 0.015, () => 0.034, S.Trim, 0.12);
};

function rearGuard(k: Sheet, m: MotoMarks): void {
  guard(k, [m.rx, m.rr, 0], m.rr, 0.62, 2.95, m.rt / 2 + 0.018, 0.022, (a) => 0.05 + 0.018 * step01(0.8, 2.2, a));
}

// --- Fairings

function nosePod(m: MotoMarks): Pod {
  const [hx, hy] = [m.HT[0], m.HT[1]];
  const glass = screenOf(m)!.bottom;
  const [lx, ly] = [m.lamp[0], m.lamp[1]];
  if (m.style === "sport") {
    return {
      x0: hx - 0.05, x1: lx + 0.075, ends: 0.03, power: 2.5,
      top: stroke([[hx - 0.05, glass[1] + 0.035], [glass[0], glass[1] + 0.004], [lx - 0.02, ly + 0.055], [lx + 0.075, ly + 0.012]], 0.09),
      bottom: stroke([[hx - 0.05, hy - 0.33], [hx + 0.12, hy - 0.27], [lx, ly - 0.075], [lx + 0.075, ly - 0.05]], 0.09),
      half: stroke([[hx - 0.05, 0.262], [hx + 0.08, 0.243], [lx - 0.06, 0.17], [lx + 0.03, 0.095], [lx + 0.075, 0.035]], 0.09),
    };
  }
  if (m.style === "touring") {
    return {
      x0: hx - 0.05, x1: lx + 0.085, ends: 0.035, power: 2.7,
      top: stroke([[hx - 0.05, glass[1] + 0.02], [glass[0], glass[1] + 0.002], [lx, ly + 0.09], [lx + 0.085, ly + 0.03]], 0.1),
      bottom: stroke([[hx - 0.05, hy - 0.33], [hx + 0.1, hy - 0.29], [lx, ly - 0.095], [lx + 0.085, ly - 0.06]], 0.1),
      half: stroke([[hx - 0.05, 0.285], [hx + 0.1, 0.255], [lx - 0.04, 0.175], [lx + 0.05, 0.085], [lx + 0.085, 0.04]], 0.1),
    };
  }
  return {
    x0: hx + 0.03, x1: lx + 0.062, ends: 0.03, power: 2.8,
    top: stroke([[hx, glass[1] + 0.012], [glass[0], glass[1] + 0.002], [lx + 0.062, ly + 0.05]], 0.07),
    bottom: stroke([[hx, hy - 0.165], [lx - 0.02, ly - 0.072], [lx + 0.062, ly - 0.05]], 0.07),
    half: stroke([[hx, 0.185], [hx + 0.11, 0.165], [lx, 0.125], [lx + 0.062, 0.09]], 0.07),
  };
}

function nose(k: Sheet, m: MotoMarks): void {
  const p = nosePod(m);
  const [hx, hy] = [m.HT[0], m.HT[1]];
  const [lx, ly] = [m.lamp[0], m.lamp[1]];
  const glass = screenOf(m)!;
  const [, ez] = lampEyes(m).eyes[0]!;
  const skin = skinOf(podField(p), [p.x0 - 0.02, hy - 0.37, 0], [p.x1 + 0.02, glass.bottom[1] + 0.07, 0.31], cellOf(k));
  // Open towards the rider and the engine; the edge runs back downwards.
  const back = m.style === "enduro" ? stroke([[hy - 0.2, hx + 0.09], [hy + 0.2, hx + 0.06]], 0.05) : stroke([[hy - 0.36, hx - 0.005], [hy - 0.1, hx + 0.012], [hy + 0.02, hx + 0.075], [hy + 0.2, hx + 0.13]], 0.08);
  carve(skin, 0, HOLE, (x, y) => x - back(y));
  carve(skin, 0, HOLE, (x, y, z) => Math.max(y - p.bottom(x) - 0.024, z - p.half(x) + 0.026));
  // Behind the lower edge of the screen it is open for the instruments.
  carve(skin, 0, HOLE, (x, y, z) => Math.max(x - glass.bottom[0] + 0.012 + 0.9 * z * z, glass.bottom[1] - 0.05 - y, z - glass.half + 0.012));
  // The lamps: a slanting eye on each side, the intake between or below.
  const eye = distanceTo(outline(m.style === "sport"
    ? [[ez - 0.045, ly - 0.03], [ez + 0.04, ly - 0.012], [ez + 0.098, ly + 0.05], [ez + 0.02, ly + 0.034]]
    : m.style === "touring"
      ? [[ez - 0.052, ly - 0.046], [ez + 0.04, ly - 0.03], [ez + 0.112, ly + 0.06], [ez - 0.02, ly + 0.056]]
      : [[ez - 0.036, ly - 0.043], [ez + 0.04, ly - 0.036], [ez + 0.058, ly + 0.05], [ez - 0.036, ly + 0.054]], 0.012));
  carve(skin, 0, 1, (x, y, z) => Math.max(eye(z, y), lx - 0.17 - x), JM);
  const pieces: Piece[] = [[[0, 50], S.Paint, 0.012], [1, S.Lens, 0.008]];
  if (m.style !== "enduro") {
    const mouth = distanceTo(outline(m.style === "sport" ? [[-0.032, ly - 0.034], [0.032, ly - 0.034], [0.02, ly + 0.02], [-0.02, ly + 0.02]] : [[-0.05, ly - 0.075], [0.05, ly - 0.075], [0.035, ly - 0.05], [-0.035, ly - 0.05]], 0.008));
    carve(skin, 0, 2, (x, y, z) => Math.max(mouth(z, y), lx - 0.06 - x), JM);
    pieces.push([2, S.Dark, 0.01]);
    // The flank is a panel of its own, with a line running to the lamp.
    const seam = stroke([[hx - 0.05, hy - 0.115], [hx + 0.14, hy - 0.1], [lx + 0.02, ly - 0.055]], 0.08);
    carve(skin, 0, 3, (x, y, z) => Math.max(y - seam(x), 0.06 - z), JM);
    pieces.push([3, S.Paint, 0.01]);
    const line = stroke([[hx - 0.05, hy - 0.005], [hx + 0.14, hy - 0.02], [lx, ly + 0.05]], 0.08);
    crease(skin, 0, (x, y, z) => Math.max(y - line(x), 0.1 - z));
  }
  k.skin(skin, pieces);
}

// The flanks of a sport bike and the tray under its engine.
function belly(k: Sheet, m: MotoMarks): void {
  const { ex, ey, px, py } = m;
  const [hx, hy] = [m.HT[0], m.HT[1]];
  const low = ey - 0.262;
  const W = Math.max(0.262, m.engineWidth / 2 + 0.062);
  const knee = ey - 0.02;
  // Upright beside the engine, drawn in under it; closer towards the front.
  const wide = stroke([[px - 0.1, W - 0.06], [ex - 0.02, W], [ex + 0.2, W + 0.004], [m.fx - m.rf - 0.02, W - 0.024], [m.fx, W - 0.06]], 0.14);
  const form: Field = (x, y, z) => {
    const w = wide(x);
    if (y > knee) return z - w;
    const h = knee - low;
    return ((((knee - y) / h) ** 2.4 + (z / w) ** 2.4) ** (1 / 2.4) - 1) * Math.min(h, w);
  };
  const front = m.fx - m.rf;
  const skin = skinOf(form, [px - 0.16, low - 0.02, 0], [hx + 0.2, hy - 0.06, W + 0.04], cellOf(k, 0.0125));
  const edge = distanceTo(outline([
    [px - 0.05, py - 0.075, 0.03], [ex - 0.12, ey + 0.075, 0.06], [hx - 0.17, hy - 0.3, 0.05], [hx - 0.09, hy - 0.125, 0.03], [hx + 0.115, hy - 0.118, 0.02],
    [Math.max(front - 0.03, hx + 0.0), hy - 0.3, 0.06], [front - 0.055, ey + 0.05, 0.12], [ex + 0.17, low + 0.02, 0.09], [ex - 0.12, low + 0.006, 0.12], [px - 0.09, low + 0.05, 0.04],
  ], 0.03));
  carve(skin, 0, HOLE, (x, y) => -edge(x, y));
  // The opening for the heat, slats beside the radiator.
  const vent = distanceTo(outline([[ex + 0.03, ey + 0.16], [ex + 0.2, ey + 0.3], [ex + 0.235, ey + 0.2], [ex + 0.12, ey + 0.03], [ex + 0.02, ey + 0.055]], 0.03));
  carve(skin, 0, HOLE, (x, y) => vent(x, y));
  const seam = stroke([[px - 0.1, ey - 0.055], [ex + 0.06, ey - 0.03], [front, ey + 0.09]], 0.1);
  carve(skin, 0, 1, (x, y) => y - seam(x), JM);
  const line = stroke([[ex - 0.2, ey + 0.1], [ex + 0.2, ey + 0.37], [hx + 0.1, hy - 0.16]], 0.1);
  crease(skin, 0, (x, y) => y - line(x));
  k.skin(skin, [[[0, 50], S.Paint, 0.014], [1, S.Paint, 0.012]]);
}

function touringSides(k: Sheet, m: MotoMarks): void {
  const { ex, ey } = m;
  const [hx, hy] = [m.HT[0], m.HT[1]];
  const s = m.seat;
  const front = m.fx - m.rf;
  const W = m.boxer ? 0.25 : Math.max(0.25, m.engineWidth / 2 + 0.045);
  const z = (x: number, y: number) => W - 0.9 * Math.max(0, x - hx + 0.02) ** 2 - 0.55 * Math.max(0, hx - 0.12 - x) ** 1.6 - 0.4 * Math.max(0, ey + 0.24 - y) ** 2;
  const bottom = m.boxer ? ey + 0.17 : ey + 0.02;
  wing(k, [[hx - 0.34, s + 0.005, 0.03], [hx - 0.16, hy - 0.105, 0.05], [hx + 0.06, hy - 0.1, 0.03], [Math.max(front - 0.02, hx + 0.02), hy - 0.32, 0.06], [Math.min(front - 0.05, ex + 0.36), bottom + 0.07, 0.05], [ex + 0.17, bottom, 0.04], [ex + 0.05, bottom + 0.12, 0.06], [hx - 0.2, s - 0.13, 0.05]], 0.04, z, {
    cut: (skin) => {
      const vent = distanceTo(outline([[hx - 0.13, s - 0.02], [hx - 0.02, hy - 0.2], [hx + 0.0, hy - 0.27], [hx - 0.1, s - 0.16]], 0.02));
      carve(skin, 0, 1, (x, y) => vent(x, y), JM);
      const line = stroke([[hx - 0.4, s - 0.03], [hx - 0.1, hy - 0.17], [hx + 0.1, hy - 0.16]], 0.1);
      crease(skin, 0, (x, y) => y - line(x));
      return [[50, S.Paint, 0.014], [1, S.Dark, 0.006]];
    },
  });
}

function windscreen(k: Sheet, m: MotoMarks): void {
  const g = screenOf(m);
  if (!g) return;
  const n = k.quality < 0.7 ? 10 : 20;
  // Curved round the rider, a little hollow upwards; narrower at the top.
  const bow = m.style === "sport" ? 2.6 : 2.2;
  const at = (t: number, u: number, lift = 0): Vec3 => {
    const w = g.half * (1 - 0.26 * t * t - 0.05 * t);
    // The corners at the top are round.
    const v = t - 0.16 * t * Math.abs(u) ** 4;
    const x = g.bottom[0] + (g.top[0] - g.bottom[0]) * v + 0.02 * Math.sin(Math.PI * v) - bow * (u * w) ** 2 + lift;
    return [x, g.bottom[1] + (g.top[1] - g.bottom[1]) * v - (m.style === "sport" ? 0.9 : 0.5) * (u * w) ** 2 * (1 - v), u * w];
  };
  const sheet = (lift: number) => range(n, 0, 1).map((t) => range(n, -1, 1).map((u) => at(t, u, lift)));
  k.loft(sheet(0), S.Glass, { out: () => [1, 0.4, 0] });
  k.loft(sheet(-0.004), S.Glass, { out: () => [-1, -0.4, 0] });
  k.line([...range(n, -1, 1).map((u) => at(0, u)), ...range(n, 0, 1).slice(1).map((t) => at(t, 1)), ...range(n, -1, 1).reverse().slice(1).map((u) => at(1, u)), ...range(n, 0, 1).reverse().slice(1, -1).map((t) => at(t, -1))], true);
  // The dark strip where it is held.
  k.loft([0.0, 0.07].map((t) => range(n, -1, 1).map((u) => at(t, u, 0.0016))), S.Trim, { out: () => [1, 0.4, 0] });
}

// --- Luggage

function luggage(k: Sheet, part: Part): void {
  const [cx, cy] = part.center;
  const cz = Math.abs(part.center[2]);
  const [L, H, W] = part.size;
  const own = new Sheet(k.quality);
  const lean = 0.09;
  const field: Field = (x, y, z) => {
    const u = x - cx - lean * (y - cy);
    const o = Math.max(0, z - cz) / W;
    const d = smax(Math.abs(u) - L / 2 + 0.05 * o + 0.03 * Math.max(0, u) , Math.abs(y - cy) - H / 2 + 0.035 * o, 0.075);
    return smax(d, Math.abs(z - cz) - W / 2 + 0.02 * ((y - cy) / H) ** 2, 0.045);
  };
  const skin = skinOf(field, [cx - L / 2 - 0.05, cy - H / 2 - 0.02, cz - W / 2 - 0.02], [cx + L / 2 + 0.05, cy + H / 2 + 0.02, cz + W / 2 + 0.02], cellOf(k, 0.0145));
  // The lid, the dark band of the seal, a pressed field.
  carve(skin, 0, 1, (_x, _y, z) => Math.abs(z - cz + W * 0.02) - 0.011, JM);
  carve(skin, 0, 2, (_x, _y, z) => cz - z, 0);
  const field2 = distanceTo(outline([[-L * 0.33, -H * 0.3], [L * 0.33, -H * 0.3], [L * 0.33, H * 0.3], [-L * 0.33, H * 0.3]], 0.05));
  crease(skin, 2, (x, y) => field2(x - cx - lean * (y - cy), y - cy));
  own.skin(skin, [[0, S.Paint, 0.004], [1, S.Trim, 0.004], [[2, 50], S.Paint, 0.004]], false);
  k.take(own, part.center[2] < 0);
}

function luggageSolid(k: Kit, part: Part, m: MotoMarks): void {
  const [cx, cy] = part.center;
  const cz = Math.abs(part.center[2]);
  const [L, H, W] = part.size;
  k.with([0, 0, 0], () => {
    // Latch and handle on the lid's edge, the rack it hangs on.
    k.finish(F.Black).with([cx + 0.012, cy + H / 2 + 0.004, cz - 0.004], () => k.box(0.05, 0.012, 0.05, 0.005));
    k.tube([[cx - 0.07, cy + H / 2 - 0.004, cz - 0.03], [cx - 0.062, cy + H / 2 + 0.022, cz - 0.03], [cx + 0.082, cy + H / 2 + 0.022, cz - 0.03], [cx + 0.09, cy + H / 2 - 0.004, cz - 0.03]], 0.0055, 0.018);
    k.finish(F.Steel).with([cx + 0.012, cy + H / 2 + 0.011, cz + 0.006], () => k.cyl(0.007, 0.003, "y"));
    const z = cz - W / 2 - 0.013;
    k.finish(F.Black).tube([[cx + L * 0.4, cy + H * 0.34, z], [cx - L * 0.36, cy + H * 0.34, z], [cx - L * 0.4, cy - H * 0.2, z], [cx + L * 0.3, cy - H * 0.2, z], [cx + L * 0.4, cy + H * 0.34, z]], 0.0075, 0.04);
    const y = m.seat - 0.06;
    for (const x of [cx + L * 0.36, cx - L * 0.2]) k.tube([[x, cy + H * 0.34, z], [x, y - 0.004, z - 0.02], [x, y, 0.09]], 0.0075, 0.03);
  }, [0, 0, 0], [1, 1, part.center[2] < 0 ? -1 : 1]);
}

// --- Scooter

function legShield(k: Sheet, m: MotoMarks): void {
  const [hx, hy] = [m.HT[0], m.HT[1]];
  const [lx, ly] = [m.lamp[0], m.lamp[1]];
  const low = 0.27;
  const lean = m.up[0] / m.up[1];
  // Along the steering head: x runs back with the height.
  const mid = (y: number) => hx + (y - hy) * lean * 0.8;
  const half = stroke([[low, 0.15], [0.42, 0.205], [hy - 0.22, 0.232], [hy - 0.06, 0.2], [hy + 0.05, 0.13]], 0.12);
  const nose = stroke([[low, 0.02], [0.42, 0.06], [0.56, 0.135], [ly - 0.06, 0.165], [ly + 0.04, 0.185], [hy + 0.05, 0.1]], 0.1);
  const field: Field = (x, y, z) => {
    const w = half(y);
    const u = x - mid(y);
    // Bowed forwards in the middle, the edges drawn back.
    const f = nose(y) - (nose(y) + 0.035) * Math.min(1.4, z / w) ** 2.2;
    let d = smax(u - f, -(u + 0.075 - 0.02 * (z / w) ** 2), 0.03);
    d = smax(d, z - w, 0.02);
    return smax(smax(d, y - hy - 0.05, 0.03), low - y, 0.02);
  };
  const skin = skinOf(field, [hx - 0.2, low - 0.02, 0], [hx + 0.36, hy + 0.07, 0.26], cellOf(k));
  // Room for the wheel and the steering behind the nose.
  carve(skin, 0, HOLE, (x, y, z) => Math.max(z - m.ft / 2 - 0.035, Math.hypot(x - m.fx, y - m.rf) - m.rf - 0.055));
  carve(skin, 0, HOLE, (_x, y) => y - low - 0.012);
  carve(skin, 0, HOLE, (_x, y, z) => Math.max(hy + 0.028 - y, z - 0.09));
  const [, ez] = lampEyes(m).eyes[0]!;
  const eye = distanceTo(outline([[-0.03, ly - 0.05], [ez + 0.02, ly - 0.045], [ez + 0.075, ly + 0.05], [ez, ly + 0.035], [-0.03, ly + 0.03]], 0.014));
  carve(skin, 0, 1, (x, y, z) => Math.max(eye(z, y), lx - 0.12 - x), JM);
  // The inner side with its glove box, the grille under the nose.
  carve(skin, 0, 2, (x, y) => x - mid(y) + 0.045, JM);
  const box = distanceTo(outline([[-0.15, hy - 0.3], [0.15, hy - 0.3], [0.17, hy - 0.13], [-0.17, hy - 0.13]], 0.025));
  crease(skin, 2, (_x, y, z) => box(z, y));
  const grille = distanceTo(outline([[m.ft / 2 + 0.05, 0.44], [0.17, 0.47], [0.18, 0.55], [m.ft / 2 + 0.05, 0.53]], 0.014));
  carve(skin, 0, 3, (x, y, z) => Math.max(grille(z, y), mid(y) - x), JM);
  const line = stroke([[low, 0.12], [0.5, 0.165], [ly, 0.14], [hy, 0.1]], 0.12);
  crease(skin, 0, (_x, y, z) => z - line(y));
  k.skin(skin, [[[0, 50], S.Paint, 0.012], [1, S.Lens, 0.008], [2, S.Trim, 0.01], [3, S.Dark, 0.008]]);
}

function footboard(k: Sheet, part: Part, m: MotoMarks): void {
  const [cx, cy] = part.center;
  const [L, , W] = part.size;
  const x1 = m.HT[0] + 0.19;
  const x0 = cx - L / 2 - 0.09;
  const field: Field = (x, y, z) => {
    const d = smax(z - W / 2 + 0.05 * step01(x1 - 0.15, x1, x), y - cy - 0.012 - 0.09 * step01(x1 - 0.12, x1 + 0.03, x), 0.02);
    return smax(smax(d, cy - 0.085 - y, 0.035), smax(x - x1, x0 - x, 0.02), 0.02);
  };
  const skin = skinOf(field, [x0 - 0.02, cy - 0.11, 0], [x1 + 0.02, cy + 0.13, W / 2 + 0.03], cellOf(k));
  carve(skin, 0, HOLE, (x) => x - x0 - 0.012);
  carve(skin, 0, HOLE, (x) => x1 - 0.012 - x);
  // Room for the front wheel.
  carve(skin, 0, HOLE, (x, y, z) => Math.max(z - m.ft / 2 - 0.035, Math.hypot(x - m.fx, y - m.rf) - m.rf - 0.055));
  // Rubber mats where the feet stand.
  const mat = distanceTo(outline([[x0 + 0.05, 0.05], [x1 - 0.22, 0.05], [x1 - 0.24, W / 2 - 0.03], [x0 + 0.05, W / 2 - 0.03]], 0.02));
  carve(skin, 0, 1, (x, y, z) => Math.max(mat(x, z), cy - y), JM);
  k.skin(skin, [[0, S.Paint, 0.012], [1, S.Trim, 0.004]]);
  for (const s of [1, -1]) for (let i = 1; i < 6; i++) {
    const z = s * (0.05 + ((W / 2 - 0.08) * i) / 6);
    k.line([[x0 + 0.07, cy + 0.0135, z], [x1 - 0.26, cy + 0.0135, z]], false, true);
  }
}

function rearBody(k: Sheet, m: MotoMarks): void {
  const line = seatLine(m);
  const s = m.seat;
  const x0 = m.tail - 0.01;
  const x1 = line.front - 0.005;
  const arch = m.rr + 0.05;
  const pod: Pod = {
    x0, x1, ends: 0.05, power: 3.4,
    top: stroke([[x0, line.top(line.rear) - 0.04], [line.step, line.top(line.step + 0.06) - 0.04], [x1, line.top(x1) - 0.06]], 0.08),
    bottom: stroke([[x0, s - 0.17], [m.rx, s - 0.29], [m.px, 0.31], [x1, 0.27]], 0.16),
    half: stroke([[x0, 0.1], [m.rx, 0.185], [m.px, 0.21], [x1, 0.165]], 0.14),
  };
  const skin = skinOf(podField(pod), [x0 - 0.02, 0.24, 0], [x1 + 0.02, s + 0.08, 0.25], cellOf(k, 0.0125));
  carve(skin, 0, HOLE, (x, y, z) => Math.max(z - line.half(Math.max(line.rear, x)) + 0.004, line.rear - 0.004 - x, x - line.front + 0.02, pod.top(x) - 0.06 - y));
  carve(skin, 0, HOLE, (x, y) => Math.max(Math.hypot(x - m.rx, y - m.rr) - arch, y - 2 * m.rr - 0.03));
  carve(skin, 0, HOLE, (x, y, z) => Math.max(y - pod.bottom(x) - 0.02, z - pod.half(x) + 0.028));
  const ly = s - 0.09;
  const lens = distanceTo(outline([[-0.12, ly - 0.022], [0.12, ly - 0.022], [0.15, ly + 0.03], [-0.15, ly + 0.03]], 0.014));
  carve(skin, 0, 1, (x, y, z) => Math.max(lens(z, y), x - x0 - 0.12), JM);
  // The dark lower part, the flap over the engine.
  const seam = stroke([[x0, s - 0.15], [m.px, s - 0.3], [x1, s - 0.36]], 0.14);
  carve(skin, 0, 2, (x, y, z) => Math.max(y - seam(x), 0.05 - z), JM);
  const crest = stroke([[x0, s - 0.05], [m.px, s - 0.12], [x1, s - 0.2]], 0.14);
  crease(skin, 0, (x, y, z) => Math.max(y - crest(x), 0.05 - z));
  k.skin(skin, [[[0, 50], S.Paint, 0.012], [1, S.Tail, 0.008], [2, S.Trim, 0.01]]);
}

function barCover(k: Sheet, m: MotoMarks): void {
  const [hx, hy] = [m.HT[0], m.HT[1]];
  const [bx, by] = [m.bar[0], m.bar[1]];
  const end = m.bar[2] - 0.17;
  const field: Field = (x, y, z) => {
    const t = Math.min(1, z / end);
    const cx = hx + 0.01 + (bx - hx - 0.01) * t * t;
    const cy = hy + 0.062 + (by - hy - 0.062) * step01(0, 1, t);
    const [a, b] = [0.1 - 0.062 * t, 0.058 - 0.028 * t];
    const e = ((Math.abs((x - cx) / a) ** 2.4 + Math.abs((y - cy) / b) ** 2.4) ** (1 / 2.4) - 1) * b;
    return smax(e, z - end, 0.02);
  };
  const skin = skinOf(field, [Math.min(bx, hx) - 0.13, hy - 0.02, 0], [hx + 0.14, Math.max(by, hy) + 0.09, end + 0.02], cellOf(k));
  carve(skin, 0, HOLE, (_x, _y, z) => end - 0.008 - z);
  // The rider's half, dark, with the hole for the instruments.
  carve(skin, 0, HOLE, (x, y, z) => Math.max(z - 0.092, x - hx - 0.045, hy + 0.075 - y));
  carve(skin, 0, 1, (x, _y, z) => x - hx + 0.012 + 0.35 * z, JM);
  k.skin(skin, [[0, S.Paint, 0.01], [1, S.Trim, 0.01]]);
}

// --- Lamp glass and fittings

function lampGlass(k: Sheet, m: MotoMarks): void {
  const lamp = lampEyes(m);
  if (!lamp.round) return;
  const r = lamp.eyes[0]![2] * 0.965;
  k.kit((q) => q.with([lamp.x, m.lamp[1], 0], () => {
    q.finish(S.Lens as never).turn([[0.036, r], [0.045, r * 0.82], [0.052, r * 0.5], [0.054, 0]], "x");
  }));
  k.line(circle(r, 48).map(([z, y]): Vec3 => [lamp.x + 0.037, m.lamp[1] + y, z]), true);
}

function motoSolid(k: Kit, part: Part, m: MotoMarks): void {
  if (part.id === "tank-cover") tankCap(k, m);
  else if (part.id.startsWith("case-")) luggageSolid(k, part, m);
  else if (part.id === "windscreen") screenSolid(k, m);
  else if (part.id === "fairing" && m.style === "sport") fairingMirrors(k, m);
}

// The screws of the screen and its brackets.
function screenSolid(k: Kit, m: MotoMarks): void {
  const g = screenOf(m);
  if (!g) return;
  const lean = Math.atan2(g.bottom[0] - g.top[0], g.top[1] - g.bottom[1]);
  const bow = m.style === "sport" ? 2.6 : 2.2;
  for (const s of [1, -1]) for (const u of [0.35, 0.78]) {
    const z = s * u * g.half;
    const x = g.bottom[0] - bow * z * z - (g.bottom[0] - g.top[0]) * 0.035;
    const y = g.bottom[1] + (g.top[1] - g.bottom[1]) * 0.035 - (m.style === "sport" ? 0.9 : 0.5) * z * z;
    k.with([x, y, z], () => {
      k.finish(F.Black).cyl(0.0085, 0.004, "x");
      k.finish(F.Steel).with([0.002, 0, 0], () => k.bolt(0.0036, "x"));
      if (m.style !== "sport") k.finish(F.Black).with([-0.022, -0.006, 0], () => k.box(0.04, 0.012, 0.012, 0.003));
    }, [0, 0, lean]);
  }
}

// On a sport bike the mirrors stand on the fairing.
function fairingMirrors(k: Kit, m: MotoMarks): void {
  const p = nosePod(m);
  const x = m.HT[0] + 0.13;
  const y = p.top(x) - 0.035;
  for (const s of [1, -1]) k.with([0, 0, 0], () => {
    k.finish(F.Black);
    k.tube([[x, y, 0.145], [x - 0.02, y + 0.055, 0.24], [x - 0.045, y + 0.085, 0.315]], 0.0075, 0.05);
    k.with([x, y - 0.002, 0.15], () => k.box(0.05, 0.014, 0.034, 0.005), [0.5, 0, 0]);
    k.with([x - 0.05, y + 0.095, 0.355], () => {
      const shape = outline([[-0.075, -0.024], [0.07, -0.034], [0.082, 0.02], [-0.06, 0.036]], 0.022);
      k.finish(F.Black);
      bowl(k, shape);
      k.finish(F.Chrome).with([-0.0005, 0, 0], () => k.plate(shape.map(([a, b]): P2 => [a * 0.93, b * 0.9]), 0.0016, "x", 0));
    }, [0, 0.1, 0.06]);
  }, [0, 0, 0], [1, 1, s]);
}

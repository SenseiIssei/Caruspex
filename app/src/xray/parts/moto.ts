// The running gear and the controls of a motorcycle: fork, frame, swingarm,
// shocks, wheels and brakes, handlebar, footrests, seat and lamps. The engine
// is in engine.ts, chain and exhaust in driveline.ts, the clear panels in
// bodywork.ts. Placed by the marks of the bike (moto.ts), so that every
// piece meets its neighbours.
// Own work from general knowledge of how such parts are built; no drawing,
// scan or model of a maker went into it.
import * as THREE from "three";
import type { CarLayout, Part, Tube, Vec3, Wheel } from "../layout";
import { marksOf, type MotoMarks } from "../moto";
import { outline, smax, smin, step01, stroke } from "../body/curves";
import { F, circle, gear, type Finish, type Kit, type P2 } from "./kit";
import { skinOf, solid, surface } from "./sheet";

const TAU = Math.PI * 2;
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
const mix = (a: Vec3, b: Vec3, t: number): Vec3 => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];
const flip = (p: Vec3, s: number): Vec3 => [p[0], p[1], p[2] * s];

export function buildMoto(k: Kit, part: Part, layout: CarLayout): boolean {
  if (layout.vehicle !== "moto") return false;
  const m = marksOf(layout);
  const { id } = part;
  const side = part.center[2] < 0 ? -1 : 1;
  const is = (name: string) => id === name || id.startsWith(`${name}-`);
  // In the coordinates of the bike; the turn of the part comes back later.
  const bike = (build: () => void) => {
    const [x, y, z] = part.center;
    k.with([0, 0, 0], () => k.with([-x, -y, -z], build), [0, 0, -(part.tilt ?? 0)]);
    return true;
  };
  // The same for a piece of the left side and its mirror image.
  const sided = (build: () => void) => bike(() => k.with([0, 0, 0], build, [0, 0, 0], [1, 1, side]));
  if (is("fork-slider")) return sided(() => forkFoot(k, m));
  if (is("fork")) return sided(() => forkTube(k, m));
  if (id === "clamp-top") return bike(() => clampTop(k, m));
  if (id === "clamp-bottom") return bike(() => clampBottom(k, m));
  if (id === "steering-head") return bike(() => steeringHead(k, m));
  if (is("swingarm")) return bike(() => swingarm(k, m, side));
  if (is("shock")) return shock(k, part, m), true;
  if (id === "seat") return bike(() => seat(k, m));
  if (id === "pillion") return bike(() => pillion(k, part));
  if (is("grip")) return sided(() => grip(k, m));
  if (is("footrest")) return sided(() => footrest(k, part, m, side));
  if (id === "headlight") return bike(() => headlight(k, m));
  if (is("headlight-indicator")) return sided(() => indicator(k, [part.center[0], part.center[1], Math.abs(part.center[2])], 1));
  if (is("tail-light-indicator")) return sided(() => indicator(k, [part.center[0], part.center[1], Math.abs(part.center[2])], -1));
  if (id === "tail-light") return tailLight(k, part, m), true;
  if (id === "number-plate") return bike(() => numberPlate(k, part, m));
  if (id === "dash") return dash(k, part, m), true;
  if (id === "bash-plate") return bike(() => bashPlate(k, part));
  return false;
}

export function buildMotoTube(k: Kit, tube: Tube, layout: CarLayout): boolean {
  if (layout.vehicle !== "moto") return false;
  const m = marksOf(layout);
  if (tube.id === "frame") return frame(k, tube, m), true;
  if (tube.id === "handlebar") return handlebar(k, tube, m), true;
  return false;
}

// --- Sweeps --------------------------------------------------------------------------

// A beam along a soft path; size gives half its height (in the plane of the
// bike) and half its width at a share of the way, power how square it is.
function sweep(k: Kit, path: Vec3[], size: (t: number) => P2, power = 3, steps = 24, around = 28): void {
  const curve = new THREE.CatmullRomCurve3(path.map((p) => new THREE.Vector3(...p)), false, "centripetal");
  const n = Math.max(6, Math.round(steps * Math.max(0.6, k.quality)));
  const q = Math.max(12, Math.round(around * Math.max(0.55, k.quality)));
  const rows: Vec3[][] = [];
  for (let i = 0; i <= n; i++) {
    const t = i / n;
    const p = curve.getPointAt(t);
    const d = curve.getTangentAt(t);
    const u = new THREE.Vector3(-d.y, d.x, 0).normalize();
    const v = new THREE.Vector3().crossVectors(d, u);
    const [a, b] = size(t);
    rows.push(Array.from({ length: q }, (_, j): Vec3 => {
      const w = (j / q) * TAU;
      const [c, s] = [Math.cos(w), Math.sin(w)];
      const g = (Math.abs(c) ** power + Math.abs(s) ** power) ** (-1 / power);
      return [p.x + u.x * a * c * g + v.x * b * s * g, p.y + u.y * a * c * g + v.y * b * s * g, p.z + u.z * a * c * g + v.z * b * s * g];
    }));
  }
  surface(k, rows, { closed: true, caps: true });
}

const rodOf = (k: Kit, a: Vec3, b: Vec3, r: number) => k.tube([a, b], r, 0);

// --- Fork ----------------------------------------------------------------------------

// Built upwards from the axle along the legs: x ahead, y up the leg.
const atFork = (k: Kit, m: MotoMarks, build: () => void) => k.with([m.fx, m.rf, 0], build, [0, 0, m.theta]);
const upsideDown = (m: MotoMarks) => !m.scooter && m.style !== "cruiser";
// Heights of both clamps and of the tops of the tubes along the legs.
function forkMarks(m: MotoMarks) {
  const h = m.HT[1] - m.rf;
  const top = h / Math.cos(m.theta) + 0.032 * Math.tan(m.theta);
  return { top, bottom: top - 0.17, end: top + 0.03 };
}

function forkTube(k: Kit, m: MotoMarks): void {
  const { top, bottom, end } = forkMarks(m);
  atFork(k, m, () => k.with([0, 0, m.forkZ], () => {
    if (upsideDown(m)) {
      // The thick outer tube above, turned slimmer between the clamps.
      const r = 0.0262;
      k.finish(m.style === "sport" || m.style === "naked" ? F.Brass : F.Black);
      k.turn([[0.315, 0.021], [0.312, r + 0.001], [0.318, r + 0.0022], [0.342, r + 0.0022], [0.348, r], [bottom - 0.05, r], [bottom - 0.03, r + 0.0008], [bottom + 0.03, r + 0.0008], [bottom + 0.05, r - 0.0012], [top - 0.04, r - 0.0012], [top - 0.02, r], [end - 0.002, r], [end, r - 0.002], [end, 0]], "y");
      // The dust seal and the guard ring below it.
      k.finish(F.Rubber).with([0, 0.307, 0], () => k.ring(0.0258, 0.0205, 0.012, "y"));
    } else {
      k.finish(F.Chrome).turn([[0.3, 0], [0.3, 0.0205], [end - 0.002, 0.0205], [end, 0.0185], [end, 0]], "y");
      if (m.style === "cruiser") k.finish(F.Black).turn([[bottom - 0.2, 0.0215], [bottom - 0.2, 0.0268], [bottom - 0.196, 0.0275], [bottom - 0.022, 0.0275], [bottom - 0.018, 0.0268], [bottom - 0.018, 0.0215]], "y");
      if (m.scooter) k.finish(F.Rubber).with([0, 0.36, 0], () => k.ring(0.026, 0.0205, 0.014, "y"));
    }
    // The cap with the adjusters for preload and rebound.
    k.with([0, end, 0], () => {
      k.finish(F.Alu).cyl(0.019, 0.007, "y");
      k.finish(F.Black).with([0, 0.005, 0], () => k.turn([[0, 0], [0, 0.0115], [0.006, 0.0105], [0.006, 0]], "y", 6));
      k.finish(F.Brass).with([0, 0.012, 0], () => k.cyl(0.0045, 0.005, "y"));
    });
  }));
}

// The lower half: the bright inner tube and the cast foot that holds axle,
// brake caliper and mudguard.
function forkFoot(k: Kit, m: MotoMarks): void {
  const disc = m.style === "enduro" ? 0.15 : m.style === "sport" ? 0.16 : m.scooter ? 0.12 : 0.155;
  atFork(k, m, () => k.with([0, 0, m.forkZ], () => {
    if (upsideDown(m)) {
      k.finish(F.Chrome).turn([[0.03, 0], [0.03, 0.0205], [0.34, 0.0205], [0.34, 0]], "y");
      k.finish(F.Cast).turn([[-0.026, 0], [-0.026, 0.014], [-0.02, 0.0215], [0.06, 0.0245], [0.1, 0.0245], [0.106, 0.0225], [0.106, 0.0205]], "y");
    } else {
      k.finish(m.style === "cruiser" ? F.Black : F.Cast).turn([[-0.034, 0], [-0.034, 0.015], [-0.026, 0.0225], [0.05, 0.0255], [0.27, 0.0265], [0.3, 0.0285], [0.332, 0.0285], [0.336, 0.0265], [0.336, 0.0205]], "y");
      k.finish(F.Rubber).with([0, 0.34, 0], () => k.ring(0.0255, 0.0204, 0.01, "y"));
    }
    // The eye of the axle with its slit and clamp screws.
    k.finish(upsideDown(m) || m.scooter ? F.Cast : F.Black);
    k.with([0.004, 0, 0], () => k.cyl(0.027, 0.046, "z", 0.027, 0.004));
    k.with([0.006, -0.032, 0], () => k.box(0.032, 0.03, 0.044, 0.006));
    k.finish(F.Black).with([0.006, -0.036, 0], () => k.box(0.004, 0.024, 0.0455, 0));
    k.finish(F.Steel);
    for (const z of [0.011, -0.011]) k.with([0.022, -0.037, z], () => k.bolt(0.0042, "x"));
    k.with([0.004, 0, 0.023], () => k.ring(0.0165, 0.0095, 0.006, "z"));
    // The arm to the caliper behind the leg, with both of its lugs.
    if (disc > 0) {
      const z = m.discF - m.forkZ + 0.024;
      k.finish(upsideDown(m) || m.scooter ? F.Cast : F.Black);
      for (const [y, x] of [[0.045, -0.088], [0.135, -0.052]] as const) {
        k.with([0, 0, z * 0.55], () => sweep(k, [[-0.012, y - 0.008, -z * 0.3], [x * 0.6, y - 0.002, 0], [x, y, z * 0.45]], (t) => [lerp(0.017, 0.0105, t), lerp(0.014, 0.009, t)], 2.6, 10, 18));
      }
    }
    // The lug of the mudguard.
    k.finish(F.Cast).with([0.012, 0.115, -0.012], () => k.box(0.02, 0.05, 0.012, 0.004));
  }));
}

// A triple clamp: the bridge between both legs, the eyes slit and screwed.
function bridge(k: Kit, m: MotoMarks, thick: number, wide: number): void {
  const r = 0.036;
  const z = m.forkZ;
  const points: P2[] = [[wide, 0.02], [r * 0.6, z + r * 0.8], [-r * 0.6, z + r * 0.8], [-r, z], [-0.06, 0.022], [-0.06, -0.022], [-r, -z], [-r * 0.6, -z - r * 0.8], [r * 0.6, -z - r * 0.8], [wide, -0.02]];
  // Two pockets milled out of the bridge, the bore of the stem between.
  const pocket = (s: number): P2[] => outline([[-0.018, s * 0.034], [0.012, s * 0.034], [0.006, s * (z - 0.036)], [-0.014, s * (z - 0.036)]], 0.004);
  k.plate(outline(points, 0.02), thick, "y", 0.002, z > 0.085 ? [pocket(1), pocket(-1)] : []);
  for (const s of [1, -1]) {
    k.with([0, 0, s * z], () => k.ring(0.036, 0.0255, thick + 0.004, "y"));
    k.finish(F.Black).with([0.034, 0, s * (z + 0.004)], () => k.box(0.012, thick + 0.005, 0.003, 0));
    k.finish(F.Steel).with([0.026, 0, s * (z + 0.03)], () => k.bolt(0.004, "z"), s < 0 ? [0, Math.PI, 0] : [0, 0, 0]);
    k.finish(F.Alu);
  }
}

function clampTop(k: Kit, m: MotoMarks): void {
  const { top } = forkMarks(m);
  atFork(k, m, () => k.with([0, top, 0], () => {
    k.finish(m.style === "cruiser" ? F.Black : F.Alu);
    bridge(k, m, 0.02, 0.03);
    // The nut of the stem.
    k.with([-0.032, 0.01, 0], () => {
      k.finish(F.Steel).cyl(0.017, 0.006, "y");
      k.with([0, 0.007, 0], () => k.turn([[0, 0], [0, 0.0135], [0.009, 0.0125], [0.009, 0.007], [0.004, 0.006], [0.004, 0]], "y", 6));
    });
  }));
  if (m.st.clipOns) {
    // Half-shells round the tubes under the bridge hold the handlebars.
    atFork(k, m, () => {
      for (const s of [1, -1]) k.with([0, top - 0.032, s * m.forkZ], () => {
        k.finish(F.Black).ring(0.0345, 0.0252, 0.026, "y");
        k.with([0.036, 0, 0.004 * s], () => k.box(0.016, 0.024, 0.018, 0.003));
        k.finish(F.Steel).with([0.036, 0, 0.013], () => k.bolt(0.0036, "z"));
      });
    });
  } else {
    // The risers with their caps round the bar.
    const y = m.HT[1] + 0.06;
    for (const s of [1, -1]) {
      const at: Vec3 = [m.HT[0] + 0.01, y, s * 0.042];
      const foot: Vec3 = [m.HT[0] + 0.012, m.HT[1] + 0.006, s * 0.042];
      k.finish(F.Black).tube([foot, mix(foot, at, 0.75)], 0.0135, 0);
      k.with(at, () => {
        k.box(0.04, 0.034, 0.026, 0.006);
        k.finish(F.Steel);
        for (const x of [0.0145, -0.0145]) k.with([x, 0.016, 0], () => k.bolt(0.0034, "y"));
      });
    }
  }
}

function clampBottom(k: Kit, m: MotoMarks): void {
  const { bottom } = forkMarks(m);
  atFork(k, m, () => k.with([0, bottom, 0], () => {
    k.finish(m.style === "cruiser" ? F.Black : F.Cast);
    bridge(k, m, 0.032, 0.026);
    // The stop for full lock, the splitter of the brake hose.
    k.finish(F.Cast).with([-0.055, 0.012, 0], () => k.box(0.018, 0.016, 0.026, 0.004));
    k.finish(F.Brass).with([0.034, -0.006, 0], () => k.box(0.014, 0.014, 0.026, 0.002));
  }));
}

function steeringHead(k: Kit, m: MotoMarks): void {
  const { top, bottom } = forkMarks(m);
  atFork(k, m, () => k.with([-0.032, 0, 0], () => {
    const [a, b] = [bottom + 0.022, top - 0.016];
    k.finish(m.style === "cruiser" || m.scooter ? F.Black : F.Cast).turn([[a, 0], [a, 0.031], [a + 0.026, 0.031], [a + 0.032, 0.0265], [b - 0.032, 0.0265], [b - 0.026, 0.031], [b, 0.031], [b, 0]], "y");
    k.finish(F.Rubber);
    for (const y of [a - 0.002, b + 0.002]) k.with([0, y, 0], () => k.cyl(0.0285, 0.005, "y"));
    k.finish(F.Steel).with([0, b + 0.006, 0], () => k.plate(gear(0.025, 0.003, 8), 0.004, "y", 0.0006));
  }));
}

// --- Frame ---------------------------------------------------------------------------

// Two cast beams round the engine, a lattice of tubes, or a cradle under it.
export const frameKind = (m: MotoMarks): "beams" | "lattice" | "cradle" =>
  m.scooter || m.style === "cruiser" ? "cradle" : m.style === "enduro" || (m.engineWidth < 0.28 && m.style !== "sport") ? "lattice" : "beams";

function frame(k: Kit, tube: Tube, m: MotoMarks): void {
  const kind = frameKind(m);
  const { HT, HB, px, py, ex, ey, seat: sy, tail } = m;
  const r = tube.radius;
  if (kind === "cradle") {
    k.finish(F.Black);
    for (const s of [tube.points, ...(tube.branches ?? [])]) {
      k.tube(s, r, 0.09);
      k.with(s[s.length - 1]!, () => k.sphere(r));
    }
    // Cross tubes, the plates at the pivot, lugs of the engine.
    const at = m.scooter ? [[px + 0.2, 0.28, 0.12], [px - 0.05, sy - 0.14, 0.12]] : [[px + 0.05, ey - 0.14, 0.11], [px, sy - 0.06, 0.12]];
    for (const [x, y, z] of at) rodOf(k, [x!, y!, z!], [x!, y!, -z!], r * 0.8);
    if (!m.scooter) {
      for (const s of [1, -1]) {
        k.finish(F.Black).with([px + 0.005, py + 0.005, s * 0.112], () => k.plate(outline([[-0.05, -0.05], [0.055, -0.13], [0.075, -0.1], [0.045, 0.1], [-0.035, 0.1]], 0.02), 0.012, "z"));
        k.finish(F.Steel).with([px, py, s * 0.12], () => k.cyl(0.018, 0.012, "z"));
      }
    }
    return;
  }
  // A naked bike shows its lattice off, the others hide it.
  const main = kind === "beams" ? F.Alu : m.style === "enduro" ? F.Steel : m.style === "naked" ? F.Red : F.Black;
  for (const s of [1, -1]) {
    k.with([0, 0, 0], () => {
      if (kind === "beams") {
        // From the head round the cylinders down to the pivot; pressed fields
        // along the outside, a cast plate at the pivot.
        k.finish(main);
        const path: Vec3[] = [[HT[0] - 0.055, HT[1] - 0.075, 0.034], [HT[0] - 0.13, HT[1] - 0.115, 0.095], [HT[0] - 0.26, lerp(HT[1], py, 0.36), Math.max(0.14, m.engineWidth / 2 - 0.03)], [px + 0.09, py + 0.17, 0.138], [px + 0.005, py + 0.03, 0.112]];
        sweep(k, path, (t) => [0.03 + 0.022 * Math.sin(Math.PI * Math.min(1, t * 1.25)), 0.0135 - 0.002 * t], 4.5, 36, 32);
        k.finish(F.Cast).with([px + 0.004, py, 0.112], () => k.plate(outline([[-0.034, -0.075], [0.03, -0.09], [0.052, -0.02], [0.05, 0.06], [0.02, 0.1], [-0.026, 0.05]], 0.02), 0.02, "z", 0.004, [circle(0.014, 20), circle(0.009, 16, 0.02, 0.05), circle(0.007, 12, 0.006, -0.062)]));
        // Where the engine is bolted in, up front.
        const hang: Vec3 = [HT[0] - 0.24, lerp(HT[1], py, 0.44), Math.max(0.13, m.engineWidth / 2 - 0.035)];
        const eye: Vec3 = [Math.max(ex + 0.02, hang[0] - 0.05), Math.max(ey + 0.19, hang[1] - 0.12), hang[2] - 0.004];
        k.finish(F.Cast);
        sweep(k, [hang, mix(hang, eye, 0.5), eye], (t) => [lerp(0.032, 0.016, t), 0.009], 3, 10, 18);
        k.finish(F.Steel).with([eye[0], eye[1], eye[2] + 0.009], () => k.bolt(0.008, "z"));
      } else {
        // Upper and lower chord with the struts between them, welded in
        // triangles.
        const up: Vec3[] = [[HT[0] - 0.045, HT[1] - 0.05, 0.03], [HT[0] - 0.16, HT[1] - 0.1, 0.115], [px + 0.13, py + 0.27, 0.128], [px + 0.02, py + 0.1, 0.118]];
        const low: Vec3[] = [[HB[0] - 0.04, HB[1] + 0.02, 0.03], [HB[0] - 0.14, HB[1] - 0.06, 0.12], [px + 0.2, py + 0.12, 0.13], [px + 0.02, py + 0.045, 0.118]];
        k.finish(main);
        const tr = 0.0135;
        k.tube(up, tr, 0.07);
        k.tube(low, tr, 0.07);
        const on = (list: Vec3[], t: number) => {
          const i = Math.min(list.length - 2, Math.floor(t * (list.length - 1)));
          return mix(list[i]!, list[i + 1]!, t * (list.length - 1) - i);
        };
        const zig: [number, number][] = [[0.2, 0.3], [0.42, 0.3], [0.42, 0.52], [0.6, 0.52], [0.6, 0.74]];
        for (const [a, b] of zig) rodOf(k, on(up, a), on(low, b), 0.0095);
        k.finish(F.Cast).with([px + 0.004, py + 0.01, 0.113], () => k.plate(outline([[-0.034, -0.08], [0.04, -0.09], [0.05, 0.05], [0.02, 0.11], [-0.028, 0.06]], 0.018), 0.02, "z", 0.004, [circle(0.014, 20)]));
        k.finish(F.Black);
        if (m.style === "enduro") k.tube([[HB[0] - 0.02, HB[1] + 0.01, 0.03], [ex + 0.17, ey + 0.05, 0.1], [ex + 0.16, ey - 0.12, 0.1], [ex - 0.12, ey - 0.155, 0.1], [px, py - 0.06, 0.112]], 0.0125, 0.08);
      }
      // The pivot of the swingarm, the subframe under the seat.
      k.finish(F.Steel).with([px, py, 0.126], () => {
        k.turn([[0, 0], [0, 0.016], [0.006, 0.015], [0.006, 0]], "z", 6);
        k.with([0, 0, -0.002], () => k.cyl(0.0195, 0.004, "z"));
      });
      k.finish(F.Black);
      const rear: Vec3 = [tail + 0.16, sy - 0.035, 0.062];
      k.tube([[px + 0.07, py + 0.235, 0.118], [px - 0.08, sy - 0.075, 0.116], rear], 0.0115, 0.08);
      k.tube([[px - 0.012, py + 0.085, 0.113], [px - 0.13, sy - 0.13, 0.112], [tail + 0.24, sy - 0.05, 0.078]], 0.0105, 0.05);
      rodOf(k, [px - 0.1, sy - 0.118, 0.112], [px - 0.13, sy - 0.07, 0.112], 0.008);
      for (const p of [[px + 0.07, py + 0.225, 0.126], [px - 0.012, py + 0.09, 0.122]] as Vec3[]) k.finish(F.Steel).with(p, () => k.bolt(0.007, "z"));
    }, [0, 0, 0], [1, 1, s]);
  }
  // Cross members: behind the head, over and under the pivot, at the tail.
  k.finish(kind === "beams" ? F.Cast : F.Black);
  for (const [x, y, z, q] of [[px + 0.012, py + 0.082, 0.1, 0.015], [px + 0.012, py - 0.066, 0.1, 0.012], [px - 0.1, sy - 0.074, 0.11, 0.009], [tail + 0.17, sy - 0.037, 0.06, 0.009]] as const) rodOf(k, [x, y, z], [x, y, -z], q);
  // The knot of the steering head.
  const mid = mix(HB, HT, 0.5);
  k.finish(main);
  for (const s of [1, -1]) sweep(k, [[mid[0], mid[1], s * 0.016], [mid[0] - 0.03, mid[1] - 0.004, s * 0.03], [HT[0] - 0.09, HT[1] - 0.09, s * 0.056]], (t) => [lerp(0.058, 0.036, t), lerp(0.012, 0.011, t)], 3, 10, 22);
}

// --- Swingarm and shocks ------------------------------------------------------------

function swingarm(k: Kit, m: MotoMarks, s: number): void {
  const { px, py, rx, rr, armZ, style } = m;
  const cast = style !== "cruiser";
  const L = px - rx;
  k.finish(cast ? F.Alu : F.Black);
  // Arched over the exhaust on the right, straight past the chain.
  const lift = style === "sport" || style === "naked" ? 0.022 : 0.008;
  const at = (t: number, up = 0): Vec3 => [px - L * t, lerp(py, rr, t) + up + (t > 0 && t < 1 ? lift * Math.sin(Math.PI * t) : 0), s * armZ];
  sweep(k, [at(-0.03), at(0.25), at(0.55), at(0.82), at(0.95)], (t) => [cast ? 0.027 + 0.016 * Math.sin(Math.PI * Math.min(1, t * 1.4)) - 0.006 * t : 0.022, 0.0155], cast ? 4.5 : 3, 30, 30);
  k.finish(cast ? F.Cast : F.Black).with([px, py, s * armZ], () => k.cyl(0.036, 0.042, "z", 0.036, 0.004));
  k.finish(F.Rubber);
  for (const d of [1, -1]) k.with([px, py, s * armZ + d * 0.022], () => k.ring(0.03, 0.016, 0.003, "z"));
  // The end piece: the slot of the axle, the chain adjuster, the nut.
  k.with([rx, rr, s * armZ], () => {
    k.finish(cast ? F.Alu : F.Black).plate(outline([[-0.062, -0.022], [0.05, -0.03], [0.05, 0.03], [-0.062, 0.022]], 0.01), 0.031, "z", 0.003, [outline([[-0.03, -0.0125], [0.03, -0.0125], [0.03, 0.0125], [-0.03, 0.0125]], 0.0124)]);
    k.finish(F.Alu).with([0, 0, s * 0.017], () => k.box(0.036, 0.034, 0.006, 0.002));
    k.finish(F.Steel).with([0, 0, s * 0.02], () => k.turn([[0, 0], [0, 0.0165], [0.012, 0.0155], [0.012, 0.008], [0, 0.008]], "z", 6), s < 0 ? [0, Math.PI, 0] : [0, 0, 0]);
    k.with([-0.062, 0, 0], () => k.bolt(0.0055, "x"), [0, 0, Math.PI]);
  });
  if (s > 0 && m.discR > 0) {
    // The slider the chain runs over.
    k.finish(F.Black);
    sweep(k, [at(-0.02, 0.026), at(0.15, 0.036), at(0.34, 0.037)].map((p): Vec3 => [p[0], p[1], m.chainZ + 0.01]), () => [0.005, 0.017], 4, 12, 16);
  }
  if (s < 0) {
    // The pivot tube and the bridge ahead of the tyre.
    k.finish(cast ? F.Cast : F.Black);
    rodOf(k, [px, py, armZ], [px, py, -armZ], 0.021);
    const x = Math.max(rx + rr + 0.035, px - 0.155);
    const t = (px - x) / L;
    const y = at(t)[1];
    sweep(k, [[x, y, -armZ], [x + 0.008, y, -armZ * 0.4], [x + 0.008, y, armZ * 0.4], [x, y, armZ]].map((p) => p as Vec3), () => [0.018, 0.03], 3.2, 14, 24);
  }
}

// Along x, its upper end at +x.
function shock(k: Kit, part: Part, m: MotoMarks): void {
  const h = part.size[0] / 2;
  const single = part.id === "shock";
  const R = part.size[1] / 2;
  const rod = R * 0.2;
  // Eyes with their rubber bushes.
  for (const e of [1, -1]) k.with([e * (h - 0.013), 0, 0], () => {
    k.finish(F.Cast).cyl(0.0165, single ? 0.03 : 0.026, "z", 0.0165, 0.002);
    k.finish(F.Rubber).cyl(0.0125, single ? 0.034 : 0.03, "z");
    k.finish(F.Steel).cyl(0.007, single ? 0.06 : 0.044, "z");
  });
  const top = h - 0.026;
  const low = -h + 0.026;
  const [a, b] = [low + 0.016, top - 0.05];
  k.finish(F.Chrome).with([(low + 0.09) / 2, 0, 0], () => k.cyl(rod, 0.09 - low + 0.02, "x"));
  k.finish(F.Cast).turn([[low - 0.004, 0], [low - 0.004, R * 0.5], [low + 0.006, R * 0.98], [a, R * 0.98], [a, 0]], "x");
  // The damper, its thread and the two rings that load the spring.
  k.finish(F.Alu).turn([[a + (b - a) * 0.42, 0], [a + (b - a) * 0.42, R * 0.52], [a + (b - a) * 0.44, R * 0.56], [top, R * 0.56], [top + 0.006, R * 0.4], [top + 0.006, 0]], "x");
  for (let i = 0; i < 7; i++) k.with([b + 0.008 + i * 0.0042, 0, 0], () => k.ring(R * 0.6, R * 0.5, 0.0022, "x"));
  for (const x of [b + 0.003, b + 0.013]) k.finish(F.Black).with([x, 0, 0], () => k.plate(gear(R, R * 0.12, 10), 0.007, "x", 0.001));
  k.finish(F.Black).with([a + 0.012, 0, 0], () => k.cyl(R * 0.36, 0.022, "x", R * 0.3));
  const wire = R * 0.15;
  k.finish(m.style === "cruiser" || m.scooter ? F.Chrome : F.Red).with([(a + b) / 2, 0, 0], () => k.spring(R - wire, wire, single ? 6.5 : 9, b - a - wire * 1.2, "x"));
  if (single) {
    // The gas reservoir on its hose and the knob for the preload.
    k.with([top - 0.02, -R * 0.2, -0.062], () => {
      k.finish(F.Alu).cyl(0.019, 0.082, "x", 0.019, 0.003);
      k.finish(F.Black).with([-0.046, 0, 0], () => k.cyl(0.0175, 0.012, "x"));
      for (const x of [0.02, -0.018]) k.with([x, 0, 0], () => k.ring(0.021, 0.0185, 0.007, "x"));
    });
    k.finish(F.Alu).with([top + 0.0, 0, -0.03], () => k.box(0.018, 0.018, 0.05, 0.004));
  }
}

// --- Seat ----------------------------------------------------------------------------

function cushion(k: Kit, x0: number, x1: number, top: (x: number) => number, half: (x: number) => number, thick: number, seams: number[]): void {
  const n = Math.round(74 * Math.max(0.55, k.quality));
  const q = Math.round(36 * Math.max(0.6, k.quality));
  const rows: Vec3[][] = [];
  for (let i = 0; i <= n; i++) {
    // Closer together at both ends, which close like a pillow.
    const u = 0.5 - 0.5 * Math.cos((Math.PI * i) / n);
    const x = lerp(x0, x1, u);
    const end = Math.max(0.12, (1 - (2 * u - 1) ** 14) ** 0.5);
    const seam = Math.max(0, ...seams.map((s) => Math.exp(-(((x - s) / 0.0055) ** 2))));
    const h = half(x) * (0.72 + 0.28 * end) - 0.0015 * seam;
    const t = thick * end - 0.0045 * seam;
    const y = top(x) - thick;
    rows.push(Array.from({ length: q }, (_, j): Vec3 => {
      const w = (j / q) * TAU;
      const [c, s] = [Math.cos(w), Math.sin(w)];
      const g = (Math.abs(c) ** 3.4 + Math.abs(s) ** 3.4) ** (-1 / 3.4);
      return [x, y + (s > 0 ? s * g * t : s * g * 0.018), c * g * h * (s < 0 ? 0.97 : 1)];
    }));
  }
  k.finish(F.Leather);
  surface(k, rows, { closed: true, caps: true });
  // The welt round the edge of the cover.
  k.finish(F.Black);
  for (const s of [1, -1]) {
    const line = Array.from({ length: 25 }, (_, i): Vec3 => {
      const x = lerp(x0, x1, 0.03 + (0.94 * i) / 24);
      const u = 0.03 + (0.94 * i) / 24;
      const v = Math.acos(1 - 2 * u) / Math.PI;
      const uu = 0.5 - 0.5 * Math.cos(Math.PI * v);
      const end = Math.max(0.12, (1 - (2 * uu - 1) ** 14) ** 0.5);
      return [x, top(x) - thick, s * half(x) * (0.72 + 0.28 * end)];
    });
    k.tube(line, 0.0028, 0);
  }
}

// How high the seat is along the bike, over the rider's seat.
export function seatLine(m: MotoMarks): { front: number; rear: number; step: number; top: (x: number) => number; half: (x: number) => number } {
  const rear = m.style === "cruiser" ? m.px - 0.2 : m.tail + (m.scooter ? 0.1 : 0.13);
  const front = m.scooter ? m.HT[0] - 0.46 : m.tankRear + 0.06;
  const step = m.style === "cruiser" ? rear : lerp(rear, front, m.style === "sport" ? 0.4 : 0.46);
  const rise = { naked: 0.07, sport: 0.12, touring: 0.06, enduro: 0.045, cruiser: 0.06, scooter: 0.06 }[m.style];
  const s = m.seat;
  const top = m.style === "cruiser"
    ? stroke([[rear, s + 0.07], [rear + 0.07, s + 0.015], [front - 0.12, s + 0.0], [front, s + 0.045]], 0.06)
    : stroke([[rear, s + rise + 0.012], [step - 0.04, s + rise - 0.006], [step + 0.04, s + 0.012], [front - 0.13, s], [front, s + 0.05]], 0.05);
  const w = { naked: 0.142, sport: 0.125, touring: 0.17, enduro: 0.145, cruiser: 0.175, scooter: 0.17 }[m.style];
  const back = m.style === "sport" ? 0.07 : m.style === "naked" ? 0.09 : m.style === "cruiser" ? w * 0.8 : 0.125;
  const half = stroke([[rear, back], [step, m.style === "cruiser" ? w : lerp(back, w, 0.6)], [lerp(step, front, 0.35), w], [front, m.style === "cruiser" ? 0.1 : 0.078]], 0.12);
  return { front, rear, step, top, half };
}

function seat(k: Kit, m: MotoMarks): void {
  const line = seatLine(m);
  const { front, rear, step } = line;
  if (m.style === "naked" || m.style === "sport") {
    // Two cushions, the passenger's on its own.
    cushion(k, step + 0.012, front, line.top, line.half, 0.058, [lerp(step, front, 0.3), lerp(step, front, 0.38)]);
    cushion(k, rear, step - 0.012, line.top, line.half, 0.05, [lerp(rear, step, 0.5)]);
  } else {
    const seams = m.style === "cruiser" ? [0.2, 0.36, 0.52, 0.68, 0.84] : [0.22, 0.44, 0.5, 0.8];
    cushion(k, rear, front, line.top, line.half, 0.062, seams.map((t) => lerp(rear, front, t)));
  }
}

function pillion(k: Kit, part: Part): void {
  const [x, y] = part.center;
  const [L, H, W] = part.size;
  const top = stroke([[x - L / 2, y + H / 2 + 0.018], [x, y + H / 2], [x + L / 2, y + H / 2 + 0.006]], 0.08);
  cushion(k, x - L / 2, x + L / 2, top, (q) => (W / 2) * (0.82 + 0.18 * ((q - x + L / 2) / L)), H * 0.8, [x - L * 0.16, x + L * 0.16]);
}

// --- Handlebar -----------------------------------------------------------------------

// The frame of the left hand: z along the bar outwards, 0 at its end.
function hand(m: MotoMarks): { at: Vec3; yaw: number; pitch: number; point: (p: Vec3) => Vec3 } {
  const at = m.bar;
  const from: Vec3 = m.st.clipOns ? [m.HT[0] + 0.02, m.HT[1] - 0.03, m.forkZ] : [m.HT[0] - 0.02, at[1] - 0.02, 0.16];
  const d = new THREE.Vector3(at[0] - from[0], at[1] - from[1], at[2] - from[2]).normalize();
  const [yaw, pitch] = [Math.atan2(d.x, d.z), -Math.asin(d.y)];
  const matrix = new THREE.Matrix4().makeRotationY(yaw).multiply(new THREE.Matrix4().makeRotationX(pitch)).setPosition(...at);
  return { at, yaw, pitch, point: (p) => new THREE.Vector3(...p).applyMatrix4(matrix).toArray() };
}
const inHand = (k: Kit, m: MotoMarks, build: () => void) => {
  const h = hand(m);
  k.with(h.at, () => k.with([0, 0, 0], build, [h.pitch, 0, 0]), [0, h.yaw, 0]);
};

function grip(k: Kit, m: MotoMarks): void {
  inHand(k, m, () => {
    const profile: P2[] = [[-0.122, 0.0125], [-0.122, 0.021], [-0.118, 0.022], [-0.114, 0.018]];
    // Ribs as far as the hand lies on it.
    const n = 17;
    for (let i = 0; i < n; i++) {
      const z = -0.11 + (0.1 * i) / n;
      profile.push([z, 0.0165], [z + 0.0008, 0.0178], [z + 0.0036, 0.0178], [z + 0.0044, 0.0165]);
    }
    profile.push([-0.006, 0.018], [-0.001, 0.0175], [0, 0.0125]);
    k.finish(F.Rubber).turn(profile, "z", Math.round(24 * Math.max(0.6, k.quality)));
    k.finish(F.Alu).turn([[0.001, 0], [0.001, 0.0165], [0.02, 0.0175], [0.026, 0.0155], [0.026, 0.006], [0.022, 0.005], [0.022, 0]], "z");
  });
}

function handlebar(k: Kit, tube: Tube, m: MotoMarks): void {
  const h = hand(m);
  k.finish(m.style === "cruiser" ? F.Chrome : F.Black);
  if (m.st.clipOns) {
    for (const s of [1, -1]) rodOf(k, flip([m.HT[0] + 0.03, m.HT[1] - 0.034, m.forkZ + 0.03], s), flip(h.at, s), 0.011);
  } else {
    k.tube(tube.points, 0.011, 0.06);
    // The pad or cross bar of the tall ones.
    if (m.style === "enduro") k.finish(F.Black).with([m.HT[0] + 0.01, m.HT[1] + 0.083, 0], () => k.box(0.05, 0.014, 0.16, 0.006));
  }
  for (const s of [1, -1]) {
    k.with([0, 0, 0], () => inHand(k, m, () => {
      const right = s < 0;
      // The switches beside the grip.
      k.finish(F.Black).with([0.002, 0, -0.147], () => {
        k.with([0, 0, 0], () => k.cyl(0.021, 0.042, "z", 0.021, 0.004));
        k.with([-0.012, 0.002, 0], () => k.box(0.03, 0.04, 0.04, 0.008));
        k.finish(right ? F.Red : F.Steel).with([-0.028, 0.011, 0.004], () => k.box(0.005, 0.01, 0.018, 0.0015));
        k.finish(F.Orange).with([-0.028, -0.006, -0.006], () => k.box(0.005, 0.008, 0.01, 0.0015));
        k.finish(F.Light).with([-0.028, -0.006, 0.01], () => k.box(0.004, 0.007, 0.01, 0.0012));
        k.finish(F.Black).with([0.022, 0.004, 0], () => k.box(0.012, 0.018, 0.022, 0.004));
      });
      // The lever in its clamp, the brake cylinder with its pot.
      k.with([0, 0, -0.186], () => {
        k.finish(F.Black).ring(0.0185, 0.0108, 0.02, "z");
        k.with([0.021, 0.001, 0.004], () => k.box(0.03, 0.02, 0.028, 0.005));
        k.finish(F.Steel).with([0.031, 0.011, 0.01], () => k.bolt(0.0038, "y"));
        k.with([-0.0155, 0, 0], () => k.bolt(0.003, "x"), [0, 0, Math.PI]);
        if (right || m.style === "sport" || m.style === "touring") {
          k.finish(F.Black).with([0.026, -0.001, -0.022], () => k.cyl(0.0105, 0.05, "z"));
          k.finish(right ? F.Light : F.Black).with([0.028, 0.034, -0.02], () => k.cyl(0.0185, 0.034, "y", 0.0195, 0.002));
          k.finish(F.Black).with([0.028, 0.054, -0.02], () => k.cyl(0.0205, 0.008, "y"));
          k.with([0.028, 0.012, -0.02], () => k.cyl(0.007, 0.016, "y"));
        } else {
          k.finish(F.Alu).with([0.028, 0, -0.03], () => k.cyl(0.0085, 0.026, "z"));
          k.finish(F.Black).with([0.028, 0, -0.018], () => k.plate(gear(0.0115, 0.0015, 14), 0.006, "z", 0.0005));
        }
      });
      k.finish(m.style === "cruiser" ? F.Chrome : F.Alu);
      sweep(k, [[0.03, 0, -0.178], [0.052, -0.001, -0.15], [0.06, -0.003, -0.1], [0.057, -0.004, -0.05], [0.05, -0.004, -0.014]], (t) => [lerp(0.0085, 0.0058, t), lerp(0.006, 0.0042, t)], 2.6, 22, 14);
      k.with([0.05, -0.004, -0.01], () => k.sphere(0.0066));
      if (m.style !== "sport") mirror(k, m);
      if (m.style === "enduro") handGuard(k);
    }), [0, 0, 0], [1, 1, s]);
    // The hose of the front brake down to its caliper; clutch cable left.
    const start = flip(h.point([0.028, -0.002, s < 0 ? -0.236 : -0.225]), s);
    const z = s * Math.min(0.045, m.forkZ * 0.5);
    k.finish(F.Rubber).tube([start, [m.HT[0] + 0.095, m.HT[1] + 0.045, start[2] * 0.72], [m.HT[0] + 0.105, m.HT[1] - 0.05, z * 1.2], [m.HB[0] + 0.085, m.HB[1] + 0.03, z], [m.HB[0] + 0.062, m.HB[1] - 0.012, z * 0.3]], 0.0042, 0.05);
  }
  // From the splitter to the calipers behind the legs.
  const { bottom } = forkMarks(m);
  atFork(k, m, () => {
    for (const s of m.st.frontDiscs === 2 ? [1, -1] : [-1]) {
      const zz = s * m.forkZ;
      k.finish(F.Rubber).tube([[0.034, bottom - 0.012, s * 0.01], [0.037, bottom - 0.07, zz * 0.6], [0.006, bottom - 0.13, zz + s * 0.031], [-0.02, 0.24, zz + s * 0.03], [-0.058, 0.185, zz + s * 0.004], [-0.083, 0.136, s * (m.discF + 0.018)]], 0.0038, 0.05);
      k.finish(F.Black).with([0, bottom - 0.15, zz], () => k.ring(0.03, 0.026, 0.008, "y"));
    }
  });
}

// A curved shield before the hand, held at the end of the bar.
function handGuard(k: Kit): void {
  const rows = Array.from({ length: 19 }, (_, i): Vec3[] => {
    const t = i / 18;
    const z = lerp(-0.2, 0.02, t);
    const x = 0.095 - 0.075 * Math.max(0, (t - 0.55) / 0.45) ** 2.2 - 0.02 * (1 - t) ** 2;
    const h = 0.05 * (1 - 0.5 * Math.abs(2 * t - 0.8) ** 2.4);
    const line = (out: number): Vec3[] => Array.from({ length: 11 }, (_, j): Vec3 => {
      const u = -1 + j / 5;
      return [x + out - 0.018 * u * u + (u > 0 ? 0.008 * u : 0), 0.012 + u * h, z];
    });
    return [...line(0.002), ...line(-0.002).reverse()];
  });
  k.finish(F.Black);
  surface(k, rows, { closed: true, caps: true });
  k.finish(F.Alu).tube([[0, 0, 0.016], [0.03, 0.0, 0.016], [0.086, 0.004, -0.03], [0.092, 0.004, -0.13], [0.07, 0.002, -0.2], [0.02, 0, -0.215]], 0.0055, 0.04);
}

// The back of a mirror, smaller towards the front.
export function bowl(k: Kit, shape: P2[]): void {
  const rows = [[0, 1], [0.006, 1.03], [0.012, 1.0], [0.019, 0.9], [0.025, 0.74], [0.029, 0.5], [0.0305, 0.22]].map(([x, g]) => shape.map(([z, y]): Vec3 => [x!, y * g!, z * g!]));
  surface(k, rows, { closed: true, caps: true });
}

function mirror(k: Kit, m: MotoMarks): void {
  const round = m.style === "cruiser" || m.style === "naked";
  const out = m.scooter ? 0.02 : 0.03;
  const at: Vec3 = [0.02, 0.165, out];
  k.finish(F.Black).tube([[0.008, 0.012, -0.188], [0.012, 0.07, -0.16], [0.03, 0.135, -0.05], [at[0] + 0.012, at[1], at[2] - 0.02]], 0.0052, 0.05);
  k.with([0.008, 0.016, -0.188], () => k.cyl(0.0085, 0.018, "y"));
  k.with(at, () => {
    const shape = round ? circle(0.052, 40) : outline([[-0.072, -0.03], [0.06, -0.038], [0.075, 0.022], [-0.058, 0.04]], 0.026);
    bowl(k, shape);
    k.finish(F.Chrome).with([-0.0005, 0, 0], () => k.plate(shape.map(([z, y]): P2 => [z * 0.93, y * 0.93]), 0.002, "x", 0));
  }, [0, 0.12, 0.05]);
}

// --- Feet ----------------------------------------------------------------------------

function footrest(k: Kit, part: Part, m: MotoMarks, side: number): void {
  const [x, y] = part.center;
  const z = Math.abs(part.center[2]);
  const half = part.size[0] / 2;
  k.with([x, y, 0], () => {
    // The peg: milled teeth or a rubber on a steel core.
    if (m.style === "enduro") {
      k.finish(F.Steel).with([0, 0, z], () => {
        for (const d of [0.021, -0.021]) k.with([d, 0, 0], () => k.plate(Array.from({ length: 22 }, (_, i): P2 => [lerp(-half, half, i / 21), i % 2 ? 0.012 : 0.006]).concat([[half, -0.008], [-half, -0.008]]), 0.005, "x", 0.0006));
        for (let i = 0; i < 4; i++) k.with([0, -0.002, lerp(-half, half, (i + 0.5) / 4)], () => k.box(0.044, 0.01, 0.005, 0.001));
      });
    } else {
      k.finish(F.Steel).with([0, 0, z], () => k.cyl(0.0085, half * 2, "z"));
      k.finish(F.Rubber).with([0, 0, z + 0.004], () => {
        k.box(0.026, 0.017, half * 1.75, 0.006);
        for (let i = 0; i < 7; i++) k.with([0, 0.0085, (i - 3) * half * 0.23], () => k.box(0.02, 0.004, 0.005, 0.001));
      });
    }
    k.finish(F.Steel).with([0, 0, z - half - 0.004], () => k.box(0.022, 0.024, 0.016, 0.004));
    const base = z - half - 0.014;
    if (m.style === "cruiser") {
      // Far ahead, on an arm from the frame.
      k.finish(F.Black);
      sweep(k, [[-0.005, 0, base], [-0.045, 0.006, base - 0.02], [-0.09, 0.01, Math.min(base - 0.04, 0.115)]], () => [0.017, 0.011], 3, 10, 18);
    } else {
      // The plate that carries it, open where it can be, bolted to the frame.
      const w = m.px - x;
      const top = m.py - y;
      k.finish(F.Alu).with([0, 0, base], () => k.plate(outline([[-0.028, -0.026], [0.024, -0.026], [0.05 + w, 0.05], [0.055 + w, top + 0.078], [0.02 + w, top + 0.092], [-0.05 + w, 0.075], [-0.052, 0.02]], 0.014), 0.01, "z", 0.002, [outline([[-0.022, 0.016], [0.012, 0.0], [0.03 + w, 0.056], [0.012 + w, top + 0.05]], 0.008)]));
      for (const [bx, by] of [[0.038 + w, top + 0.068], [-0.03 + w, 0.064]] as const) {
        k.finish(F.Black).with([bx, by, base - 0.02], () => k.cyl(0.009, 0.034, "z"));
        k.finish(F.Steel).with([bx, by, base + 0.005], () => k.bolt(0.0055, "z"));
      }
    }
    // The pedal: gears on the left, rear brake on the right.
    const toe: Vec3 = [0.125, side > 0 ? 0.004 : -0.008, z - 0.022];
    k.finish(F.Alu);
    sweep(k, [[0.004, -0.018, base + 0.014], [0.05, -0.024, base + 0.016], [0.1, -0.012, base + 0.016], [toe[0], toe[1], base + 0.018]], (t) => [lerp(0.009, 0.0065, t), 0.0045], 3, 16, 14);
    if (side > 0) k.finish(F.Rubber).with([toe[0], toe[1], toe[2]], () => k.cyl(0.0085, 0.044, "z"));
    else k.finish(F.Steel).with([toe[0] + 0.005, toe[1] + 0.003, toe[2]], () => k.box(0.034, 0.007, 0.036, 0.002));
    k.finish(F.Steel).with([0.004, -0.018, base + 0.02], () => k.bolt(0.006, "z"));
    if (side < 0) {
      // The cylinder of the rear brake with its pot.
      k.finish(F.Black).with([-0.052, 0.012, base - 0.012], () => {
        k.cyl(0.011, 0.07, "y");
        k.with([-0.004, 0.07, -0.006], () => k.cyl(0.0155, 0.034, "y"));
      });
    } else if (m.style !== "cruiser") {
      // The side stand, folded up along the frame.
      k.finish(F.Black).tube([[0.03, -0.055, base - 0.035], [-0.12, -0.075, base - 0.012], [-0.225, -0.07, base + 0.008]], 0.0095, 0.06);
      k.with([-0.232, -0.069, base + 0.012], () => k.box(0.046, 0.007, 0.04, 0.003));
      k.finish(F.Cast).with([0.034, -0.045, base - 0.036], () => k.box(0.042, 0.046, 0.02, 0.005));
      k.finish(F.Steel).with([-0.035, -0.052, base - 0.012], () => k.spring(0.0065, 0.0013, 12, 0.095, "x"));
    }
  });
}

// --- Lamps and instruments -----------------------------------------------------------

// Where the reflectors sit: one round bowl, or a pair behind the fairing.
export function lampEyes(m: MotoMarks): { round: boolean; eyes: [y: number, z: number, r: number][]; x: number } {
  const [x, y] = m.lamp;
  if (m.style === "naked" || m.style === "cruiser") return { round: true, x, eyes: [[y, 0, m.style === "cruiser" ? 0.085 : 0.08]] };
  if (m.style === "sport") return { round: false, x, eyes: [[y, 0.088, 0.03]] };
  if (m.style === "touring") return { round: false, x, eyes: [[y, 0.075, 0.038]] };
  if (m.style === "enduro") return { round: false, x, eyes: [[y, 0.042, 0.034]] };
  return { round: false, x, eyes: [[y, 0.055, 0.036]] };
}

function projector(k: Kit, r: number): void {
  k.finish(F.Black).turn([[-0.03, 0], [-0.03, r * 0.5], [-0.018, r * 0.95], [0.004, r * 1.12], [0.01, r * 1.12], [0.01, r * 0.98]], "x");
  k.finish(F.Chrome).turn([[0.01, r * 1.0], [0.002, r * 0.9], [-0.004, r * 0.72], [-0.004, r * 0.62]], "x");
  k.finish(F.Light).turn([[-0.006, r * 0.66], [0.004, r * 0.6], [0.011, r * 0.4], [0.0145, r * 0.18], [0.015, 0]], "x");
}

function headlight(k: Kit, m: MotoMarks): void {
  const { round, eyes, x } = lampEyes(m);
  if (round) {
    const r = eyes[0]![2];
    k.with([x, m.lamp[1], 0], () => {
      // The bowl, its rim, the faceted reflector with the bulb hood, the ring
      // of daylight LEDs.
      k.finish(F.Black).turn([[-0.075, 0], [-0.074, r * 0.3], [-0.06, r * 0.62], [-0.03, r * 0.92], [0.01, r * 1.02], [0.02, r * 1.02]], "x");
      k.finish(F.Chrome).turn([[0.02, r * 1.0], [0.018, r * 1.055], [0.026, r * 1.075], [0.036, r * 1.05], [0.037, r * 0.975], [0.026, r * 0.96]], "x");
      k.turn([[0.022, r * 0.965], [0.006, r * 0.88], [-0.018, r * 0.68], [-0.036, r * 0.42], [-0.044, r * 0.2], [-0.044, 0]], "x", k.quality < 0.7 ? 20 : 32);
      k.finish(F.Light).with([0.016, 0, 0], () => k.torus(r * 0.86, r * 0.045, "x"));
      k.finish(F.Black).with([0, 0, 0], () => k.box(0.012, 0.012, r * 1.7, 0.003));
      k.with([0.004, 0, 0], () => projector(k, r * 0.42));
      // The ears that hold it on the fork.
      for (const s of [1, -1]) {
        k.finish(F.Black);
        const to: Vec3 = [m.HT[0] + 0.06 - x, 0.0, s * (m.forkZ - 0.004)];
        sweep(k, [[-0.012, 0, s * r * 0.98], [-0.045, 0.004, s * (r + 0.008)], to], () => [0.017, 0.004], 4, 12, 14);
        k.finish(F.Steel).with([-0.012, 0, s * (r + 0.004)], () => k.bolt(0.006, "z"), s < 0 ? [0, Math.PI, 0] : [0, 0, 0]);
      }
    });
    return;
  }
  for (const s of [1, -1]) for (const [y, z, r] of eyes) {
    k.with([x - 0.02, y, s * z], () => {
      projector(k, r);
      k.finish(F.Black).with([-0.044, 0, 0], () => k.cyl(r * 0.62, 0.03, "x"));
      for (let i = 0; i < 6; i++) k.with([-0.036 - i * 0.004, 0, 0], () => k.box(0.0014, r * 1.5, r * 1.5, 0));
    }, [0, -s * 0.08, 0]);
    // The daylight strip over each eye.
    k.finish(F.Light).tube([[x - 0.02, y + r * 1.25, s * (z - r * 1.1)], [x - 0.026, y + r * 1.42, s * z], [x - 0.046, y + r * 1.5, s * (z + r * 1.4)]], 0.0036, 0.03);
  }
  // One carrier behind both, on the head of the frame.
  const [y, z] = eyes[0]!;
  k.finish(F.Black).with([x - 0.072, y, 0], () => k.box(0.012, 0.05, 2 * z + 0.05, 0.004));
  for (const s of [1, -1]) k.tube([[x - 0.074, y + 0.012, s * 0.035], [m.HT[0] + 0.09, m.HT[1] - 0.06, s * 0.05], [m.HT[0] + 0.0, m.HT[1] - 0.1, s * 0.034]], 0.0065, 0.05);
}

// Slim, on a short stalk; ahead: which way it shines.
function indicator(k: Kit, at: Vec3, ahead: number): void {
  k.with(at, () => {
    const rows = [[-0.044, 0.5], [-0.036, 0.82], [0, 1], [0.03, 0.86], [0.044, 0.35]].map(([z, g]): Vec3[] => circle(1, 20).map(([a, b]): Vec3 => [a * 0.021 * g! - ahead * 0.004, b * 0.0135 * g!, z!]));
    k.finish(F.Black);
    surface(k, rows, { closed: true, caps: true });
    k.finish(F.Orange).with([ahead * 0.012, 0, 0.002], () => k.box(0.015, 0.0155, 0.066, 0.005));
    k.finish(F.Rubber).with([0, 0, -0.05], () => k.cyl(0.0075, 0.024, "z", 0.006));
  });
}

function tailLight(k: Kit, part: Part, m: MotoMarks): void {
  const [X, Y, Z] = part.size;
  const w = Z / 2;
  // A curved bar of light over a row of small chambers.
  k.finish(F.Black).with([0.012, 0, 0], () => k.box(X * 0.5, Y * 0.9, Z * 0.94, 0.006));
  // Its foot on the mudguard.
  if (m.style === "cruiser") k.with([0.034, -0.004, 0], () => k.box(0.05, Y * 0.7, Z * 0.42, 0.008));
  k.finish(F.Red);
  const bar = (y: number, r: number) => k.tube(Array.from({ length: 13 }, (_, i): Vec3 => {
    const t = -1 + i / 6;
    return [-0.012 + 0.02 * t * t, y - 0.004 * t * t, t * w * 0.94];
  }), r, 0);
  bar(Y * 0.27, 0.0052);
  bar(-Y * 0.3, 0.0036);
  for (let i = 0; i < 9; i++) {
    const t = (i - 4) / 4;
    k.with([-0.005 + 0.016 * t * t, -0.001, t * w * 0.82], () => k.box(0.007, Y * 0.24, Z * 0.074, 0.0016));
  }
}

function numberPlate(k: Kit, part: Part, m: MotoMarks): void {
  const [x, y] = part.center;
  k.with([x, y, 0], () => k.with([0, 0, 0], () => {
    k.finish(F.Black).with([0.004, 0, 0], () => k.plate(outline([[-0.096, -0.088], [0.096, -0.088], [0.096, 0.092], [-0.096, 0.092]], 0.012), 0.005, "x"));
    k.finish(F.Light).with([-0.0005, 0, 0], () => k.plate(outline([[-0.09, -0.082], [0.09, -0.082], [0.09, 0.084], [-0.09, 0.084]], 0.008), 0.003, "x", 0.0006));
    k.finish(F.Steel);
    for (const s of [1, -1]) k.with([-0.002, 0.05, s * 0.055], () => k.bolt(0.0035, "x"), [0, 0, Math.PI]);
    k.finish(F.Black).with([-0.012, 0.1, 0], () => k.box(0.03, 0.012, 0.05, 0.004));
    k.finish(F.Red).with([-0.002, -0.093, 0], () => k.cyl(0.016, 0.006, "x"));
  }, [0, 0, part.tilt ?? 0]));
  // The carrier up to the tail or the mudguard, the indicators on it.
  k.finish(F.Black);
  const bar: Vec3 = [x + 0.03, y + 0.105, 0];
  rodOf(k, [bar[0], bar[1], 0.095], [bar[0], bar[1], -0.095], 0.0065);
  if (m.style === "cruiser") {
    const end: Vec3 = [m.rx - (m.rr + 0.03) * Math.cos(0.32), m.rr + (m.rr + 0.03) * Math.sin(0.32), 0];
    sweep(k, [[x + 0.012, y + 0.03, 0], [x + 0.03, y + 0.09, 0], end], () => [0.006, 0.03], 4, 10, 16);
  } else {
    const root: Vec3 = [m.tail + 0.17, m.seat - 0.045, 0];
    sweep(k, [[x + 0.012, y - 0.02, 0], [x + 0.03, y + 0.07, 0], [x + 0.045, y + 0.13, 0], root], (t) => [0.008 + 0.004 * t, lerp(0.03, 0.04, t)], 4, 18, 18);
  }
}

function dash(k: Kit, part: Part, m: MotoMarks): void {
  const [, H, W] = part.size;
  if (m.style === "cruiser") {
    // One round clock.
    k.finish(F.Chrome).turn([[0.02, 0], [0.018, 0.03], [0, 0.046], [-0.016, 0.05], [-0.02, 0.047], [-0.016, 0.043]], "x");
    k.finish(F.Black).with([-0.013, 0, 0], () => k.cyl(0.043, 0.004, "x"));
    k.finish(F.Light);
    for (let i = 0; i <= 10; i++) k.with([0, 0, 0], () => k.with([-0.0158, 0.036, 0], () => k.box(0.001, i % 5 ? 0.005 : 0.009, 0.0016, 0)), [-2.2 + i * 0.44, 0, 0]);
    k.finish(F.Red).with([0, 0, 0], () => k.with([-0.017, 0.014, 0], () => k.box(0.0012, 0.036, 0.0022, 0)), [0.9, 0, 0]);
    return;
  }
  k.finish(F.Black).with([0.004, 0, 0], () => k.box(0.018, H, W, 0.008));
  k.with([0.018, 0, 0], () => k.box(0.016, H * 0.7, W * 0.75, 0.005));
  // The screen: the arc of the engine speed, the gear, two lines of figures.
  const x = -0.0062;
  k.finish(F.Iron).with([x + 0.0008, 0, 0], () => k.plate(outline([[-W * 0.45, -H * 0.42], [W * 0.45, -H * 0.42], [W * 0.45, H * 0.42], [-W * 0.45, H * 0.42]], 0.006), 0.001, "x", 0));
  k.finish(F.Light);
  for (let i = 0; i < 15; i++) {
    const a = lerp(-1.25, 1.0, i / 14);
    if (i > 11) k.finish(F.Red);
    k.with([x, -H * 0.2 + Math.cos(a) * H * 0.5, Math.sin(a) * W * 0.36], () => k.box(0.001, 0.011, 0.0042, 0), [a, 0, 0]);
  }
  k.finish(F.Light);
  const seven = [[0, 0.011, 0.012, 0.0022], [0, 0, 0.012, 0.0022], [0, -0.011, 0.012, 0.0022], [0.006, 0.0055, 0.0022, 0.011], [-0.006, -0.0055, 0.0022, 0.011]] as const;
  for (const [z, y, a, b] of seven) k.with([x, -H * 0.12 + y, z], () => k.box(0.001, b, a, 0));
  for (const [y, z, w] of [[-0.3, 0.26, 0.16], [-0.3, -0.26, 0.16], [-0.12, 0.3, 0.1], [-0.12, -0.3, 0.1]] as const) k.with([x, H * y, W * z], () => k.box(0.001, 0.004, W * w, 0));
  // Warning lamps along the edge, the stay to the clamp.
  for (const [z, f] of [[0.4, F.Orange], [0.32, F.Orange], [-0.32, F.Red], [-0.4, F.Light]] as const) k.finish(f).with([x, H * 0.455, W * z], () => k.cyl(0.0024, 0.0012, "x"));
  k.finish(F.Black).tube([[0.02, 0, 0.03], [0.05, -0.03, 0.03], [0.05, -0.03, -0.03], [0.02, 0, -0.03]], 0.004, 0.02);
}

// --- Bash plate ----------------------------------------------------------------------

function bashPlate(k: Kit, part: Part): void {
  const [x, y] = part.center;
  const [L, , W] = part.size;
  // Along the bottom, up in front of the engine; both edges turned up.
  const path = stroke([[-L / 2, 0.0], [L * 0.24, -0.01], [L / 2 + 0.03, 0.15]], 0.09);
  const n = 26;
  const across = 25;
  const rows = Array.from({ length: n + 1 }, (_, i) => {
    const s = lerp(-L / 2, L / 2 + 0.03, i / n);
    const y0 = y + path(s);
    const slope = (path(s + 0.002) - path(s - 0.002)) / 0.004;
    const nl = Math.hypot(1, slope);
    const edge = (inner: number): Vec3[] => Array.from({ length: across }, (_, j) => {
      const t = -1 + (2 * j) / (across - 1);
      const up = 0.06 * Math.max(0, Math.abs(t) - 0.62) ** 1.5 * 6;
      // Beads pressed along it make it stiff.
      const bead = 0.004 * Math.max(step01(0.05, 0.03, Math.abs(Math.abs(t) - 0.24)), 0) * step01(0, 0.08, i / n) * step01(1, 0.92, i / n);
      return [x + s - (slope / nl) * inner, y0 + up + inner / nl - bead, (t * W) / 2 * (Math.abs(t) > 0.8 ? 0.985 : 1)];
    });
    return [...edge(0), ...edge(0.004).reverse()];
  });
  k.finish(F.Alu);
  surface(k, rows, { closed: true, caps: true, out: (p, i) => [0, p[1] - (y + path(lerp(-L / 2, L / 2 + 0.03, i / n)) + 0.002), 0] });
  k.finish(F.Black);
  for (const s of [-0.3, -0.14, 0.02]) for (const z of [0.05, -0.05]) k.with([x + L * s, y + path(L * s) - 0.0045, z], () => k.box(0.046, 0.003, 0.014, 0.001));
  k.finish(F.Steel);
  for (const s of [-0.42, 0.2]) for (const z of [1, -1]) k.with([x + L * s, y + path(L * s) - 0.001, z * W * 0.24], () => k.bolt(0.0055, "y"), [Math.PI, 0, 0]);
}

// --- Wheels --------------------------------------------------------------------------

const RIM = 0.735;

export function buildMotoWheel(k: Kit, w: Wheel, layout: CarLayout): boolean {
  if (!w.moto) return false;
  const m = marksOf(layout);
  const R = w.radius;
  const rim = R * RIM;
  const half = w.width / 2;
  tyre(k, R, rim, half, m.style === "enduro", w.front);
  // The rim: flanges, bead seats, the well in the middle.
  const bw = half * 0.76;
  const alu = w.moto.spokes === "wire" ? F.Black : m.style === "cruiser" ? F.Black : m.style === "sport" || m.style === "naked" ? F.Black : F.Alu;
  k.finish(alu).turn([
    [-bw, rim + 0.012], [-bw - 0.004, rim + 0.011], [-bw - 0.0045, rim + 0.002], [-bw - 0.001, rim - 0.008], [-bw * 0.62, rim - 0.013], [-bw * 0.45, rim - 0.026], [bw * 0.45, rim - 0.026], [bw * 0.62, rim - 0.013], [bw + 0.001, rim - 0.008], [bw + 0.0045, rim + 0.002], [bw + 0.004, rim + 0.011], [bw, rim + 0.012], [bw - 0.004, rim], [bw * 0.6, rim - 0.004], [-bw * 0.6, rim - 0.004], [-bw + 0.004, rim], [-bw, rim + 0.012],
  ], "z", k.quality < 0.7 ? 48 : 96);
  // The valve.
  k.with([0, 0, 0], () => k.with([rim - 0.026, 0, bw * 0.3], () => {
    k.finish(F.Rubber).cyl(0.0045, 0.022, "x");
    k.finish(F.Black).with([-0.015, 0, 0], () => k.cyl(0.0036, 0.012, "x"));
  }), [0, 0, 0.32]);
  if (w.moto.spokes === "wire") wire(k, rim - 0.026, half);
  else cast(k, rim - 0.022, half, m, alu, w.front);
  // The hollow axle through the feet of the fork or the ends of the arm.
  const reach = w.front ? m.forkZ + 0.022 : m.armZ + 0.018;
  k.finish(F.Steel).cyl(0.0095, 2 * reach, "z");
  const hub = Math.min(half * 0.82, 0.06);
  k.finish(F.Alu);
  for (const s of [1, -1]) k.with([0, 0, s * (hub + reach - 0.03) * 0.5], () => k.cyl(0.0155, Math.max(0.01, reach - 0.03 - hub), "z"));
  return true;
}

// Round across, with slanting grooves; on an enduro large blocks.
function tyre(k: Kit, R: number, rim: number, half: number, blocks: boolean, front: boolean): void {
  const low = k.quality < 0.7;
  const pitches = low ? (blocks ? 26 : 22) : blocks ? 34 : front ? 32 : 28;
  // Where the grid runs within one pitch, and how deep each side is there.
  const g = blocks ? 0.36 : 0.13;
  const e = blocks ? 0.05 : 0.025;
  const cols = low ? [0, e, g, g + e, 0.5, 0.5 + e, 0.5 + g, 0.5 + g + e] : [0, e, g / 2 + e / 2, g, g + e, 0.5 - (0.5 - g) / 2 + e / 2, 0.5, 0.5 + e, 0.5 + g / 2 + e / 2, 0.5 + g, 0.5 + g + e, 1 - (0.5 - g) / 2 + e / 2];
  const inA = (u: number) => u > e / 2 && u < g + e / 2;
  const inB = (u: number) => u > 0.5 + e / 2 && u < 0.5 + g + e / 2;
  const deep = blocks ? 0.0085 : 0.0042;
  // From one bead round to the other; the crown rounder in front.
  const shoulder = 1.32;
  const n = low ? 16 : 32;
  const H = R - rim;
  const rows: Vec3[][] = [];
  const at = (t: number): P2 => {
    // t -1..1: angle round the section.
    const a = t * shoulder * 1.22;
    if (Math.abs(a) <= shoulder) return [half * Math.sin(a), rim + H * 0.42 + H * 0.58 * Math.cos(a)];
    // The side wall leans back in to the bead.
    const q = (Math.abs(a) - shoulder) / (shoulder * 0.22);
    return [Math.sign(a) * half * lerp(Math.sin(shoulder), 0.77, q), lerp(rim + H * 0.42 + H * 0.58 * Math.cos(shoulder), rim + 0.002, q)];
  };
  const slant = blocks ? 0.0 : front ? 0.75 : -0.75;
  for (let i = 0; i <= n; i++) {
    const t = -1 + (2 * i) / n;
    const [z, r] = at(t);
    const s = Math.abs(t);
    // Lengthwise grooves between the blocks.
    const lane = blocks && (Math.abs(s - 0.2) < 0.03 || Math.abs(s - 0.5) < 0.03);
    const row: Vec3[] = [];
    for (let p = 0; p < pitches; p++) for (const u of cols) {
      const left = t > 0;
      let d = 0;
      if (blocks) d = s < 0.8 && (lane || (s < 0.2 || s > 0.5 ? inA(u) : inB(u))) ? deep : 0;
      else {
        const cut = left ? inA(u) : inB(u);
        d = cut && s > 0.1 && s < 0.7 ? deep * step01(0.08, 0.16, s) * step01(0.72, 0.6, s) : 0;
      }
      const a = ((p + u + slant * s * (blocks ? 0 : 1.5)) / pitches) * TAU;
      row.push([(r - d) * Math.cos(a), (r - d) * Math.sin(a), z]);
    }
    rows.push(row);
  }
  k.finish(F.Rubber);
  surface(k, rows, { closed: true, out: (p) => [p[0], p[1], p[2] * 2] });
  // Rings on the side wall.
  for (const s of [1, -1]) for (const q of [0.35, 0.7]) {
    const [z, r] = at(lerp(1 / 1.22, 1, q) * s);
    k.with([0, 0, z], () => k.torus(r, 0.0013, "z"));
  }
}

// Spokes and hub cast in one piece: five that fork, or a row of slim ones.
function cast(k: Kit, rim: number, half: number, m: MotoMarks, finish: Finish, front: boolean): void {
  const n = m.style === "cruiser" ? 9 : m.scooter ? 5 : 5;
  const fork = m.style !== "cruiser";
  const sector = Math.PI / n;
  const hub = front ? 0.032 : 0.042;
  const hh = Math.min(half * 0.78, 0.056);
  const cell = k.quality < 0.7 ? 0.0105 : 0.0068;
  const split = rim * 0.46;
  const f = (x: number, y: number, z: number) => {
    const r = Math.hypot(x, y);
    // One spoke stands for all of them.
    let a = Math.atan2(y, x) / (2 * sector);
    a = Math.abs((a - Math.round(a)) * 2 * sector);
    const [u, v] = [r * Math.cos(a), r * Math.sin(a)];
    let d: number;
    if (fork) {
      // Trunk, then two arms out to the rim.
      const end = rim + 0.01;
      const spread = sector * 0.56;
      const [ex, ey] = [end * Math.cos(spread), end * Math.sin(spread)];
      const t = Math.min(1, Math.max(0, ((u - split * 0.72) * (ex - split * 0.72) + v * ey) / ((ex - split * 0.72) ** 2 + ey ** 2)));
      const arm = Math.hypot(u - split * 0.72 - t * (ex - split * 0.72), v - t * ey) - lerp(0.0125, 0.0095, t);
      const q = Math.min(1, Math.max(0, u / (split * 0.72)));
      const trunk = Math.hypot(u - q * split * 0.72, v) - lerp(0.021, 0.0165, q);
      d = smin(arm, trunk, 0.012);
    } else {
      d = Math.max(v - lerp(0.0115, 0.008, r / rim), 0.02 - r);
    }
    // Deep at the hub, flat at the rim.
    const deep = lerp(Math.min(hh * 0.62, 0.026), 0.0125, Math.min(1, r / rim));
    const spoke = smax(d, z - deep, 0.0085);
    const core = smax(r - hub - 0.007 * step01(0, hh, z), z - hh, 0.005);
    const ring = smax(rim - 0.0085 - r, smax(r - rim - 0.012, z - half * 0.52, 0.004), 0.008);
    let all = smin(smin(spoke, core, 0.014), ring, 0.014);
    all = smax(all, 0.0135 - r, 0.002);
    return all;
  };
  const B = rim + 0.014;
  const skin = skinOf(f, [-B, -B, 0], [B, B, Math.max(hh, half * 0.52) + 0.012], cell);
  solid(k, skin, [[0, finish]]);
  // Bearings and seals in the hub, the bosses of the discs.
  k.finish(F.Steel);
  for (const s of [1, -1]) k.with([0, 0, s * (hh - 0.003)], () => k.ring(hub * 0.72, 0.0095, 0.008, "z"));
}

// Forty steel spokes, crossed, from the flanges of the hub to their nipples.
function wire(k: Kit, rim: number, half: number): void {
  const flange = Math.min(half * 0.8, 0.034);
  k.finish(F.Black).turn([[-flange - 0.008, 0.0], [-flange - 0.008, 0.03], [-flange - 0.004, 0.047], [-flange + 0.002, 0.047], [-flange + 0.006, 0.032], [-flange * 0.3, 0.025], [flange * 0.3, 0.025], [flange - 0.006, 0.032], [flange - 0.002, 0.047], [flange + 0.004, 0.047], [flange + 0.008, 0.03], [flange + 0.008, 0]], "z");
  const n = k.quality < 0.7 ? 28 : 40;
  for (let i = 0; i < n; i++) {
    const a = (i / n) * TAU;
    const s = i % 2 ? 1 : -1;
    const lean = (i % 4 < 2 ? 1 : -1) * 0.95;
    const from: Vec3 = [0.043 * Math.cos(a + lean), 0.043 * Math.sin(a + lean), s * flange];
    const to: Vec3 = [rim * Math.cos(a), rim * Math.sin(a), s * half * 0.2];
    k.finish(F.Chrome).tube([from, to], 0.0018, 0);
    k.finish(F.Brass).tube([mix(from, to, 0.93), to], 0.0032, 0);
  }
}

// --- Brakes --------------------------------------------------------------------------

export function buildMotoBrake(k: Kit, w: Wheel, layout: CarLayout): boolean {
  if (!w.moto) return false;
  const m = marksOf(layout);
  for (const d of w.moto.discs) {
    const z = w.front ? m.discF : m.discR;
    k.with([0, 0, 0], () => {
      k.with([0, 0, z], () => disc(k, d.radius, w.front));
      if (w.front) k.with([0, 0, 0], () => caliper(k, d.radius, z, m.style !== "cruiser" && !m.scooter ? 4 : 2, m), [0, 0, m.theta]);
      else rearCaliper(k, d.radius, z);
    }, [0, 0, 0], [1, 1, d.side]);
  }
  return true;
}

function disc(k: Kit, R: number, front: boolean): void {
  const low = k.quality < 0.7;
  const band = front ? 0.036 : 0.03;
  const inner = R - band;
  // The ring with its drillings in slanting rows.
  const groups = low ? 12 : 24;
  const holes: P2[][] = [circle(inner, 72)];
  for (let i = 0; i < groups; i++) for (let j = 0; j < 3; j++) {
    const a = ((i + j * 0.24) / groups) * TAU;
    const r = inner + band * (0.24 + 0.27 * j);
    holes.push(circle(0.0034, low ? 6 : 10, r * Math.cos(a), r * Math.sin(a)));
  }
  k.finish(F.Steel).plate(circle(R, 96), 0.005, "z", 0.0004, holes);
  // It floats on bobbins round the carrier.
  const n = front ? 10 : 6;
  const star: P2[] = [];
  for (let i = 0; i < n; i++) for (const [t, r] of [[-0.3, inner - 0.024], [-0.16, inner - 0.006], [0.16, inner - 0.006], [0.3, inner - 0.024]] as const) star.push([r * Math.cos(((i + t) / n) * TAU), r * Math.sin(((i + t) / n) * TAU)]);
  const bore = Math.min(0.034, inner * 0.45);
  const windows = Array.from({ length: 5 }, (_, i) => {
    const [a, b, r0, r1] = [((i + 0.17) / 5) * TAU, ((i + 0.83) / 5) * TAU, bore + 0.016, inner - 0.034];
    const pts: P2[] = [];
    for (let j = 0; j <= 6; j++) pts.push([r1 * Math.cos(lerp(a, b, j / 6)), r1 * Math.sin(lerp(a, b, j / 6))]);
    for (let j = 6; j >= 0; j--) pts.push([r0 * Math.cos(lerp(a, b, j / 6)), r0 * Math.sin(lerp(a, b, j / 6))]);
    return pts;
  });
  k.finish(F.Black).plate(outline(star, 0.004), 0.006, "z", 0.001, [circle(bore, 40), ...(inner - 0.034 > bore + 0.022 ? windows : [])]);
  k.finish(F.Alu);
  for (let i = 0; i < n; i++) k.with([(inner - 0.0005) * Math.cos((i / n) * TAU), (inner - 0.0005) * Math.sin((i / n) * TAU), 0], () => k.cyl(0.0068, 0.0085, "z"));
  k.finish(F.Steel);
  for (let i = 0; i < 5; i++) k.with([(bore + 0.008) * Math.cos((i / 5) * TAU), (bore + 0.008) * Math.sin((i / 5) * TAU), 0.003], () => k.bolt(0.0042, "z"));
  // The slotted ring the wheel speed is read from.
  if (!low) {
    const slots = Array.from({ length: 40 }, (_, i) => {
      const a = (i / 40) * TAU;
      return ([[-0.028, bore + 0.0035], [0.028, bore + 0.0035], [0.026, bore + 0.01], [-0.026, bore + 0.01]] as const).map(([q, r]): P2 => [r * Math.cos(a + q), r * Math.sin(a + q)]);
    });
    k.finish(F.Steel).with([0, 0, -0.006], () => k.plate(circle(bore + 0.013, 60), 0.0016, "z", 0, [circle(bore, 40), ...slots]));
  }
}

// Behind the leg of the fork, in its frame: two halves over the disc.
function caliper(k: Kit, R: number, z: number, pistons: number, m: MotoMarks): void {
  const r = R - 0.012;
  const a = Math.PI * 0.795;
  k.with([r * Math.cos(a), r * Math.sin(a), z], () => k.with([0, 0, 0], () => {
    body(k, 0.112, 0.056, 0.031, pistons, m.style === "sport" || m.style === "naked" ? F.Red : F.Black);
  }, [0, 0, a - Math.PI / 2]));
}

function rearCaliper(k: Kit, R: number, z: number): void {
  const r = R - 0.008;
  // Over the arm, ahead of the axle.
  const a = 0.95;
  k.with([r * Math.cos(a), r * Math.sin(a), z], () => k.with([0, 0, 0], () => body(k, 0.078, 0.046, 0.026, 2, F.Black), [0, 0, a - Math.PI / 2]));
  // The holder between arm and wheel.
  k.finish(F.Alu).with([0, 0, z + 0.017], () => k.plate(outline([[-0.022, -0.02], [0.022, -0.022], [0.086, 0.052], [0.05, 0.098], [0.012, 0.07]], 0.014), 0.007, "z", 0.0015, [circle(0.0125, 24), outline([[0.012, 0.022], [0.046, 0.046], [0.036, 0.066], [0.016, 0.052]], 0.006)]));
}

// One caliper, long along x (the way the disc runs), y outwards.
function body(k: Kit, L: number, H: number, half: number, pistons: number, finish: Finish): void {
  k.finish(finish);
  for (const s of [1, -1]) {
    k.with([0, -0.002, s * (half * 0.5 + 0.0045)], () => k.plate(outline([[-L / 2, -H * 0.32], [-L * 0.3, -H / 2], [L * 0.3, -H / 2], [L / 2, -H * 0.32], [L * 0.46, H * 0.36], [L * 0.3, H / 2], [-L * 0.3, H / 2], [-L * 0.46, H * 0.36]], 0.009), half - 0.009, "z", 0.003));
    // The bores of the pistons bulge out.
    for (let i = 0; i < pistons / 2; i++) k.with([(i - (pistons / 2 - 1) / 2) * L * 0.42, -0.005, s * half], () => k.cyl(H * 0.3, 0.008, "z", H * 0.27, 0.002));
  }
  // The bridge over the edge of the disc, screws, pins, pads, bleed nipple.
  for (const x of [-L * 0.36, L * 0.36, 0]) k.with([x, H * 0.38, 0], () => k.box(x ? L * 0.2 : L * 0.12, H * 0.22, half * 1.5, 0.004));
  k.finish(F.Steel);
  for (const x of [-L * 0.4, L * 0.4]) k.with([x, H * 0.02, half], () => k.bolt(0.0048, "z"));
  k.with([L * 0.14, H * 0.24, 0], () => k.cyl(0.0024, half * 1.9, "z"));
  k.finish(F.Copper);
  for (const s of [1, -1]) k.with([0, -0.004, s * 0.0052], () => k.box(L * 0.74, H * 0.66, 0.004, 0.0008));
  k.finish(F.Brass).with([L * 0.42, H * 0.42, half * 0.5], () => k.cyl(0.0026, 0.016, "y"));
}

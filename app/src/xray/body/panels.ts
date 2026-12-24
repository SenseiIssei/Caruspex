// The body of a car cut into its panels: doors, bonnet, tailgate, bumpers,
// panes and lamps, along curves drawn from the numbers of shape.ts. Pure
// geometry without three.js; the scene turns the panels into meshes.
import type { Hull } from "../layout";
import { distanceTo, outline, smax, step01, stroke, type Point } from "./curves";
import { cut, meshField, panel, type Panel, type Skin } from "./mesh";
import { faceOf } from "./face";
import { hullOf, type BodyInput } from "./input";
import { carSurface, type CarSurface } from "./surface";

export const P = {
  Body: 0,
  Bonnet: 1,
  DoorFront: 2,
  DoorRear: 3,
  Gate: 4,
  Screen: 5,
  ScreenEdge: 6,
  RearGlass: 7,
  RearEdge: 8,
  SideGlass: 9,
  Trim: 10,
  TrimRear: 11,
  HeadLamp: 12,
  TailLamp: 13,
  TailLampInner: 14,
  Grille: 15,
  Intake: 16,
  BumperFront: 17,
  BumperRear: 18,
  Roof: 19,
  Plate: 20,
  Sill: 21,
  Hole: 99,
} as const;

// What a panel is made of, for the way it is drawn.
export type Finish = "paint" | "glass" | "trim" | "lamp" | "taillamp" | "opening";
export const FINISHES: Finish[] = ["paint", "glass", "trim", "lamp", "taillamp", "opening"];

export interface BodyPanel extends Panel {
  finish: Finish;
}

export interface BodyModel {
  // The left half; the scene draws it mirrored a second time.
  panels: BodyPanel[];
  surface: CarSurface;
}

type C = [number, number] | [number, number, number];

// The closed skin of the left half, before anything is cut out of it.
export function bodySkin(hull: Hull, s: CarSurface, cell: number): Skin {
  return meshField(s.f, { min: [hull.rear - 0.08, 0.06, 0], max: [hull.front + 0.08, hull.height + 0.08, hull.width / 2 + 0.08] }, cell);
}

export function buildBody(layout: BodyInput, cell = 0.014): BodyModel {
  const { frontAxle, rearAxle } = layout;
  const hull = hullOf(layout);
  const s = carSurface(layout);
  const { at, belt, roof, cowl, arch, sill } = s;
  const p = hull.profile;
  const R = layout.wheel;
  const skin = bodySkin(hull, s, cell);
  const J = 0.0022;

  // The light line along the side, pressed into the sheet.
  cut(skin, { g: (x, y, z) => Math.max(y - s.light(x), hull.width / 2 - 0.3 - z), from: [P.Body], to: 50, crease: true });

  // --- Openings ---------------------------------------------------------------
  cut(skin, { g: (_x, y) => y - (sill + 0.004), from: [P.Body], to: P.Hole });
  for (const wx of [...layout.arches.front, ...layout.arches.rear]) {
    const inner = s.wellFrom(wx);
    cut(skin, {
      g: (x, y, z) => Math.max(y > R ? Math.hypot(x - wx, y - R) - arch : Math.abs(x - wx) - arch, inner - z),
      from: [P.Body], to: P.Hole,
    });
  }

  // --- Side windows and doors ------------------------------------------------------
  // The top edge of the glass follows the roof.
  const glassTop = (x: number) => Math.min(roof(x) - 0.118, p.glassTop);
  const [foot, d1, back2, back3] = p.dlo.map((u) => hull.xAt(u)) as [number, number, number, number];
  const d0 = Math.min(foot, cowl - 0.16);
  // A hatchback's broad last pillar leans forward, its window ends above the
  // rear wheel.
  const broad = layout.shape.style === "hatchback" && layout.shape.lastPillar > 0.4;
  const tall = layout.shape.taillight.height > layout.shape.taillight.width;
  const last = tall ? at.rear + 0.3 : -99;
  const d2 = broad ? rearAxle - 0.05 : Math.max(last, back2);
  const d3 = broad ? rearAxle + 0.09 : Math.max(last, back3);
  // How far a point lies behind the plane of the windscreen.
  const lean = Math.hypot(1, s.screen(0) - s.screen(1));
  const behind = (x: number, y: number, z: number) => (s.screen(x + s.screenSweep(z)) - y) / lean;
  const sideView = (points: C[], radius: number) => {
    const d = distanceTo(outline(points, radius));
    // Only the side itself, not the windscreen sweeping back beside it.
    return (x: number, y: number, z: number) => smax(Math.max(d(x, y), 0.3 - z, s.side(x, y) - 0.085 - z), 0.034 - behind(x, y, z), 0.02);
  };
  const along = (from: number, to: number, f: (x: number) => number, n: number): C[] => Array.from({ length: n + 1 }, (_, i): C => {
    const x = from + ((to - from) * i) / n;
    return [x, f(x), 0.02];
  });
  // The rear edge of the glass bends forward at its foot (BMW).
  const kink = p.kink * hull.length;
  const windows = (inset: number, from = d2, to = d0, fromTop = d3, toTop = d1): C[] => [
    ...along(from + kink + inset, to - inset * 2.4, (x) => belt(x) + 0.004 + inset, 8).map((q, i, l): C => (i === 0 || i === l.length - 1 ? [q[0], q[1], i ? 0.012 : 0.05] : q)),
    ...along(toTop - inset * 1.5, fromTop + inset, (x) => glassTop(x) - inset, 8).map((q, i, l): C => (i === 0 ? [q[0], q[1], 0.09] : i === l.length - 1 ? [q[0], q[1], 0.06] : q)),
    ...(kink > 0 ? [[from + (fromTop - from) * 0.3 + inset, belt(from) + (glassTop(fromTop) - belt(from)) * 0.3, 0.05] as C] : []),
  ];
  if (!s.roofless) cut(skin, { g: sideView(windows(-0.013), 0.03), from: [P.Body], to: P.Trim });

  const seams = p.seams;
  const doorTop = (x: number) => glassTop(x) + 0.05;
  const doorFoot = sill + 0.075;
  if (seams.length >= 2) {
    const [a, b, c] = seams.map((q) => q.x);
    // The front edge of the front door leans with the screen above the
    // window line; the seam between the doors stands almost upright.
    const front: C[] = [
      [b! + 0.045, doorFoot, 0.05], [a! - 0.03, doorFoot, 0.07], [a!, doorFoot + 0.2, 0.2], [a! + 0.005, belt(a!) - 0.12, 0.1], [d0 + 0.035, belt(d0) + 0.0, 0.05],
      ...along(d1 + 0.03, b! - 0.0, doorTop, 6).map((q, i): C => (i === 0 ? [q[0], q[1], 0.12] : i === 6 ? [q[0], q[1], 0.02] : q)),
      [b!, belt(b!), 0.3], [b! + 0.012, 0.6, 0.4],
    ];
    cut(skin, { g: sideView(front, 0.04), from: [P.Body], to: P.DoorFront, gap: J });
    cut(skin, { g: (x) => x - b!, from: [P.Trim], to: P.TrimRear, gap: J });
    if (c !== undefined) {
      // The rear door goes round the wheel opening.
      const hug = arch + 0.075;
      const round: C[] = [];
      for (let i = 0; i <= 8; i++) {
        const q = 0.12 + (i / 8) * 0.86;
        const x = rearAxle + Math.cos(q) * hug;
        const y = R + Math.sin(q) * hug;
        if (y > doorFoot + 0.05) round.push([x, y, 0.03]);
      }
      const rear: C[] = [
        [b!, doorFoot, 0.05], [b! + 0.012, 0.6, 0.4], [b!, belt(b!), 0.3],
        ...along(b!, d3 + 0.01, doorTop, 6).map((q, i): C => (i === 0 ? [q[0], q[1], 0.02] : i === 6 ? [q[0], q[1], 0.09] : q)),
        [d2 - 0.035, belt(d2) - 0.0, 0.08], [Math.min(c, d2 + 0.12), belt(c) - 0.16, 0.12],
        ...round.reverse(),
        [rearAxle + hug * 1.0, doorFoot, 0.05],
      ];
      cut(skin, { g: sideView(rear.reverse(), 0.04), from: [P.Body], to: P.DoorRear, gap: J });
    }
  }
  // The panes, split by the pillars between the doors.
  const panes = distanceTo(outline(windows(0.009, d2, d0 - 0.1), 0.03));
  const pillars = p.pillars.map((u, i) => [hull.xAt(u), Math.max(0.028, ((p.pillarWidths[i] ?? 0.02) * hull.length) / 2)] as const);
  cut(skin, {
    g: (x, y, z) => {
      let d = smax(Math.max(panes(x, y), 0.3 - z, s.side(x, y) - 0.085 - z), 0.056 - behind(x, y, z), 0.03);
      for (const [px, w] of pillars) d = smax(d, w - Math.abs(x - px), 0.02);
      return d;
    },
    from: [P.Trim, P.TrimRear], to: P.SideGlass,
  });

  // --- Windscreen, bonnet, roof ------------------------------------------------------
  // The glass ends a pillar's width before the side.
  const half = hull.width / 2;
  const pillarA = (() => {
    const inset = (x: number, y: number, w: number) => s.side(x, y) - w;
    const up = at.roofFrontY - 0.1;
    const low = belt(cowl - 0.1) + 0.03;
    const z0 = inset(at.roofFront - 0.02, up, 0.066);
    const z1 = inset(cowl - 0.12, low, 0.115);
    return stroke([[at.roofFront - 0.1, z0 - 0.006], [at.roofFront, z0], [cowl, z1], [cowl + 0.1, z1 + 0.01]], 0.3);
  })();
  const run = cowl - at.roofFront;
  const rise = at.roofFrontY - s.screen(cowl);
  const slope = Math.hypot(run, rise);
  const screen = (inset: number) => (x: number, y: number, z: number) => {
    const sx = x + s.screenSweep(z);
    // Measured up the glass, so an upright windscreen gets the same edges.
    const t = ((cowl - sx) * run + (y - s.screen(cowl)) * rise) / slope;
    const a = (0.014 - t) * 0.45 + inset * 1.2;
    const b = (t - slope + 0.063) * 0.8 + inset;
    return Math.max(smax(smax(a, b, 0.05), z - pillarA(x) + inset, 0.1), hull.belt - 0.06 - y);
  };
  cut(skin, { g: screen(0), from: [P.Body], to: P.ScreenEdge, gap: J * 0.7 });
  cut(skin, { g: screen(0.028), from: [P.ScreenEdge], to: P.Screen });
  const noseLine = (z: number) => at.front - 0.105 - s.noseSweep(z) * 1.15;
  const bonnetSide = stroke([[cowl - 0.2, half - 0.165], [cowl, half - 0.165], [Math.min(frontAxle, at.front - 0.5), half - 0.155], [at.front - 0.35, half - 0.2], [at.front, half - 0.4]], 0.4);
  cut(skin, {
    g: (x, y, z) => {
      const back = x + s.screenSweep(z) * 0.95 - (cowl + 0.035);
      return Math.max(smax(smax(-back, x - noseLine(z), 0.03), z - bonnetSide(x), 0.07), at.noseTop - 0.12 - y);
    },
    from: [P.Body], to: P.Bonnet, gap: J,
  });

  // --- Rear ----------------------------------------------------------------------------
  const { tailTop, roofRearY, noseTop } = at;
  const gateFoot = sill + (tailTop - sill) * 0.575;
  const rearView = (points: C[], radius: number) => {
    // Points as (z, y), mirrored so the outline closes over the middle.
    const left = points.map(([z, y, r]): C => (r === undefined ? [-z, y] : [-z, y, r])).reverse();
    const d = distanceTo(outline([...points, ...left], radius));
    return (y: number, z: number) => d(z, y);
  };
  // Half the width of the body near its rear end at a height.
  const wide = (y: number) => Math.min(s.side(at.rear + 0.4, y), half - 0.02);
  const back = (inset: number, low: number, high: number) => rearView([[wide(low + 0.05) - 0.17 - inset, low + inset, 0.07], [wide(high) - 0.13 - inset, high - inset * 0.6, 0.06]], 0.05);
  if (s.gate) {
    const mid = tailTop - 0.1;
    const boxy = layout.shape.style === "van" || layout.shape.style === "suv" ? 0.05 : 0;
    const gate = rearView([
      [half - 0.36 + boxy, gateFoot, 0.06], [half - 0.325 + boxy, gateFoot + 0.13, 0.1], [wide(mid) - 0.17 + boxy, mid, 0.12],
      [wide(tailTop + 0.06) - 0.12, tailTop + 0.03, 0.2], [wide(roofRearY - 0.08) - 0.055, roofRearY - 0.05, 0.1], [wide(roofRearY - 0.08) - 0.06, roofRearY + 0.2, 0.02],
    ], 0.05);
    const gateHead = at.roofRear + 0.045;
    cut(skin, { g: (x, y, z) => smax(gate(y, z), x - gateHead + 0.2 * z * z, 0.05), from: [P.Body], to: P.Gate, gap: J });
    const b0 = back(0, tailTop + 0.012, roofRearY - 0.078);
    const b1 = back(0.024, tailTop + 0.012, roofRearY - 0.078);
    cut(skin, { g: (x, y, z) => Math.max(b0(y, z), x - rearAxle), from: [P.Gate], to: P.RearEdge, gap: J * 0.6 });
    cut(skin, { g: (x, y, z) => Math.max(b1(y, z), x - rearAxle), from: [P.RearEdge], to: P.RearGlass });
  } else if (s.cab) {
    const b0 = back(0, belt(at.rear) + 0.05, roofRearY - 0.09);
    const b1 = back(0.024, belt(at.rear) + 0.05, roofRearY - 0.09);
    cut(skin, { g: (x, y, z) => Math.max(b0(y, z), x - at.rear - 0.25), from: [P.Body], to: P.RearEdge, gap: J * 0.6 });
    cut(skin, { g: (x, y, z) => Math.max(b1(y, z), x - at.rear - 0.25), from: [P.RearEdge], to: P.RearGlass });
  } else {
    // The boot lid: down the rear face and forward to the rear window.
    const lid = rearView([[half - 0.36, gateFoot, 0.06], [half - 0.33, gateFoot + 0.13, 0.1], [half - 0.225, tailTop - 0.02, 0.06], [half - 0.225, tailTop + 0.5, 0.02]], 0.05);
    const lidEnd = s.roofless ? at.tail + 0.1 : s.paneFoot - 0.012;
    cut(skin, { g: (x, y, z) => smax(lid(y, z), x - lidEnd - 0.1 * z * z, 0.05), from: [P.Body], to: P.Gate, gap: J });
    if (s.roofless) {
      // The cockpit: everything behind the screen and between the doors.
      cut(skin, { g: (x, y, z) => Math.max((y - s.screen(x + s.screenSweep(z)) + 0.045) * 0.7, x - cowl, at.tail + 0.2 - x, hull.belt - 0.12 - y), from: [P.Body, P.Trim, P.TrimRear, P.SideGlass, P.ScreenEdge, P.Screen], to: 98 });
      cut(skin, {
        g: (x, y, z) => smax(smax(at.tail + 0.32 - x, x - (cowl - 0.2 - s.screenSweep(z)), 0.05), Math.max(z - (s.side(x, belt(x) - 0.02) - 0.075), hull.belt - 0.25 - y), 0.1),
        from: [98], to: P.Hole,
      });
      for (let t = 0; t < skin.label.length; t++) if (skin.label[t] === 98) skin.label[t] = P.Body;
    } else {
      const glass = (inset: number) => (x: number, y: number, z: number) => smax(smax(s.paneFoot + 0.035 + inset - x, x - at.roofRear + 0.035 + inset, 0.05), Math.max(z - (s.side(x, y) - 0.1 - inset), tailTop - y), 0.08);
      cut(skin, { g: glass(0), from: [P.Body], to: P.RearEdge, gap: J * 0.6 });
      cut(skin, { g: glass(0.024), from: [P.RearEdge], to: P.RearGlass });
    }
  }
  // The roof between its two seams.
  if (!s.roofless) {
    const roofY = (x: number) => roof(x) - 0.12;
    cut(skin, { g: (x, y, z) => Math.max(z - (s.side(x, roofY(x)) - 0.07), hull.belt + 0.15 - y), from: [P.Body], to: P.Roof, gap: 0.0016 });
  }

  // --- Lamps and openings ------------------------------------------------------------------
  const face = faceOf(layout, s, "front");
  const stern = faceOf(layout, s, "rear");
  if (face.lamp) cut(skin, { g: face.lamp.g, from: [P.Body, P.Bonnet], to: P.HeadLamp, gap: J });
  for (const o of face.grille) cut(skin, { g: o.g, from: [P.Body, P.Bonnet], to: P.Grille, gap: J });
  for (const o of face.intake) cut(skin, { g: o.g, from: [P.Body], to: P.Intake, gap: J * 0.6 });
  // Tail lamps, cut by the seam of the tailgate.
  if (stern.lamp) {
    cut(skin, { g: stern.lamp.g, from: [P.Body], to: P.TailLamp, gap: J * 0.7 });
    cut(skin, { g: stern.lamp.g, from: [P.Gate], to: P.TailLampInner, gap: J * 0.7 });
  }

  // Bumpers: from the wheel openings to the lamps.
  const under = face.lamp ? face.lamp.top - face.lamp.height * 0.85 : noseTop - 0.1;
  const seamF = stroke([[frontAxle, R + arch * 0.86], [frontAxle + arch * 0.9, R + arch * 0.72], [Math.max(at.front - 0.3, frontAxle + arch), Math.max(under, R + arch * 0.72)], [Math.max(at.front, frontAxle + arch + 0.1), under - 0.012]], 0.1);
  // A nose over a single wheel is one piece down to the sill.
  if (layout.arches.front.length) cut(skin, { g: (x, y) => Math.max(y - seamF(x), frontAxle + 0.1 - x), from: [P.Body], to: P.BumperFront, gap: J });
  if (!s.cab) cut(skin, { g: (x, y) => Math.max(y - (gateFoot + 0.055 * step01(at.rear + 0.1, at.rear + 0.4, x)), x - rearAxle + 0.1), from: [P.Body], to: P.BumperRear, gap: J });
  // The black foot of the bumpers and sills.
  cut(skin, { g: (x, y) => y - (sill + 0.034 + 0.05 * step01(at.rear + 0.4, at.rear + 0.1, x)), from: [P.Body, P.BumperFront, P.BumperRear], to: P.Sill });
  return { panels: collect(skin), surface: s };
}

function collect(skin: Skin): BodyPanel[] {
  const out: BodyPanel[] = [];
  const add = (labels: number[], finish: Finish, flange: number) => {
    const q = panel(skin, labels, flange);
    if (q) out.push({ ...q, finish });
  };
  add([P.Body], "paint", 0.012);
  for (const l of [P.Bonnet, P.DoorFront, P.DoorRear, P.Gate, P.BumperFront, P.BumperRear, P.Roof]) add([l], "paint", 0.012);
  for (const l of [P.Screen, P.RearGlass, P.SideGlass]) add([l], "glass", 0);
  for (const l of [P.ScreenEdge, P.RearEdge, P.Trim, P.TrimRear, P.Sill]) add([l], "trim", 0.008);
  add([P.HeadLamp], "lamp", 0.01);
  for (const l of [P.TailLamp, P.TailLampInner]) add([l], "taillamp", 0.01);
  for (const l of [P.Grille, P.Intake]) add([l], "opening", 0.0);
  return out;
}

// Everything as one mesh, ready for the graphics card: per vertex the normal
// in three short numbers (a byte is too coarse for the long reflections) and
// the finish in the fourth.
export interface PackedBody {
  position: Float32Array;
  look: Int16Array;
  index: Uint32Array;
  // Joints and openings, and pressed creases, as pairs of points.
  edges: Float32Array;
  creases: Float32Array;
}

export function packBody(model: Pick<BodyModel, "panels">): PackedBody {
  const { panels } = model;
  const sum = (f: (p: BodyPanel) => number) => panels.reduce((n, p) => n + f(p), 0);
  const position = new Float32Array(sum((p) => p.position.length));
  const look = new Int16Array((position.length / 3) * 4);
  const index = new Uint32Array(sum((p) => p.index.length));
  const edges = new Float32Array(sum((p) => p.edges.length));
  const creases = new Float32Array(sum((p) => p.creases.length));
  let v = 0;
  let i = 0;
  let e = 0;
  let c = 0;
  for (const p of panels) {
    position.set(p.position, v * 3);
    const n = p.position.length / 3;
    const finish = FINISHES.indexOf(p.finish);
    for (let k = 0; k < n; k++) {
      const l = Math.hypot(p.normal[3 * k]!, p.normal[3 * k + 1]!, p.normal[3 * k + 2]!) || 1;
      for (let q = 0; q < 3; q++) look[(v + k) * 4 + q] = Math.round((p.normal[3 * k + q]! / l) * 32767);
      look[(v + k) * 4 + 3] = finish;
    }
    for (let k = 0; k < p.index.length; k++) index[i + k] = p.index[k]! + v;
    edges.set(p.edges, e);
    creases.set(p.creases, c);
    v += n;
    i += p.index.length;
    e += p.edges.length;
    c += p.creases.length;
  }
  return { position, look, index, edges, creases };
}

export type { Point };

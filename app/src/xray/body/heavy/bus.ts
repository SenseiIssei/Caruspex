// A city bus and a coach: a long box with round edges, a band of glass
// between its pillars, the display over the windscreen, panels and luggage
// flaps below, the engine behind a flap at the rear. The doors are on the
// right side only (traffic keeps to the right), so the places where they
// are come twice: once as a plain wall, once as a door.
import type { Vec3 } from "../../layout";
import { F } from "../../parts/kit";
import { distanceTo, outline, smax, smin, step01, stroke } from "../curves";
import { hullOf, type BodyInput, type HeavyInput } from "../input";
import type { Field } from "../mesh";
import type { BodyPanel } from "../panels";
import { faceCut, J, whole, type C } from "./cab";
import { faceX, louvres, marker, mirror, onFace, paint, plate, pod, rail, sideZ, trim, unitLamp, wiper, type Fittings } from "./fittings";
import { copyLabel, cutFine, panelsOf, refine, skinOf, type Fine } from "./skin";

const Q = {
  Body: 0, Band: 1, Pane: 2, Skirt: 3, PanelA: 4, PanelB: 5, Edge: 6, Screen: 7, Display: 8, Bumper: 9, Foot: 10, Lamp: 11, Frame: 12, Flap: 13, Vent: 14, Tail: 15, Roof: 16,
  RearEdge: 17, RearPane: 18, RearBumper: 19, Slot: 20, Hopper: 21, Engine: 22, Intake: 23,
  // The left side at the doors and the right one.
  WallL: 30, BandL: 31, PaneL: 32, SkirtL: 33, FootL: 34,
  WallR: 40, FrameR: 41, LeafR: 42, LeafR2: 43, GlassR: 44, TopR: 45, TopGlassR: 46,
  Hole: 99,
};

export function bus(b: BodyInput, h: HeavyInput, fine: Fine, fit: Fittings): { panels: BodyPanel[]; left: BodyPanel[]; right: BodyPanel[] } {
  const { plan: p } = h;
  const coach = h.kind === "coach";
  const half = b.width / 2;
  const H = b.height;
  const front = p.xF;
  const rear = p.xR;
  const r = p.r;
  const arch = r + 0.07;
  const low = p.clearance + (coach ? 0.0 : 0.05);
  const hull = hullOf(b);
  const glassTop = p.glassTop;
  // The roof of a city bus stays a little below its full height, which its
  // air conditioning and batteries take.
  const roofTop = coach ? H - 0.06 : H - 0.13;
  const bandTop = Math.min(glassTop, roofTop - 0.17);
  const axles = [p.frontAxle, ...p.rearAxles];

  // --- The form --------------------------------------------------------------------------
  const nose = coach
    ? stroke([[low - 0.1, -0.13], [low + 0.12, -0.03], [0.62, 0], [1.05, -0.012], [p.belt, -0.07], [2.2, -0.23], [glassTop, -0.52], [H - 0.12, -0.72], [H, -0.95]], 0.22)
    : stroke([[low - 0.1, -0.1], [low + 0.1, -0.02], [0.55, 0], [p.belt, -0.018], [glassTop - 0.3, -0.085], [glassTop, -0.115], [H, -0.17]], 0.16);
  const bow = (z: number) => 0.045 * z * z + 0.03 * z ** 4;
  const tail = coach
    ? stroke([[low - 0.1, 0.16], [low + 0.2, 0.03], [0.8, 0], [1.9, 0.012], [2.2, 0.03], [H - 0.4, 0.13], [H, 0.24]], 0.25)
    : stroke([[low - 0.1, 0.1], [low + 0.2, 0.015], [0.7, 0], [1.6, 0.004], [H - 0.3, 0.035], [H, 0.07]], 0.2);
  const wall = stroke([[low - 0.1, half - 0.03], [low + 0.18, half - 0.004], [p.belt, half - 0.002], [bandTop, half - (coach ? 0.05 : 0.03)], [H, half - (coach ? 0.085 : 0.05)]], 0.3);
  const side = (x: number, y: number) => wall(y) - 0.03 * step01(front - 1.1, front, x) - 0.02 * step01(rear + 0.8, rear, x);
  const corner = coach ? 0.34 : 0.26;
  const f: Field = (x, y, zz) => {
    const z = Math.abs(zz);
    let d = smax(z - side(x, y), y - roofTop + 0.02 * z * z, coach ? 0.24 : 0.2);
    d = smax(d, x - front - nose(y) + bow(z), corner);
    d = smax(d, rear + tail(y) + 0.02 * z * z - x, 0.17);
    return smax(d, low - 0.05 - y, 0.04);
  };
  const skin = skinOf(f, { min: [rear - 0.1, low - 0.2, 0], max: [front + 0.1, H + 0.05, half + 0.1] }, 0.078, fine);

  // --- Below -----------------------------------------------------------------------------
  const wheels = (x: number, y: number) => {
    let d = 9;
    for (const wx of axles) d = Math.min(d, y > r ? Math.hypot(x - wx, y - r) - arch : Math.abs(x - wx) - arch);
    return d;
  };
  cutFine(skin, { g: (x, y, z) => smin(y - low, Math.max(wheels(x, y), half - 0.75 - z), 0.03), from: [Q.Body], to: Q.Hole }, fine);

  // --- The side ----------------------------------------------------------------------------
  const from = half - 0.3;
  const belt = coach
    ? stroke([[rear, p.beltRear], [front - 2.3, p.beltRear], [front - 1.5, p.belt + 0.2], [front - 0.9, p.belt + 0.06], [front, p.belt + 0.03]], 0.3)
    : stroke([[rear, p.beltRear], [p.frontAxle + r + 0.1, p.beltRear], [p.frontAxle + r + 0.6, p.belt + 0.05], [front, p.belt + 0.03]], 0.25);
  const pillars = b.profile.pillars.map((q) => hull.xAt(q)).sort((m, n) => m - n);
  const bandRear = hull.xAt(b.profile.dlo[3]) - 0.02;
  const bandFront = front - (coach ? 0.62 : 0.36);
  // The doors with their places.
  const doors = p.doors;
  const doorFoot = low + 0.045;
  const doorTop = Math.min(bandTop - 0.05, coach ? 2.72 : bandTop - 0.05);
  // Over the front door of a coach the edge leans back with the windscreen.
  const place = (x: number, y: number) => inDoor(coach && x > front - 2 ? x + 0.3 * step01(doorTop - 0.05, bandTop - 0.1, y) * step01(front - 1.3, front - 0.9, x) : x);
  const inDoor = (x: number) => Math.min(...doors.map(([m, n]) => Math.max(m - x, x - n)));
  cutFine(skin, { g: (x, y, z) => Math.max(place(x, y), y - bandTop, low + 0.012 - y, from - z), from: [Q.Body], to: Q.WallL, gap: J }, fine);
  copyLabel(skin, Q.WallL, Q.WallR);

  const upright = coach ? 0.22 : 0.04;
  const bandShape = (i: number): Field => {
    // Its front end leans with the windscreen.
    const lean = (y: number) => bandFront - upright * step01(p.belt, bandTop, y);
    return (x, y, z) => smax(Math.max(smax(belt(x) + i - y, y - bandTop + i, 0.02), from - z), smax(bandRear + i - x, x - lean(y) + i, 0.02), 0.05);
  };
  const post = coach ? 0.034 : 0.036;
  const panes = (g: Field): Field => (x, y, z) => {
    let d = g(x, y, z);
    for (const q of pillars) d = smax(d, post - Math.abs(x - q), 0.05);
    return d;
  };
  cutFine(skin, { g: bandShape(0), from: [Q.Body], to: Q.Band, gap: J * 0.6 }, fine);
  cutFine(skin, { g: bandShape(0), from: [Q.WallL], to: Q.BandL, gap: J * 0.6 }, fine);
  const pane = panes(bandShape(0.032));
  refine(skin, [Q.Band, Q.BandL], (x) => pillars.reduce((d, q) => Math.min(d, Math.abs(x - q)), 9), post * 1.3);
  cutFine(skin, { g: pane, from: [Q.Band], to: Q.Pane }, fine);
  cutFine(skin, { g: pane, from: [Q.BandL], to: Q.PaneL }, fine);
  if (!coach) {
    // Hinged windows along the top of every second pane.
    const line = bandTop - 0.36;
    const stops = [bandRear, ...pillars, bandFront];
    const wide = stops.slice(1).flatMap((n, i): [number, number][] => {
      const m = stops[i]!;
      return n - m > 0.8 && inDoor((m + n) / 2) > 0 && n < front - 1 ? [[m, n]] : [];
    }).filter((_, i) => i % 2 === 0);
    const odd = (x: number) => wide.reduce((d, [m, n]) => Math.min(d, Math.max(m - x, x - n)), 9);
    cutFine(skin, { g: (x, y) => Math.max(line - y, odd(x)), from: [Q.Pane], to: Q.Hopper, gap: 0.005 }, fine);
  }
  // Panels under the windows: joints under the pillars, a line above the
  // skirt; between the axles of a coach the flaps of the luggage hold.
  const flapTop = coach ? p.floor - 0.06 : 0.62;
  cutFine(skin, { g: (x, y, z) => Math.max(y - flapTop, from - z, x - front + 0.42, rear + 0.3 - x), from: [Q.Body], to: Q.Skirt, gap: J }, fine);
  cutFine(skin, { g: (x, y) => Math.max(y - flapTop, x - front + 0.42), from: [Q.WallL], to: Q.SkirtL, gap: J }, fine);
  const span = (joints: number[]) => {
    // Alternates between the panels from joint to joint.
    const js = [...joints].sort((m, n) => m - n);
    return (x: number) => {
      let i = 0;
      while (i < js.length && x > js[i]!) i++;
      const d = Math.min(i > 0 ? x - js[i - 1]! : 9, i < js.length ? js[i]! - x : 9);
      return i % 2 ? -d : d;
    };
  };
  const clearOf = (x: number) => doors.every(([m, n]) => x < m - 0.12 || x > n + 0.12);
  const upper = pillars.filter((x) => clearOf(x));
  const gUpper = span(upper);
  cutFine(skin, { g: (x, y, z) => Math.max(gUpper(x), y - bandTop + 0.1, from - z, x - front + 0.6, rear + 0.5 - x), from: [Q.Body], to: Q.PanelA, gap: J }, fine);
  const lowJoints: number[] = [];
  const ends = [rear + 0.35, ...axles.flatMap((x) => [x - arch, x + arch]), ...doors.flat(), front - 0.42].sort((m, n) => m - n);
  for (let i = 0; i + 1 < ends.length; i++) {
    const m = ends[i]!;
    const n = ends[i + 1]!;
    const c = (m + n) / 2;
    if (inDoor(c) < 0 || axles.some((x) => Math.abs(x - c) < arch)) continue;
    const k = Math.max(1, Math.round((n - m) / 1.5));
    for (let q = 1; q < k; q++) lowJoints.push(m + ((n - m) * q) / k);
  }
  const gLow = span(lowJoints);
  if (lowJoints.length) cutFine(skin, { g: (x) => gLow(x), from: [Q.Skirt], to: Q.PanelB, gap: J }, fine);

  // --- The doors on the right ----------------------------------------------------------------
  const leaf = (i: number, s: -1 | 0 | 1): Field => (x, y) => {
    let d = 9;
    for (const [m, n] of doors) {
      const mid = (m + n) / 2;
      const a = s > 0 ? mid + 0.003 : m + 0.03;
      const c = s < 0 ? mid - 0.003 : n - 0.03;
      d = Math.min(d, smax(smax(a + i - x, x - c + i, 0.03), smax(doorFoot + (i > 0 ? i + (coach ? 0.2 : 0.12) : 0) - y, y - doorTop + i, 0.03), 0.05));
    }
    return d;
  };
  if (doorTop < bandTop - 0.2) {
    // A pane over the door of a coach.
    cutFine(skin, { g: (_x, y) => doorTop + 0.03 - y, from: [Q.WallR], to: Q.TopR, gap: J }, fine);
    cutFine(skin, { g: (x, y) => smax(smax(place(x, y) + 0.05, doorTop + 0.08 - y, 0.03), y - bandTop + 0.035, 0.03), from: [Q.TopR], to: Q.TopGlassR }, fine);
  }
  // Small triangles at the corners of the leaves.
  const corners = doors.flatMap(([m, n]) => [m + 0.03, n - 0.03].flatMap((x) => [doorFoot, doorTop].map((y) => [x, y] as const)));
  refine(skin, [Q.WallR], (x, y) => corners.reduce((d, [cx, cy]) => Math.min(d, Math.max(0, Math.hypot(x - cx, y - cy) - 0.06)), 9), 0.025);
  cutFine(skin, { g: leaf(0, 0), from: [Q.WallR], to: Q.LeafR, gap: J * 1.4 }, fine);
  const middle = (x: number) => doors.map(([m, n]) => (m + n) / 2).reduce((a, c) => (Math.abs(c - x) < Math.abs(a - x) ? c : a));
  cutFine(skin, { g: (x) => middle(x) + 0.003 - x, from: [Q.LeafR], to: Q.LeafR2, gap: J }, fine);
  cutFine(skin, { g: (x, y, z) => Math.min(leaf(0.055, -1)(x, y, z), leaf(0.055, 1)(x, y, z)), from: [Q.LeafR, Q.LeafR2], to: Q.GlassR }, fine);

  // --- The front -------------------------------------------------------------------------------
  const near = front - (coach ? 1.2 : 0.5);
  const signTop = coach ? glassTop + 0.02 : roofTop - 0.075;
  const signLow = signTop - (coach ? 0.27 : 0.3);
  const foot = p.belt + (coach ? 0.02 : 0.03);
  // Narrower than the side at that height, so it ends on the round corner.
  const wide = half - (coach ? 0.1 : 0.08);
  const lean = coach ? 0.12 : 0.03;
  cutFine(skin, { g: faceCut(whole([[wide, foot, 0.12], [wide - lean, signTop, 0.12]]), 0.12, 1, near), from: [Q.Body], to: Q.Edge, gap: J * 0.7 }, fine);
  const screenTop = signLow - 0.035;
  cutFine(skin, { g: faceCut(whole([[wide - 0.04, foot + 0.09, 0.08], [wide - 0.04 - lean * 0.85, screenTop, 0.05]]), 0.08, 1, near), from: [Q.Edge], to: Q.Screen }, fine);
  cutFine(skin, { g: faceCut(whole([[wide - 0.12 - lean, signLow, 0.03], [wide - 0.13 - lean, signTop - 0.045, 0.03]]), 0.03, 1, near), from: [Q.Edge], to: Q.Display }, fine);
  const { headlight, taillight } = b.profile;
  const lampTop = b.profile.noseTop - headlight.drop + 0.06;
  const lampLow = lampTop - headlight.height - 0.05;
  const bumperTop = lampLow - 0.03;
  // The flap under the windscreen for the wipers and the washer, the lamps
  // at the corners, the bumper below.
  cutFine(skin, { g: faceCut(whole([[half - 0.5, lampLow + 0.03, 0.04], [half - 0.42, foot - 0.06, 0.05]]), 0.05, 1, front - 0.4), from: [Q.Body], to: Q.Flap, gap: J }, fine);
  const u = (x: number, z: number) => z + 0.72 * Math.max(0, front + nose(0.6) - bow(0.85) - x);
  const L = { from: half - 0.44, to: half + 0.06 };
  const lampShape = distanceTo(outline(
    coach
      ? [[L.from + 0.02, lampLow, 0.04], [L.from + 0.04, lampTop - 0.05, 0.05], [L.to - 0.12, lampTop + 0.02, 0.08], [L.to, lampTop + 0.06, 0.03], [L.to - 0.03, lampLow + 0.02, 0.05]]
      : [[L.from + 0.03, lampLow, 0.06], [L.from + 0.02, lampTop, 0.06], [L.to, lampTop, 0.05], [L.to, lampLow, 0.05]],
    0.04,
  ));
  const lampCut = (grow: number): Field => (x, y, z) => Math.max(lampShape(u(x, z), y) - grow, front - 0.5 - x);
  cutFine(skin, { g: lampCut(0.016), from: [Q.Body], to: Q.Frame, gap: J * 0.6 }, fine);
  cutFine(skin, { g: lampCut(0), from: [Q.Frame], to: Q.Lamp }, fine);
  cutFine(skin, { g: (x, y) => Math.max(y - bumperTop, front - 0.42 - x), from: [Q.Body], to: Q.Bumper, gap: J }, fine);
  const slotLow = low + 0.1;
  const slotTop = Math.min(bumperTop - 0.05, slotLow + 0.13);
  const slot = slotTop - slotLow > 0.05;
  if (slot) cutFine(skin, { g: faceCut(whole([[half - 0.62, slotLow, 0.03], [half - 0.56, slotTop, 0.03]]), 0.03, 1, front - 0.3), from: [Q.Bumper], to: Q.Slot, gap: J * 0.6 }, fine);

  // --- The rear -----------------------------------------------------------------------------------
  const near2 = rear + 0.5;
  const eLow = low + 0.34;
  const eTop = coach ? 1.92 : 1.62;
  const eHalf = half - 0.3;
  cutFine(skin, { g: faceCut(whole([[eHalf, eLow, 0.05], [eHalf, eTop, 0.07]]), 0.06, -1, near2), from: [Q.Body], to: Q.Engine, gap: J }, fine);
  const vent = { low: eLow + 0.12, high: eLow + (coach ? 0.62 : 0.46), half: eHalf - 0.16 };
  cutFine(skin, { g: faceCut(whole([[vent.half, vent.low, 0.03], [vent.half, vent.high, 0.03]]), 0.03, -1, near2), from: [Q.Engine], to: Q.Vent, gap: J * 0.6 }, fine);
  const wLow = eTop + (coach ? 0.32 : 0.14);
  const wTop = bandTop - (coach ? 0.1 : 0.06);
  if (wTop - wLow > 0.35) {
    const back = (i: number): C[] => whole([[half - 0.16 - i, wLow + i, 0.09], [half - 0.2 - i, wTop - i, 0.1]]);
    cutFine(skin, { g: faceCut(back(0), 0.1, -1, near2), from: [Q.Body], to: Q.RearEdge, gap: J * 0.7 }, fine);
    cutFine(skin, { g: faceCut(back(0.04), 0.07, -1, near2), from: [Q.RearEdge], to: Q.RearPane }, fine);
  }
  const tTop = b.profile.tailTop - taillight.drop;
  const tLow = Math.max(eLow + 0.05, tTop - taillight.height);
  const tail0 = half - 0.215;
  const lampRear = (i: number) => faceCut([[tail0 + i, tLow + i, 0.04], [tail0 + i, tTop - i, 0.04], [half - 0.045 - i, tTop - i, 0.05], [half - 0.045 - i, tLow + i, 0.05]], 0.04, -1, near2);
  cutFine(skin, { g: lampRear(0), from: [Q.Body], to: Q.Frame, gap: J * 0.6 }, fine);
  cutFine(skin, { g: lampRear(0.016), from: [Q.Frame], to: Q.Tail }, fine);
  cutFine(skin, { g: (x, y) => Math.max(y - eLow + 0.06, x - rear - 0.3), from: [Q.Body], to: Q.RearBumper, gap: J }, fine);
  // The rear side wall over the engine takes in the air for the radiator,
  // on the left only.
  cutFine(skin, { g: (_x, y) => y - low - 0.05, from: [Q.Body, Q.Bumper, Q.RearBumper, Q.Skirt, Q.PanelB], to: Q.Foot, gap: J * 0.5 }, fine);
  cutFine(skin, { g: (_x, y) => y - low - 0.05, from: [Q.SkirtL], to: Q.FootL, gap: J * 0.5 }, fine);
  cutFine(skin, { g: (_x, y, z) => Math.max(roofTop - 0.17 - y, z - half + 0.2), from: [Q.Body], to: Q.Roof, gap: J * 0.7 }, fine);

  fitBus();
  const side3 = (list: [number, Parameters<typeof panelsOf>[1][number][1], number][]) => panelsOf(skin, list);
  return {
    panels: side3([
      [Q.Body, "paint", 0.014], [Q.Skirt, "paint", 0.014], [Q.PanelA, "paint", 0.014], [Q.PanelB, "paint", 0.014], [Q.Bumper, "paint", 0.014], [Q.RearBumper, "paint", 0.014], [Q.Flap, "paint", 0.014], [Q.Engine, "paint", 0.014], [Q.Roof, "paint", 0.01],
      [Q.Band, "trim", 0.008], [Q.Edge, "trim", 0.008], [Q.Frame, "trim", 0.01], [Q.Foot, "trim", 0.01], [Q.RearEdge, "trim", 0.008], [Q.Display, "opening", 0],
      [Q.Pane, "glass", 0], [Q.Hopper, "glass", 0], [Q.Screen, "glass", 0], [Q.RearPane, "glass", 0], [Q.Slot, "opening", 0], [Q.Vent, "opening", 0], [Q.Lamp, "lamp", 0.01], [Q.Tail, "taillamp", 0.01],
    ]),
    left: side3([[Q.WallL, "paint", 0.014], [Q.SkirtL, "paint", 0.014], [Q.BandL, "trim", 0.008], [Q.PaneL, "glass", 0], [Q.FootL, "trim", 0.01]]),
    right: side3([[Q.WallR, "trim", 0.02], [Q.TopR, "trim", 0.01], [Q.TopGlassR, "glass", 0], [Q.LeafR, "trim", 0.03], [Q.LeafR2, "trim", 0.03], [Q.GlassR, "glass", 0]]),
  };

  // --- What is fixed to it --------------------------------------------------------------
  function fitBus(): void {
    const { clear, solid, head, tail: red, onlySolid } = fit;
    const ahead = front + 0.05;
    const behind = rear - 0.05;
    if (slot) louvres(solid, f, 1, ahead, 0, half - 0.6, slotLow + 0.015, slotTop - 0.012, 3, F.Black, -0.01, 0.34);
    plate(solid, f, 1, ahead, Math.max(slotTop, bumperTop - 0.05) + (coach ? 0.18 : 0.15));
    plate(solid, f, -1, behind, (low + eLow) / 2 + 0.02);
    louvres(solid, f, -1, behind, 0, vent.half - 0.015, vent.low + 0.012, vent.high - 0.012, coach ? 9 : 7, F.Black, -0.008, 0.5);
    // Locks of the engine flap.
    for (const z of [eHalf - 0.08]) for (const y of [eLow + 0.05, eTop - 0.1]) solid.finish(F.Black).with([faceX(f, -1, behind, y, z) - 0.002, y, z], () => solid.cyl(0.02, 0.01, "x"));

    // Lamps in front: two units and a strip of light above.
    const spot = (d: number, y: number) => onFace(f, front, u, L.from - 0.1, half - 0.02, d, y);
    const mid = (lampTop + lampLow) / 2 - (coach ? 0.01 : 0);
    const lampR = Math.min(0.062, (lampTop - lampLow) * 0.3);
    for (const [d, k] of [[L.from + 0.12, 1], [L.from + 0.275, 0.94]] as const) {
      const q = spot(d, mid);
      unitLamp(fit, [q[0] - 0.05, q[1], q[2]], lampR * k);
    }
    head.tube(Array.from({ length: 13 }, (_, i): Vec3 => {
      const t = i / 12;
      const q = spot(L.from + 0.07 + 0.39 * t, lampLow + 0.022 + (coach ? 0.16 : 0.13) * Math.max(0, (t - 0.72) / 0.28) ** 1.6);
      return [q[0] - 0.012, q[1], q[2] - 0.004];
    }), 0.006, 0);
    // The tail lamps: round chambers one over the other.
    const chambers = Math.max(3, Math.round((tTop - tLow) / 0.2));
    for (let i = 0; i < chambers; i++) {
      const y = tLow + ((tTop - tLow) * (i + 0.5)) / chambers;
      const z = (tail0 + half - 0.045) / 2;
      const x = faceX(f, -1, behind, y, z);
      const R = Math.min(0.062, ((tTop - tLow) / chambers) * 0.36);
      // Turned with the round corner.
      const turn: Vec3 = [0, Math.atan2(faceX(f, -1, behind, y, z + 0.03) - faceX(f, -1, behind, y, z - 0.03), 0.06), 0];
      solid.finish(F.Black).with([x + 0.006, y, z], () => solid.ring(R * 1.12, R * 0.9, 0.02), turn);
      red.with([x + 0.004, y, z], () => red.ring(R * 0.82, R * 0.55, 0.012), turn);
      if (i % 2 === 0) red.with([x + 0.004, y, z], () => red.cyl(R * 0.28, 0.012, "x"), turn);
    }
    // The third brake lamp and the markers on the edges of the roof.
    const by = Math.min(roofTop - 0.13, wTop + 0.1);
    red.with([faceX(f, -1, behind, by, 0.1) - 0.002, by, 0.09], () => red.box(0.012, 0.024, 0.18, 0.004));
    marker(fit, [faceX(f, 1, ahead, roofTop - 0.055, half - 0.36) + 0.002, roofTop - 0.055, half - 0.36], "x", 0.1, 0.026);
    for (const x of [...lowJoints.filter((_, i) => i % 2 === 0), rear + 0.7]) {
      const y = low + 0.27;
      if (wheels(x, y) > 0.1 && inDoor(x) > 0.1) marker(fit, [x + 0.12, y, sideZ(f, half + 0.05, x + 0.12, y) + 0.002], "z", 0.09, 0.032);
    }
    // Latches of the flaps along the side.
    if (coach) {
      const all = [...ends, ...lowJoints].sort((m, n) => m - n);
      for (let i = 0; i + 1 < all.length; i++) {
        const c = (all[i]! + all[i + 1]!) / 2;
        const y = flapTop - 0.12;
        if (all[i + 1]! - all[i]! < 0.7 || wheels(c, y) < 0.3) continue;
        const target = inDoor(c) < 0.02 ? null : solid;
        target?.finish(F.Black).with([c, low + 0.2, sideZ(f, half + 0.05, c, low + 0.2) - 0.001], () => {
          target.box(0.13, 0.05, 0.012, 0.004);
          target.with([0, 0.004, 0.006], () => target.box(0.09, 0.02, 0.012, 0.004));
        });
      }
    }

    // Wipers: two that meet in the middle.
    const wy = foot + 0.05;
    wiper(onlySolid, f, ahead, [half - 0.38, wy], [half - 0.95, wy + 0.13], 0.95, 0.03);
    wiper(onlySolid, f, ahead, [-0.12, wy], [-0.62, wy + 0.13], 0.85, 0.03);

    // Mirrors: a coach's hang from the corners of the roof, a city bus's
    // stand beside the windscreen.
    if (coach) {
      const y = glassTop + 0.02;
      const z = half - 0.17;
      const a: Vec3 = [faceX(f, 1, ahead, y, z) - 0.01, y, z];
      const m: Vec3 = [front + 0.06, 2.42, half + 0.08];
      clear.finish(paint).tube([a, [a[0] + 0.24, y + 0.03, half], [m[0] + 0.02, y - 0.12, m[2]], [m[0], m[1] + 0.2, m[2]]], 0.034, 0.22);
      mirror(clear, m, 0.26, 0.56, [], 0.12);
    } else {
      const m: Vec3 = [front + 0.02, 2.02, half + 0.17];
      const at = (y: number): Vec3 => [front - 0.22, y, sideZ(f, half + 0.05, front - 0.22, y) - 0.01];
      mirror(clear, m, 0.22, 0.42, [at(2.2)], 0.14);
    }

    // Behind the door panes: the grab rails, on the right side only.
    for (const [m, n] of doors) {
      for (const e of [-1, 1]) {
        const x = (m + n) / 2 + e * ((n - m) / 4 + 0.09);
        const z = -(sideZ(f, half + 0.05, x, 1.2) - 0.08);
        const y0 = doorFoot + 0.55;
        const y1 = Math.min(doorTop - 0.35, y0 + 0.95);
        onlySolid.finish(F.Alu).tube([[x, y0, z - 0.04], [x, y0, z + 0.02], [x, y1, z + 0.02], [x, y1, z - 0.04]], 0.013, 0.04);
      }
      // The rail the leaves hang on, the step, the button outside.
      onlySolid.finish(F.Black).with([(m + n) / 2, doorTop + 0.02, -(sideZ(f, half + 0.05, (m + n) / 2, doorTop) - 0.05)], () => onlySolid.box(n - m - 0.06, 0.05, 0.05, 0.01));
      onlySolid.finish(F.Alu).with([(m + n) / 2, doorFoot - 0.012, -(Math.min(sideZ(f, half + 0.05, m + 0.03, doorFoot), sideZ(f, half + 0.05, n - 0.03, doorFoot)) - 0.15)], () => onlySolid.box(n - m - 0.18, 0.02, 0.2, 0.005));
    }

    // On the roof.
    const pack = (x: number, l: number, w: number, high: number, vents: number) => {
      const y = roofTop - 0.012;
      clear.with([x, y + high / 2, 0], () => {
        clear.finish(paint).geometry(pod(l, high, w, clear.quality));
      });
      for (let i = 0; i < vents; i++) {
        const c = x + (l * (i + 0.5)) / vents - l / 2;
        solid.with([c, y + high * 0.96, w * 0.52], () => {
          const R = Math.min(w * 0.3, (l / vents) * 0.36);
          solid.finish(F.Black).ring(R, R * 0.9, 0.02, "y");
          for (let k = 0; k < 4; k++) solid.torus(R * (0.25 + 0.17 * k), 0.0035, "y");
          for (let k = 0; k < 3; k++) solid.with([0, 0, 0], () => solid.box(R * 1.86, 0.008, 0.01, 0.002), [0, (k * Math.PI) / 3, 0]);
        });
      }
    };
    const high = Math.max(0.05, H - roofTop + 0.01);
    if (h.packs) pack(0, h.packs[0] + 0.3, Math.min(half - 0.2, h.packs[1] + 0.08), high, 0);
    else pack(coach ? -0.6 : p.frontAxle - 2.2, coach ? 2.6 : 2.3, coach ? 0.78 : 0.86, high, 3);
    // Two hatches as emergency exits.
    for (const x of h.packs ? [rear + 1.7, front - 1.5] : [rear + 2.4, front - 1.9]) {
      clear.finish(trim).with([x, roofTop + 0.008, 0], () => clear.geometry(pod(0.86, 0.05, 0.34, clear.quality)));
    }
    // The filler flap on the right and a grille for the radiator on the left.
    const gx = rear + 1.35;
    const g1 = coach ? p.beltRear - 0.1 : p.beltRear - 0.08;
    const g0 = coach ? 1.2 : 0.66;
    const n = Math.max(4, Math.round((g1 - g0) / 0.055));
    for (let i = 0; i < n; i++) {
      const y = g0 + ((g1 - g0) * (i + 0.5)) / n;
      const z = sideZ(f, half + 0.05, gx, y);
      rail(onlySolid.finish(F.Black), [[gx - 0.44, y, z], [gx + 0.44, y, z]], 0.012, ((g1 - g0) / n) * 0.5, 0.002);
    }
    const line: Vec3[] = [[gx - 0.47, g0 - 0.02, 0], [gx - 0.47, g1 + 0.02, 0], [gx + 0.47, g1 + 0.02, 0], [gx + 0.47, g0 - 0.02, 0], [gx - 0.47, g0 - 0.02, 0]].map((q) => [q[0]!, q[1]!, sideZ(f, half + 0.05, q[0]!, q[1]!)] as Vec3);
    onlySolid.finish(F.Black).tube(line, 0.01, 0.03);
  }
}

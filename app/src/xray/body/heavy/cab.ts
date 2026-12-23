// The cab over the engine, as European trucks have it: a tall box with a
// bowed front, the windscreen leaning back over the service flap and the
// grille, the bumper with the lamps below, doors over the front wheel and
// the steps ahead of it. A high cab carries a roof cap with an air
// deflector, and fins behind it that lead the air past the gap to the
// trailer.
import type { Vec3 } from "../../layout";
import { F } from "../../parts/kit";
import { distanceTo, outline, smax, smin, step01, stroke } from "../curves";
import type { BodyInput, HeavyInput } from "../input";
import type { Field, Skin } from "../mesh";
import type { BodyPanel } from "../panels";
import { acrossFace, faceX, guard, handle, louvres, marker, mirror, onFace, paint, plate, rail, sideZ, trim, unitLamp, wiper, type Fittings } from "./fittings";
import { cutFine, panelsOf, skinOf, type Fine } from "./skin";

export type C = [number, number] | [number, number, number];
export const J = 0.0028;

// A closed outline as a cut in the side view (x, y), only near the side.
export const sideCut = (points: C[], radius: number, from: number): Field => {
  const d = distanceTo(outline(points, radius));
  return (x, y, z) => Math.max(d(x, y), from - z);
};
// The same seen from the front or the rear (z, y); points of the left half
// that reach the middle are given with a negative z.
export const faceCut = (points: C[], radius: number, dir: 1 | -1, from: number): Field => {
  const d = distanceTo(outline(points, radius));
  return (x, y, z) => Math.max(d(z, y), dir * (from - x));
};
// The left half of an outline mirrored to a whole one.
export const whole = (points: C[]): C[] => [...points, ...points.map((p): C => (p.length === 3 ? [-p[0], p[1], p[2]] : [-p[0], p[1]])).reverse()];

// The side of a sleeper: a small window, the lid of the locker under the
// bunk. labels: body, lid, frame, pane.
export function sleeper(skin: Skin, [body, lid, frame, pane]: [number, number, number, number], a: number, c: number, low: number, belt: number, top: number, from: number, fine: Fine): void {
  cutFine(skin, { g: sideCut([[a, low], [a, belt - 0.14], [c, belt - 0.14], [c, low]], 0.045, from), from: [body], to: lid, gap: J }, fine);
  const m = (a + c) / 2 + 0.04;
  const win = (i: number): C[] => [[m - 0.25 + i, belt + 0.27 + i], [m - 0.25 + i, top - 0.2 - i], [m + 0.25 - i, top - 0.2 - i], [m + 0.25 - i, belt + 0.27 + i]];
  cutFine(skin, { g: sideCut(win(0), 0.07, from), from: [body], to: frame, gap: J * 0.6 }, fine);
  cutFine(skin, { g: sideCut(win(0.026), 0.05, from), from: [frame], to: pane }, fine);
}

const Q = { Body: 0, Door: 1, Trim: 2, SideGlass: 3, Edge: 4, Screen: 5, Flap: 6, Grille: 7, Bumper: 8, Foot: 9, Lamp: 10, Intake: 11, Well: 12, Locker: 13, Cap: 14, Window: 15, Corner: 16, Frame: 17, Hole: 99 };

export function cabover(b: BodyInput, h: HeavyInput, fine: Fine, fit: Fittings): BodyPanel[] {
  const { plan: p } = h;
  const half = b.width / 2;
  const front = p.xF;
  const back = p.cabBack;
  const top = p.cabHeight;
  const shield = Math.min(p.shieldTop, top - 0.16);
  const belt = Math.min(p.belt, shield - 0.6);
  const high = top > shield + 0.45;
  const low = p.clearance + 0.05;
  const fx = p.frontAxle;
  const arch = p.r + 0.085;
  // Where the cab ends below: the bumper in front, the floor behind.
  const floor = Math.min(p.r + arch + 0.05, belt - 0.45);

  // --- The form --------------------------------------------------------------------
  // The front in the middle at a height.
  const nose = stroke(
    [
      [low - 0.15, -0.14], [low + 0.02, -0.05], [low + 0.14, -0.012], [0.62, 0], [0.98, -0.004], [1.06, -0.024], [belt - 0.12, -0.05], [belt, -0.078],
      [shield, -0.325], ...(high ? ([[shield + 0.14, -0.365], [top - 0.4, -0.6], [top + 0.1, -1.05]] as C[]) : ([[top + 0.1, -0.4]] as C[])),
    ],
    0.09,
  );
  const bow = (z: number) => 0.05 * z * z + 0.022 * z ** 4;
  const wall = stroke([[low - 0.1, half - 0.03], [low + 0.16, half - 0.004], [1.2, half - 0.002], [belt - 0.05, half - 0.014], [shield, half - 0.052], [top, half - (high ? 0.125 : 0.075)]], 0.2);
  const side = (x: number, y: number) => wall(y) - 0.045 * step01(front - 1.15, front + 0.05, x) - 0.012 * step01(back + 0.5, back, x);
  const roof = high
    ? stroke([[back - 0.4, top - 0.006], [back + 0.35, top - 0.004], [front - 1.15, top - 0.14], [front - 0.7, top - 0.32], [front, top - 0.75]], 0.3)
    : stroke([[back - 0.4, top - 0.02], [front - 1.0, top - 0.006], [front - 0.55, top - 0.03], [front, top - 0.13]], 0.25);
  const f: Field = (x, y, zz) => {
    const z = Math.abs(zz);
    let d = smax(z - side(x, y), y - roof(x) + 0.028 * z * z, 0.13);
    d = smax(d, x - front - nose(y) + bow(z), 0.24);
    d = smax(d, back - x, 0.06);
    return smax(d, low - 0.06 - y, 0.04);
  };
  const skin = skinOf(f, { min: [back - 0.1, low - 0.2, 0], max: [front + 0.1, top + 0.1, half + 0.1] }, 0.05, fine);

  // --- Openings below ----------------------------------------------------------------
  const wheel = (x: number, y: number) => Math.hypot(x - fx, y - p.r) - arch;
  cutFine(skin, { g: (x, y) => smin(smin(y - low, wheel(x, y), 0.05), Math.max(y - floor, x - fx), 0.03), from: [Q.Body], to: Q.Hole }, fine);

  // --- The side ----------------------------------------------------------------------
  const doorFoot = floor + 0.045;
  const doorRear = Math.max(back + 0.12, front - 1.3);
  const doorTop = shield + 0.045;
  // The front edge of the door runs up along the pillar.
  const edge = stroke([[doorFoot - 0.2, front - 0.335], [belt - 0.1, front - 0.33], [belt + 0.06, front - 0.345], [doorTop, front - 0.56]], 0.12);
  const door: C[] = [[doorRear, doorFoot, 0.05], [doorRear, doorTop, 0.07], [edge(doorTop), doorTop, 0.06], [edge(belt + 0.05), belt + 0.05, 0.25], [edge(doorFoot), doorFoot, 0.06]];
  cutFine(skin, { g: sideCut(door, 0.05, half - 0.3), from: [Q.Body], to: Q.Door, gap: J }, fine);
  const wx0 = doorRear + 0.055;
  const drop = belt - 0.12;
  const pane = (i: number): C[] => [
    [wx0 + i, belt + 0.03 + i, 0.05], [wx0 + i, doorTop - 0.055 - i, 0.055], [edge(doorTop - 0.06) - 0.055 - i * 1.2, doorTop - 0.055 - i, 0.06],
    [edge(belt) - 0.055 - i * 1.2, belt + i * 0.6, 0.1], [edge(drop) - 0.06 - i * 1.2, drop + i, 0.05], [edge(drop) - 0.3, drop + i, 0.12], [wx0 + 0.42, belt + 0.03 + i, 0.14],
  ];
  cutFine(skin, { g: sideCut(pane(0), 0.05, half - 0.3), from: [Q.Door], to: Q.Trim }, fine);
  cutFine(skin, { g: sideCut(pane(0.028), 0.04, half - 0.3), from: [Q.Trim], to: Q.SideGlass }, fine);
  const room = doorRear - back;
  if (room > 0.55) {
    sleeper(skin, [Q.Body, Q.Locker, Q.Frame, Q.Window], back + 0.16, doorRear - 0.13, floor + 0.09, belt, shield, half - 0.3, fine);
  }
  // The steps in their well between wheel and bumper.
  const s0 = fx + arch + 0.085;
  const s1 = front - 0.27;
  const wellTop = doorFoot - 0.05;
  const stepped = s1 - s0 > 0.24;
  const well = (i: number): C[] => {
    const lean = (y: number) => s0 + i + Math.max(0, 0.05 * (1 - (y - low) / 0.8));
    return [[lean(low + 0.09), low + 0.085 + i], [lean(wellTop), wellTop - i], [s1 - i, wellTop - i], [s1 - 0.015 - i, low + 0.085 + i]];
  };
  if (stepped) {
    cutFine(skin, { g: sideCut(well(0), 0.045, half - 0.4), from: [Q.Body], to: Q.Well, gap: J * 0.6 }, fine);
    cutFine(skin, { g: sideCut(well(0.02), 0.03, half - 0.4), from: [Q.Well], to: Q.Hole }, fine);
  }

  // --- The front ---------------------------------------------------------------------
  const near = front - 0.62;
  const screen = (i: number, foot: number): C[] => whole([[half - 0.125 - i, belt - 0.045 + foot, 0.09], [half - 0.205 - i, shield + 0.03 - i, 0.08]]);
  cutFine(skin, { g: faceCut(screen(0, 0), 0.08, 1, near), from: [Q.Body], to: Q.Edge, gap: J * 0.7 }, fine);
  cutFine(skin, { g: faceCut(screen(0.042, 0.1), 0.06, 1, near), from: [Q.Edge], to: Q.Screen }, fine);
  // The service flap with the grille in it, down to the bumper.
  const bumperTop = Math.min(1.03, belt - 0.5);
  const flapTop = belt - 0.075;
  const flap: C[] = whole([[half - 0.2, bumperTop + 0.03, 0.05], [half - 0.155, flapTop, 0.07]]);
  cutFine(skin, { g: faceCut(flap, 0.06, 1, front - 0.5), from: [Q.Body], to: Q.Flap, gap: J }, fine);
  const { grille, headlight } = b.profile;
  const gTop = Math.min(b.profile.noseTop - grille.drop - 0.03, flapTop - 0.09);
  const gLow = Math.max(bumperTop + 0.09, gTop - grille.height + 0.03);
  const gHalf = Math.min(grille.width + 0.12, half - 0.36);
  const opening = (i: number): C[] => whole([[gHalf - 0.1 - i * 0.8, gLow + i, 0.05], [gHalf - i, gTop - i, 0.05]]);
  cutFine(skin, { g: faceCut(opening(0), 0.05, 1, front - 0.45), from: [Q.Flap], to: Q.Frame, gap: J * 0.6 }, fine);
  cutFine(skin, { g: faceCut(opening(0.022), 0.035, 1, front - 0.45), from: [Q.Frame], to: Q.Grille }, fine);
  // Beside the flap the corners that lead the air round the cab.
  cutFine(skin, { g: (x, y, z) => Math.max(bumperTop - y, y - belt + 0.1, front - 0.29 - x, half - 0.35 - z), from: [Q.Body], to: Q.Corner, gap: J }, fine);
  // The bumper with the lamps at its corners and the opening in the middle.
  cutFine(skin, { g: (x, y) => Math.max(y - bumperTop, front - 0.29 - x), from: [Q.Body], to: Q.Bumper, gap: J }, fine);
  const u = (x: number, z: number) => z + 0.72 * Math.max(0, front + nose(0.8) - bow(0.8) - x);
  const lampTop = Math.min(b.profile.noseTop - headlight.drop, bumperTop - 0.055);
  const lampLow = lampTop - headlight.height - 0.05;
  const L = { from: half - 0.57, to: half + 0.045 };
  const lampShape = distanceTo(outline([[L.from + 0.03, lampLow + 0.055, 0.03], [L.from, lampTop - 0.035, 0.03], [L.to - 0.16, lampTop, 0.05], [L.to, lampTop - 0.01, 0.035], [L.to - 0.01, lampLow + 0.02, 0.035], [L.from + 0.24, lampLow, 0.06]], 0.03));
  const lampCut = (grow: number): Field => (x, y, z) => Math.max(lampShape(u(x, z), y) - grow, front - 0.45 - x);
  cutFine(skin, { g: lampCut(0.016), from: [Q.Bumper], to: Q.Frame, gap: J * 0.6 }, fine);
  cutFine(skin, { g: lampCut(0), from: [Q.Frame], to: Q.Lamp }, fine);
  const iTop = Math.min(lampLow - 0.02, bumperTop - 0.24);
  const intake: C[] = whole([[half - 0.56, low + 0.12, 0.04], [half - 0.62, iTop, 0.05]]);
  if (iTop - low > 0.2) cutFine(skin, { g: faceCut(intake, 0.04, 1, front - 0.45), from: [Q.Bumper], to: Q.Intake, gap: J * 0.6 }, fine);
  cutFine(skin, { g: (_x, y) => y - low - 0.06, from: [Q.Bumper, Q.Body], to: Q.Foot, gap: J * 0.5 }, fine);

  // --- The roof ----------------------------------------------------------------------
  if (high) {
    // The cap over the sleeper; its front part is the air deflector.
    const line = stroke([[back - 0.2, top - 0.42], [front - 1.2, top - 0.5], [front - 0.7, shield + 0.2], [front, shield + 0.13]], 0.3);
    cutFine(skin, { g: (x, y) => line(x) - y, from: [Q.Body], to: Q.Cap, gap: J }, fine);
  } else cutFine(skin, { g: (x, y, z) => Math.max(z - half + 0.24, shield + 0.09 - y, back + 0.1 - x, x - front + 0.62), from: [Q.Body], to: Q.Cap, gap: J * 0.7 }, fine);

  fitCab();
  return panelsOf(skin, [
    [Q.Body, "paint", 0.014], [Q.Door, "paint", 0.014], [Q.Locker, "paint", 0.014], [Q.Flap, "paint", 0.014], [Q.Corner, "paint", 0.014], [Q.Bumper, "paint", 0.014], [Q.Cap, "paint", 0.014],
    [Q.Trim, "trim", 0.008], [Q.Edge, "trim", 0.008], [Q.Frame, "trim", 0.01], [Q.Foot, "trim", 0.01], [Q.Well, "trim", 0.03],
    [Q.SideGlass, "glass", 0], [Q.Window, "glass", 0], [Q.Screen, "glass", 0], [Q.Grille, "opening", 0], [Q.Intake, "opening", 0], [Q.Lamp, "lamp", 0.01],
  ]);

  // --- What is fixed to it --------------------------------------------------------------
  function fitCab(): void {
    const { clear, solid, head, onlySolid } = fit;
    const from = front + 0.05;
    // The sun visor: a tinted blade over the windscreen on three brackets.
    const vy = shield + 0.07;
    const blade = acrossFace(f, 1, from, vy, 0, half - 0.24, 0.075, 12);
    const tip = blade[blade.length - 1]!;
    blade.push([tip[0] - 0.05, vy, tip[2] + 0.055]);
    clear.finish(trim);
    clear.with([0, 0, 0], () => rail(clear, blade.map((q): Vec3 => [q[0], q[1] - 0.045, q[2]]), 0.012, 0.15, 0.005));
    for (const z of [0.32, half - 0.34]) solid.finish(F.Black).with([faceX(f, 1, from, vy, z) + 0.035, vy, z], () => solid.box(0.085, 0.03, 0.02, 0.004));

    // Grille and intake.
    const n = Math.max(3, Math.round((gTop - gLow) / 0.085));
    louvres(solid, f, 1, from, 0, (y) => gHalf - 0.03 - (0.1 * (gTop - y)) / (gTop - gLow), gLow + 0.03, gTop - 0.03, n, F.Black, -0.006, 0.46);
    if (iTop - low > 0.2) louvres(solid, f, 1, from, 0, half - 0.645, low + 0.135, iTop - 0.015, 3, F.Black, -0.012, 0.3);
    plate(solid, f, 1, from, (iTop + bumperTop) / 2 + 0.015);

    // Lamps: two units and a light strip along the lower edge.
    const spot = (d: number, y: number) => onFace(f, front, u, L.from - 0.1, half - 0.03, d, y);
    const mid = (lampTop + lampLow) / 2 + 0.016;
    const r = Math.min(0.062, (lampTop - lampLow) * 0.27);
    for (const [d, k] of [[L.from + 0.13, 0.86], [L.from + 0.3, 1]] as const) {
      const q = spot(d, mid);
      unitLamp(fit, [q[0] - 0.05, q[1], q[2]], r * k);
    }
    const strip = Array.from({ length: 15 }, (_, i): Vec3 => {
      const t = i / 14;
      const q = spot(L.from + 0.07 + 0.46 * t, lampLow + 0.045 + 0.022 * Math.max(0, 1 - t * 2.6) + 0.13 * Math.max(0, (t - 0.72) / 0.28) ** 1.6);
      return [q[0] - 0.012, q[1], q[2] - 0.004];
    });
    head.tube(strip, 0.0065, 0);

    // Three wipers that work together, from the same side.
    for (const z of [half - 0.3, 0.28, -half + 0.86]) wiper(onlySolid, f, from, [z, belt + 0.005], [z - 0.42, belt + 0.1], 0.6, 0);

    // Mirrors on two arms, the kerb mirror over the door, one in front.
    const mz = half + 0.17;
    const mx = front - 0.2;
    const my = (belt + shield) / 2 + 0.04;
    const foot = (y: number): Vec3 => [front - 0.36, y, sideZ(f, half + 0.05, front - 0.36, y) - 0.01];
    const tall = Math.min(0.84, shield - belt - 0.06);
    mirror(clear, [mx, my, mz], 0.27, tall, [foot(my + tall * 0.43), foot(my - tall * 0.43)]);
    clear.with([front - 0.62, shield + 0.055, half + 0.055], () => {
      clear.finish(trim).with([0, -0.0, -0.06], () => clear.box(0.05, 0.026, 0.12, 0.008));
      clear.finish(paint).box(0.3, 0.06, 0.17, 0.028);
    }, [0.25, 0, 0]);

    // Handles: the door's, low where one reaches it from the ground, and
    // the rails one climbs up by.
    handle(clear, f, doorRear + 0.17, doorFoot + 0.17, half + 0.05);
    const grab = back > front - 2 ? doorRear + 0.05 : doorRear - 0.055;
    const gz = (y: number): Vec3 => [grab, y, sideZ(f, half + 0.05, grab, y)];
    if (room > 0.55) solid.finish(F.Black).tube([gz(belt - 0.2), [grab, belt - 0.2, gz(belt - 0.2)[2] + 0.045], [grab, belt + 0.55, gz(belt + 0.55)[2] + 0.045], gz(belt + 0.55)], 0.012, 0.03);

    // Steps: recessed treads with a grid, open to the outside.
    if (stepped) {
      const count = 3;
      const y0 = low + 0.12;
      const gap = (wellTop - 0.04 - y0) / count;
      const w = s1 - s0 - 0.03;
      const cx = (s0 + s1) / 2 + 0.005;
      for (let i = 0; i < count; i++) {
        const y = y0 + gap * i;
        const z = sideZ(f, half + 0.05, cx, y);
        solid.with([cx, y, z - 0.115], () => {
          solid.finish(F.Black).with([0, -0.02, 0], () => solid.box(w, 0.018, 0.21, 0.004));
          solid.finish(F.Alu);
          for (let k = 0; k < 6; k++) solid.with([0, -0.004, -0.085 + k * 0.034], () => solid.box(w - 0.03, 0.014, 0.013, 0.003));
          solid.finish(F.Black).with([0, gap / 2 - 0.01, -0.112], () => solid.box(w, gap + 0.004, 0.014, 0.003));
        });
      }
      for (const e of [-1, 1]) solid.finish(F.Black).with([cx + (e * w) / 2, (y0 + wellTop) / 2 - 0.02, sideZ(f, half + 0.05, cx, 0.8) - 0.115], () => solid.box(0.012, wellTop - y0, 0.21, 0.003));
    }

    // The mudguard behind the front wheel, under the cab.
    const w0 = h.wheels.find((q) => q.front)!;
    guard(clear.finish(trim), fx, p.r, arch - 0.012, 96, 188, w0.z - w0.width / 2 - 0.05, half - 0.03, 0.01);

    // Lights along the edge of the roof and an indicator on the side.
    const ry = high ? shield + 0.33 : top - 0.07;
    for (const z of high ? [half - 0.3] : [half - 0.42]) {
      const x = faceX(f, 1, from, ry, z);
      marker(fit, [x + 0.002, ry, z], "x", 0.12, 0.03);
    }
    marker(fit, [front - 0.31, bumperTop + 0.15, sideZ(f, half + 0.05, front - 0.31, bumperTop + 0.15) + 0.002], "z", 0.1, 0.035);
  }
}

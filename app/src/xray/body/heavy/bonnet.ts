// The American conventional: a long bonnet that narrows to a tall grille,
// wide wings over the front wheels with the lamps in them, a heavy bumper,
// and behind the bonnet the cab with its sleeper, whose roof rises to the
// height of the trailer.
import type { Vec3 } from "../../layout";
import { F } from "../../parts/kit";
import { distanceTo, outline, smax, smin, step01, stroke } from "../curves";
import type { BodyInput, HeavyInput } from "../input";
import type { Field } from "../mesh";
import type { BodyPanel } from "../panels";
import { faceCut, J, sideCut, sleeper, whole, type C } from "./cab";
import { acrossFace, faceX, guard, handle, louvres, marker, mirror, onFace, plate, rail, sideZ, trim, unitLamp, wiper, type Fittings } from "./fittings";
import { cutFine, panelsOf, skinOf, type Fine } from "./skin";

const Q = { Cab: 0, Door: 1, Trim: 2, SideGlass: 3, Edge: 4, Screen: 5, Bonnet: 6, Grille: 7, Bumper: 8, Lamp: 9, Intake: 10, Locker: 11, Cap: 12, Window: 13, Frame: 14, Foot: 15, Hole: 99 };

export function conventional(b: BodyInput, h: HeavyInput, fine: Fine, fit: Fittings): BodyPanel[] {
  const { plan: p } = h;
  const half = b.width / 2;
  const front = p.xF;
  const back = p.cabBack;
  const top = p.cabHeight;
  const cowl = p.cowlX;
  const { belt } = p;
  const shield = Math.min(p.shieldTop, top - 0.1);
  const roofY = Math.min(shield + 0.12, top);
  const high = top > shield + 0.45;
  const fx = p.frontAxle;
  const r = p.r;
  const arch = r + 0.09;
  const low = p.clearance + 0.03;
  // The foot of the cab and of the bonnet's sides.
  const sill = r * 2 - 0.02;

  // --- The bonnet with its wings ----------------------------------------------------
  const crown = stroke([[cowl - 0.4, belt + 0.06], [cowl, belt + 0.02], [cowl + 0.6, belt - 0.07], [front - 0.5, 1.76], [front - 0.14, 1.63], [front + 0.05, 1.48]], 0.35);
  const waist = stroke([[cowl - 0.2, half - 0.24], [cowl + 0.3, half - 0.29], [fx, half - 0.46], [front - 0.3, half - 0.66], [front, half - 0.74]], 0.4);
  const nose = stroke([[0.7, -0.075], [0.95, -0.07], [1.3, -0.085], [1.5, -0.12], [1.62, -0.2], [1.8, -0.5]], 0.09);
  // How much longer than across a line leaning like c is: turns a distance
  // along x into one square to the surface.
  const lean = (c: (y: number) => number, y: number) => Math.hypot(1, (c(y + 0.01) - c(y - 0.01)) / 0.02);
  const bonnet: Field = (x, y, z) => {
    let d = smax(z - waist(x) + 0.1 * (y - 1.2) + 0.12 * Math.max(0, y - 1.45) ** 2, (y - crown(x) + 0.1 * z * z) * 0.98, 0.2);
    d = smax(d, (x - front - nose(y) + 0.14 * z * z) / lean(nose, y), 0.09);
    return smax(d, cowl - 0.25 - x, 0.02);
  };
  const wingTop = stroke([[fx - 1.0, 1.2], [fx - 0.6, 1.36], [fx, 1.43], [fx + 0.35, 1.42], [front - 0.25, 1.34], [front, 1.22]], 0.3);
  const wingFront = stroke([[0.75, -0.13], [1.12, -0.13], [1.22, -0.17], [1.36, -0.32], [1.5, -0.6]], 0.08);
  const wing: Field = (x, y, z) => {
    let d = smax(z - half + 0.02 + 0.05 * step01(fx + 0.5, front, x), (y - wingTop(x) + 0.07 * Math.max(0, z - 0.6)) * 0.98, 0.13);
    d = smax(d, (x - front - wingFront(y) + 0.042 * z ** 4) / lean(wingFront, y), 0.14);
    return smax(d, fx - arch - 0.22 + 0.12 * (y - 1) - x, 0.06);
  };
  const bumperTop = 0.8;
  const bumper: Field = (x, y, z) => {
    let d = smax(z - half + 0.025, x - front + 0.02 + 0.045 * z * z + 0.05 * z ** 6 * 0.3 + 0.1 * Math.max(0, 0.45 - y), 0.17);
    d = smax(d, Math.abs(y - (bumperTop + low) / 2) - (bumperTop - low) / 2, 0.045);
    return smax(d, fx + 0.2 - x, 0.02);
  };

  // --- The cab ------------------------------------------------------------------------
  const wall = stroke([[0.8, half - 0.075], [1.2, half - 0.07], [belt, half - 0.08], [shield, half - 0.135], [top, half - (high ? 0.17 : 0.15)]], 0.2);
  // The sleeper is a little wider than the doors.
  const side = (x: number, y: number) => wall(y) + 0.035 * step01(cowl - 1.2, cowl - 1.75, x) - 0.05 * step01(cowl - 0.6, cowl + 0.1, x);
  const rake = (shield - belt - 0.05) / 0.42;
  const slope = Math.hypot(1, rake);
  const sweepZ = (z: number) => 0.11 * z * z + 0.035 * z ** 4;
  const roof = high
    ? stroke([[back - 0.4, top - 0.006], [back + 0.5, top - 0.004], [cowl - 1.8, top - 0.08], [cowl - 1.2, roofY + (top - roofY) * 0.48], [cowl - 0.72, roofY + 0.07], [cowl - 0.45, roofY - 0.02], [cowl, roofY - 0.12]], 0.36)
    : stroke([[back - 0.4, roofY - 0.05], [back + 0.4, roofY], [cowl - 0.75, roofY], [cowl - 0.45, roofY - 0.03], [cowl, roofY - 0.14]], 0.25);
  const cab: Field = (x, y, z) => {
    let d = smax(z - side(x, y), (y - roof(x) + 0.05 * z * z) * (high ? 0.8 : 0.98), 0.13);
    d = smax(d, (y - belt - 0.05 - (cowl + 0.03 - x - sweepZ(z)) * rake) / slope, 0.1);
    d = smax(d, x - cowl - 0.04, 0.03);
    d = smax(d, back - x, 0.06);
    return smax(d, sill - 0.06 - y, 0.03);
  };
  const f: Field = (x, y, zz) => {
    const z = Math.abs(zz);
    const shell = smax(smin(bonnet(x, y, z), wing(x, y, z), 0.15), 0.76 - y, 0.02);
    return smin(smin(shell, bumper(x, y, z), 0.03), cab(x, y, z), 0.025);
  };
  const skin = skinOf(f, { min: [back - 0.1, low - 0.12, 0], max: [front + 0.1, top + 0.1, half + 0.1] }, 0.045, fine);

  // --- Openings below, and the three big pieces -----------------------------------------
  const wheel = (x: number, y: number) => Math.hypot(x - fx, y - r) - arch;
  const under = (x: number, y: number) => Math.min(Math.max(y - sill, x - fx), Math.max(y - 0.83, x - front + 0.62), y - low - 0.012);
  cutFine(skin, { g: (x, y) => smin(under(x, y), wheel(x, y), 0.03), from: [Q.Cab], to: Q.Hole }, fine);
  cutFine(skin, { g: (x, y) => Math.max(y - bumperTop - 0.012, fx - x), from: [Q.Cab], to: Q.Bumper, gap: J }, fine);
  const split = cowl + 0.052;
  cutFine(skin, { g: (x, y, z) => Math.max(split - x - 0.05 * z * z, y - belt - 0.2), from: [Q.Cab], to: Q.Bonnet, gap: J }, fine);

  // --- The cab's side ------------------------------------------------------------------
  const doorFoot = sill + 0.05;
  const doorRear = cowl - 1.2;
  const doorTop = shield + 0.015;
  const edge = stroke([[doorFoot - 0.2, cowl - 0.075], [belt, cowl - 0.075], [belt + 0.12, cowl - 0.11], [doorTop, cowl - 0.52]], 0.1);
  const door: C[] = [[doorRear, doorFoot, 0.05], [doorRear, doorTop, 0.07], [edge(doorTop), doorTop, 0.07], [edge(belt + 0.06), belt + 0.06, 0.2], [edge(doorFoot), doorFoot, 0.06]];
  cutFine(skin, { g: sideCut(door, 0.05, half - 0.4), from: [Q.Cab], to: Q.Door, gap: J }, fine);
  const pane = (i: number): C[] => [
    [doorRear + 0.055 + i, belt + 0.02 + i, 0.05], [doorRear + 0.055 + i, doorTop - 0.05 - i, 0.055], [edge(doorTop) - 0.05 - i * 1.2, doorTop - 0.05 - i, 0.06],
    [edge(belt + 0.06) - 0.06 - i * 1.4, belt + 0.06, 0.08], [edge(belt - 0.1) - 0.09 - i * 1.4, belt - 0.12 + i, 0.05], [cowl - 0.5, belt - 0.12 + i, 0.14], [cowl - 0.72, belt + 0.02 + i, 0.14],
  ];
  cutFine(skin, { g: sideCut(pane(0), 0.05, half - 0.4), from: [Q.Door], to: Q.Trim }, fine);
  cutFine(skin, { g: sideCut(pane(0.028), 0.04, half - 0.4), from: [Q.Trim], to: Q.SideGlass }, fine);
  const long = doorRear - back > 0.9;
  if (long) sleeper(skin, [Q.Cab, Q.Locker, Q.Frame, Q.Window], back + 0.22, doorRear - 0.35, sill + 0.1, belt - 0.12, shield, half - 0.4, fine);

  // --- Windscreen, cap -------------------------------------------------------------------
  const inCab = (g: Field): Field => (x, y, z) => Math.max(g(x, y, z), x - cowl - 0.045);
  const screen = (i: number, foot: number): C[] => whole([[half - 0.2 - i, belt + 0.075 + foot, 0.09], [half - 0.285 - i, shield - i, 0.08]]);
  cutFine(skin, { g: inCab(faceCut(screen(0, 0), 0.08, 1, cowl - 0.85)), from: [Q.Cab], to: Q.Edge, gap: J * 0.7 }, fine);
  cutFine(skin, { g: inCab(faceCut(screen(0.04, 0.05), 0.06, 1, cowl - 0.85)), from: [Q.Edge], to: Q.Screen }, fine);
  if (high) {
    const line = stroke([[back - 0.2, roofY + 0.16], [cowl - 1.5, roofY + 0.14], [cowl - 0.75, roofY], [cowl, roofY - 0.05]], 0.35);
    cutFine(skin, { g: (x, y) => line(x) - y, from: [Q.Cab], to: Q.Cap, gap: J }, fine);
  }

  // --- The front ----------------------------------------------------------------------------
  const { grille, headlight } = b.profile;
  const gTop = 1.535;
  const gLow = Math.max(bumperTop + 0.08, gTop - grille.height + 0.16);
  const gHalf = Math.min(grille.width + 0.03, waist(front) - 0.06);
  const opening = (i: number): C[] => whole([[gHalf + 0.02 - i, gLow + i, 0.05], [gHalf + 0.03 - i, gLow + 0.3, 0.3], [gHalf - 0.05 - i, gTop - i, 0.08]]);
  cutFine(skin, { g: faceCut(opening(0), 0.06, 1, front - 0.35), from: [Q.Bonnet], to: Q.Frame, gap: J * 0.6 }, fine);
  cutFine(skin, { g: faceCut(opening(0.03), 0.045, 1, front - 0.35), from: [Q.Frame], to: Q.Grille }, fine);
  const lampTop = Math.min(b.profile.noseTop - headlight.drop - 0.05, 1.35);
  const lampLow = lampTop - headlight.height - 0.05;
  const u = (x: number, z: number) => z + 0.6 * Math.max(0, front - 0.17 - x);
  const L = { from: half - 0.45, to: half + 0.1 };
  const lampShape = distanceTo(outline([[L.from + 0.02, lampLow, 0.04], [L.from, lampTop - 0.05, 0.04], [L.from + 0.2, lampTop - 0.004, 0.1], [L.to, lampTop + 0.01, 0.03], [L.to - 0.03, lampLow + 0.07, 0.04], [L.from + 0.36, lampLow, 0.08]], 0.03));
  const lampCut = (grow: number): Field => (x, y, z) => Math.max(lampShape(u(x, z), y) - grow, front - 0.62 - x);
  cutFine(skin, { g: lampCut(0.014), from: [Q.Bonnet], to: Q.Frame, gap: J * 0.6 }, fine);
  cutFine(skin, { g: lampCut(0), from: [Q.Frame], to: Q.Lamp }, fine);
  cutFine(skin, { g: faceCut(whole([[0.5, low + 0.12, 0.03], [0.54, bumperTop - 0.1, 0.03]]), 0.03, 1, front - 0.4), from: [Q.Bumper], to: Q.Intake, gap: J * 0.6 }, fine);
  cutFine(skin, { g: (_x, y) => y - low - 0.055, from: [Q.Bumper], to: Q.Foot, gap: J * 0.5 }, fine);
  fitCab();
  return panelsOf(skin, [
    [Q.Cab, "paint", 0.014], [Q.Door, "paint", 0.014], [Q.Bonnet, "paint", 0.014], [Q.Bumper, "paint", 0.014], [Q.Locker, "paint", 0.014], [Q.Cap, "paint", 0.014],
    [Q.Trim, "trim", 0.008], [Q.Edge, "trim", 0.008], [Q.Frame, "trim", 0.01], [Q.Foot, "trim", 0.01],
    [Q.SideGlass, "glass", 0], [Q.Window, "glass", 0], [Q.Screen, "glass", 0], [Q.Grille, "opening", 0], [Q.Intake, "opening", 0], [Q.Lamp, "lamp", 0.01],
  ]);

  // --- What is fixed to it --------------------------------------------------------------
  function fitCab(): void {
    const { clear, solid, head, onlySolid } = fit;
    const from = front + 0.05;
    // Bright bars across the grille, a bright frame round it.
    // They end at the frame, which narrows upwards.
    const reach = (y: number) => gHalf - 0.012 - 0.08 * step01(gLow + 0.3, gTop, y);
    louvres(solid, f, 1, from, 0, reach, gLow + 0.05, gTop - 0.05, 7, F.Chrome, -0.004, 0.3);
    for (let i = 1; i < 6; i++) {
      const z = (gHalf * i) / 6;
      solid.finish(F.Black).tube([0.06, 0.5, 0.94].map((t): Vec3 => {
        const y = gLow + (gTop - gLow) * t;
        return [faceX(f, 1, from, y, z) - 0.022, y, z];
      }), 0.004, 0);
    }
    const ring: Vec3[] = [];
    const line = outline(opening(0.012), 0.055);
    line.forEach(([z0, y0], i) => {
      const [z1, y1] = line[(i + 1) % line.length]!;
      const n = Math.ceil(Math.hypot(z1 - z0, y1 - y0) / 0.05);
      for (let k = 0; k < n; k++) {
        const z = z0 + ((z1 - z0) * k) / n;
        const y = y0 + ((y1 - y0) * k) / n;
        if (z > 0.02) ring.push([faceX(f, 1, from, y, z) + 0.006, y, z]);
      }
    });
    // It starts and ends in the middle.
    const start = ring.findIndex((q, i) => Math.abs(q[1] - ring[(i + ring.length - 1) % ring.length]![1]) > 0.3);
    const loop = start > 0 ? [...ring.slice(start), ...ring.slice(0, start)] : ring;
    const closed = [[loop[0]![0], loop[0]![1], 0], ...loop, [loop[loop.length - 1]![0], loop[loop.length - 1]![1], 0]] as Vec3[];
    solid.finish(F.Chrome).tube(closed, 0.011, 0);
    louvres(solid, f, 1, from, 0, 0.5, low + 0.14, bumperTop - 0.115, 3, F.Black, -0.012, 0.34);
    plate(solid, f, 1, from, bumperTop - 0.045);
    // Tow hooks' covers and fog lamps in the bumper.
    for (const z of [0.68, 0.84]) {
      const y = (low + bumperTop) / 2 - 0.01;
      unitLamp(fit, [faceX(f, 1, from, y, z) - 0.012, y, z], 0.05);
    }

    // Lamps.
    const spot = (d: number, y: number) => onFace(f, front, u, L.from - 0.12, half - 0.03, d, y);
    const mid = (lampTop + lampLow) / 2 + 0.005;
    for (const [d, k] of [[L.from + 0.11, 1], [L.from + 0.26, 0.92]] as const) {
      const q = spot(d, mid);
      unitLamp(fit, [q[0] - 0.05, q[1], q[2]], Math.min(0.055, (lampTop - lampLow) * 0.27) * k);
    }
    head.tube(Array.from({ length: 13 }, (_, i): Vec3 => {
      const t = i / 12;
      const q = spot(L.from + 0.06 + 0.43 * t, lampLow + 0.03 + 0.075 * step01(0.55, 1, t));
      return [q[0] - 0.012, q[1], q[2] - 0.004];
    }), 0.006, 0);

    // Sun visor over the windscreen, five marker lamps on the roof edge.
    const roofFront = cowl + 0.1;
    const vy = shield + 0.03;
    const blade = acrossFace(f, 1, roofFront, vy, 0, half - 0.33, 0.055, 10).map((q): Vec3 => [q[0], q[1] - 0.03, q[2]]);
    rail(clear.finish(trim), blade, 0.012, 0.12, 0.005);
    const my0 = roofY + 0.03;
    for (const z of [0, 0.34, half - 0.4]) {
      const y = high ? my0 + 0.12 : my0 - 0.075;
      const x = faceX(f, 1, roofFront, y, z);
      if (z > 0) marker(fit, [x + 0.004, y, z], "x", 0.1, 0.028);
      else {
        // The one in the middle: its left half.
        solid.finish(F.Black).with([x + 0.004, y, 0.0285], () => solid.box(0.014, 0.042, 0.057, 0.003));
        solid.finish(F.Orange).with([x + 0.012, y, 0.025], () => solid.box(0.012, 0.028, 0.05, 0.003));
      }
    }
    for (const z of [0.72, -0.12]) wiper(onlySolid, f, roofFront, [z, belt + 0.1], [z - 0.42, belt + 0.21], 0.62, 0);

    // Mirrors on the doors and round ones on the wings.
    const my = (belt + shield) / 2 + 0.02;
    const foot = (y: number): Vec3 => {
      const x = edge(y) - 0.02;
      return [x, y, sideZ(f, half + 0.05, x, y) - 0.01];
    };
    mirror(clear, [cowl - 0.04, my, half + 0.12], 0.24, Math.min(0.74, shield - belt - 0.12), [foot(my + 0.28), foot(my - 0.28)]);
    const wx = fx + 0.18;
    const wz = half - 0.2;
    const wy = topY(wx, wz);
    solid.finish(F.Black).tube([[wx, wy - 0.01, wz], [wx + 0.01, wy + 0.16, wz + 0.02], [wx - 0.03, wy + 0.3, wz + 0.05]], 0.011, 0.05);
    mirror(clear, [wx - 0.02, wy + 0.36, wz + 0.06], 0.17, 0.19, [], 0.12, false);

    handle(clear, f, doorRear + 0.18, belt - 0.2, half + 0.05);
    // The rail to climb up by behind the door.
    const gx = doorRear - 0.1;
    const gz = (y: number): Vec3 => [gx, y, sideZ(f, half + 0.05, gx, y)];
    solid.finish(F.Chrome).tube([gz(sill + 0.25), [gx, sill + 0.25, gz(sill + 0.25)[2] + 0.05], [gx, belt + 0.45, gz(belt + 0.45)[2] + 0.05], gz(belt + 0.45)], 0.014, 0.03);
    // The rubber latch of the bonnet and the lamp on the wing.
    marker(fit, [fx - arch - 0.05, 1.2, sideZ(f, half + 0.05, fx - arch - 0.05, 1.2) + 0.003], "z", 0.1, 0.034);
    const lx = split;
    solid.finish(F.Rubber).with([lx, 1.52, sideZ(f, half + 0.05, lx, 1.52) + 0.01], () => solid.box(0.15, 0.036, 0.022, 0.008));
    // The inner mudguard behind the front wheel.
    const w0 = h.wheels.find((q) => q.front)!;
    guard(clear.finish(trim), fx, r, arch - 0.012, 100, 186, w0.z - w0.width / 2 - 0.05, half - 0.06, 0.01);
  }

  function topY(x: number, z: number): number {
    let y = 2;
    for (let i = 0; i < 60; i++) {
      const d = f(x, y, z);
      if (d < 0.0005) break;
      y -= d * 0.8;
    }
    return y;
  }
}

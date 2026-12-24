// The body of a car as one smooth function, after the numbers of shape.ts:
// the side with its sill, its light line and shoulder and the glass house
// leaning in above it, the bonnet, windscreen and roof, the front with its
// bumper and the rear with tailgate and spoiler. Where two of them meet they
// run into each other over a radius, as pressed sheet metal does.
//
// Own work from proportions, like shape.ts: no drawing, scan or model of a
// car went into it.
import { hullOf, type BodyInput } from "./input";
import type { Field } from "./mesh";
import { smax, smin, step01, stroke, type Curve } from "./curves";

export interface CarSurface {
  f: Field;
  // Half the width of the side at a point of the side view.
  side: (x: number, y: number) => number;
  belt: Curve;
  light: Curve;
  roof: Curve;
  hood: Curve;
  // The front and the rear end at a height, in the middle of the car.
  nose: Curve;
  tail: Curve;
  // How far the ends sweep back towards the sides.
  noseSweep: (z: number) => number;
  tailSweep: (z: number) => number;
  // The base of the windscreen in the middle, and its sweep.
  cowl: number;
  screenSweep: (z: number) => number;
  // Radius of the wheel openings.
  arch: number;
  sill: number;
  // A tailgate up to the roof; no roof; a cab with a flat back.
  gate: boolean;
  roofless: boolean;
  cab: boolean;
  // Height of the windscreen over the bonnet at an x in the middle.
  screen: (x: number) => number;
  // The foot of the rear window of a car with a boot lid.
  paneFoot: number;
  // How far in the opening for the wheel of an axle reaches.
  wellFrom: (axle: number) => number;
  // Key points of the side view in metres.
  at: { front: number; rear: number; roofFront: number; roofRear: number; roofRearY: number; roofFrontY: number; tail: number; noseTop: number; tailTop: number };
}

export function carSurface(layout: BodyInput): CarSurface {
  const { shape, frontAxle, rearAxle, arches } = layout;
  const openings = [...arches.front, ...arches.rear];
  const hull = hullOf(layout);
  const p = hull.profile;
  const H = hull.height;
  const half = hull.width / 2;
  const front = hull.front;
  const rear = hull.xAt(Math.max(0, p.open));
  const R = layout.wheel;
  const arch = R + 0.036;
  const sill = p.clearance + 0.02;
  const cowl = hull.xAt(p.cowl);
  const cowlY = hull.belt + 0.02;
  const roofFront = hull.xAt(p.roofFront);
  const roofFrontY = hull.top(p.roofFront);
  const roofRear = hull.xAt(p.roofRear);
  const roofRearY = hull.top(p.roofRear);
  const tailX = hull.xAt(p.tail);
  const { noseTop, tailTop } = p;
  const gate = shape.style === "hatchback" || shape.style === "estate" || shape.style === "suv" || shape.style === "van";
  // Only a windscreen and no roof; the cab of a pickup, which ends in a wall.
  // 0 a car, 1 a box with flat sides and tight edges (an off-roader), below
  // 0 a rounder one.
  const box = Math.min(1.2, Math.max(-0.6, (shape.section - 5) / 2.5));
  // How far the ends run back towards the corners, 1 for a usual car.
  const noseBow = Math.min(1.45, Math.max(0.4, 4.5 / shape.noseRound));
  const tailBow = Math.min(1.45, Math.max(0.4, 7 / shape.tailRound));
  const roofless = shape.style === "roadster";
  const cab = shape.style === "pickup";

  const belt: Curve = (x) => hull.beltAt(hull.station(x));
  // The light line: from behind the front wheel to the tail lamp.
  const light: Curve = stroke([[rear, belt(rear) - 0.105], [rearAxle, belt(rearAxle) - 0.118], [cowl, belt(cowl) - 0.135], [front, belt(cowl) - 0.175]], 0.5);

  // --- The side ------------------------------------------------------------
  const plan = stroke(
    [[rear - 0.25, half - 0.2], [rear + 0.32, half - 0.075], [rearAxle, half - 0.012], [(frontAxle + rearAxle) / 2, half], [frontAxle - 0.1, half - 0.008], [front - 0.45, half - 0.055], [front + 0.2, half - 0.2]],
    0.42,
  );
  // How far the side stands back from its widest line. Below the light line
  // over the share of the height from sill to line, above it up to the
  // window line.
  const lower = stroke(
    [[-0.12, 0.13], [0.0, 0.062], [0.055, 0.03], [0.1, 0.026], [0.13, 0.04], [0.3, 0.03], [0.58, 0.007], [0.76, 0.004], [0.93, 0.0055], [1.0, 0.0], [1.1, -0.006]],
    0.055,
  );
  const upper = stroke([[-0.1, 0], [0, 0.0], [0.09, 0.011], [0.55, 0.021], [0.86, 0.036], [1.0, 0.055], [1.25, 0.1]], 0.14);
  // Both meet at the light line and leave no step there or at the window line.
  const lowerEnd = lower(1);
  const upperEnd = upper(0);
  const flat = 1 - 0.55 * box;
  const ledgeFoot = (upper(1) - upperEnd) * flat;
  const lean = (shape.tumblehome * half) / Math.max(0.25, H - hull.belt - 0.05);
  // The glass house grows narrower towards the windscreen and the tail.
  const cabin = cowl - 0.75 - roofRear;
  const houseRear = Math.min(rearAxle + 0.1, roofRear + cabin * 0.4);
  const houseMid = Math.min(rearAxle + 0.9, roofRear + cabin * 0.8);
  const house = stroke([[Math.min(roofRear - 0.35, houseRear - 0.4), 0.115], [houseRear, 0.032], [houseMid, 0], [cowl - 0.75, 0], [cowl, 0.03], [cowl + 0.4, 0.08]], 0.5);
  const lastPane = hull.xAt(p.dlo[2]);
  const side = (x: number, y: number): number => {
    const t = light(x);
    const b = belt(x);
    let inset: number;
    if (y <= t) inset = (lower((y - sill) / (t - sill)) - lowerEnd) * flat;
    else if (y <= b) inset = (upper((y - t) / (b - t)) - upperEnd) * flat;
    else {
      const up = y - b;
      // The panes stand back from the shoulder; behind the last one the
      // pillar grows out of it without a step.
      const ledge = 0.014 + 0.012 * step01(lastPane - 0.25, lastPane + 0.1, x);
      const k = step01(0, 0.03, up);
      inset = ledgeFoot + up * (0.55 - 0.55 * k) + ledge * k + up * lean + 0.05 * up * up + house(x) * (1 - 0.6 * box) * step01(-0.02, 0.4, up);
    }
    // The lips round the wheels stand out a little and run out softly.
    let flare = 0;
    for (const wx of openings) {
      const dx = x - wx;
      const dy = y - R;
      if (Math.abs(dx) > arch + 0.2 || dy > arch + 0.2) continue;
      const d = Math.hypot(dx, dy) - arch;
      const q = d < 0 ? 1 : d < 0.032 ? 1 - 0.18 * (d / 0.032) : 0.82 * Math.exp(-(((d - 0.032) / 0.06) ** 2));
      flare = Math.max(flare, q);
    }
    return plan(x) - inset + flare * Math.min(0.02, inset + 0.004) * step01(sill - 0.1, sill + 0.12, y);
  };

  // --- Seen from above --------------------------------------------------------
  const noseX = front - 0.12;
  const hood = stroke([[cowl - 2, cowlY - 0.8], [cowl - 0.9, cowlY - 0.25], [cowl - 0.35, cowlY + 0.03], [cowl + 0.02, cowlY], [(cowl + noseX) / 2, noseTop + 0.05 + (cowlY - noseTop - 0.05) * 0.62], [noseX, noseTop + 0.046], [front + 0.1, noseTop - 0.05]], 0.3);
  const roof = stroke(
    [
      [roofRear - 0.5, roofRearY - 0.075],
      [roofRear, roofRearY],
      ...[0.2, 0.4, 0.6, 0.8].map((t): [number, number] => {
        const x = roofRear + (roofFront - roofRear) * t;
        return [x, hull.top(hull.station(x))];
      }),
      [roofFront, roofFrontY + 0.004],
      [roofFront + 0.5, roofFrontY - 0.14],
    ],
    0.3,
  );
  // The windscreen: a line in the middle, a little bowed, swept back
  // towards the pillars.
  const rake = (roofFrontY - cowlY) / (cowl - roofFront);
  const rakeLength = Math.hypot(1, rake);
  const screenSweep = (z: number) => (1 - 0.65 * box) * (0.24 * z * z + 0.1 * z ** 4);

  // --- The ends -------------------------------------------------------------------
  // Short overhangs leave less room for it before the wheel.
  const sweepRoom = (over: number, full: number) => Math.min(1, Math.max(0.2, (over - arch - 0.03) / full));
  const atSide = half - 0.06;
  // Nor does a wheel under the middle of the nose take any.
  const frontRoom = sweepRoom(arches.front.length ? front - frontAxle : Infinity, noseBow * (0.13 * atSide ** 2 + 0.46 * atSide ** 6) + 0.05);
  const ny = (share: number) => sill + (noseTop - sill) * share;
  const nose = stroke(
    [[ny(-0.1), -0.165 * frontRoom], [ny(0.0), -0.11 * frontRoom], [ny(0.09), -0.068 * frontRoom], [ny(0.2), -0.04 * frontRoom], [ny(0.45), -0.014], [ny(0.64), 0], [ny(0.76), -0.004], [ny(0.86), -0.026], [ny(1.0), -0.055], [ny(1.12), -0.12], [ny(1.12) + 0.5, -0.42]],
    0.07,
  );
  const noseSweep = (z: number) => frontRoom * noseBow * (0.13 * z * z + 0.46 * z ** 6);
  const ty = (share: number) => sill + (tailTop - sill) * share;
  const glassFoot = tailX - rear;
  const glassHead = roofRear - rear;
  const lip = gate ? 0.075 : 0;
  const tail = stroke(
    cab
      ? [[sill - 0.1, 0.012], [H - 0.4, 0], [roofRearY - 0.05, 0.012], [roofRearY + 0.1, 0.03]]
      : gate
      ? [
          [ty(-0.1), 0.26], [ty(0.02), 0.12], [ty(0.12), 0.045], [ty(0.3), 0.012], [ty(0.5), 0.0], [ty(0.565), 0.006, 0.02], [ty(0.6), 0.04, 0.02],
          [ty(0.8), 0.052], [ty(0.93), glassFoot - 0.045], [ty(1.0), glassFoot - 0.012],
          [roofRearY - 0.075, glassHead - (0.075 * (glassHead - glassFoot)) / (roofRearY - tailTop) - 0.012, 0.03],
          [roofRearY - 0.045, glassHead - lip, 0.02], [roofRearY - 0.008, glassHead - lip - 0.004, 0.03], [roofRearY + 0.1, glassHead - lip + 0.03],
        ]
      : [[ty(-0.1), 0.26], [ty(0.02), 0.12], [ty(0.12), 0.045], [ty(0.3), 0.012], [ty(0.5), 0.0], [ty(0.58), 0.02], [ty(0.8), 0.035], [ty(0.98), 0.03], [ty(1.2), 0.08]],
    0.06,
  );
  const tailSweep = cab ? (z: number) => 0.03 * z * z : (z: number) => tailBow * (0.075 * z * z + 0.34 * z ** 6);
  // The rear window of a car with a boot lid: a second slope from the roof.
  const backRake = (roofRearY - tailTop) / Math.max(0.05, roofRear - tailX);
  const backLength = Math.hypot(1, backRake);
  // A back that runs out far below the window line is round, not straight.
  const drop = gate || cab || roofless ? 0 : Math.max(0, belt(tailX) - 0.09 - tailTop);
  const backBow = Math.min(0.13, 0.4 * drop);
  // Where it reaches the window line: the foot of the rear window.
  const paneFoot = tailX + drop / backRake;
  // The wings over the wheels where the bonnet lies lower than the tyre: a
  // dome of sheet metal over each, along the outer third of the car.
  const wingTop = 2 * R + 0.075;
  const wing = (x: number, axles: number[], sheet: number, z: number): number => {
    let y = sheet;
    for (const axle of axles) {
      const dx = x - axle;
      const dome = wingTop - 0.5 * dx * dx;
      if (dome >= y - 0.09) y += (smax(y, dome, 0.09) - y) * step01(half - 0.64, half - 0.37, z);
    }
    return y;
  };
  const winged = (sheet: number) => wingTop > sheet - 0.09;
  // The boot lid; it runs on under the rear window and then dives, in an
  // open car it goes on to the windscreen at the height of the doors.
  const deck = roofless
    ? stroke([[rear - 0.2, tailTop - 0.03], [rear + 0.08, tailTop + 0.035], [tailX, tailTop + 0.05], [tailX + 0.35, belt(tailX) + 0.03], [cowl - 0.3, belt(cowl) + 0.035], [cowl + 0.3, belt(cowl) - 0.12]], 0.14)
    : stroke([[rear - 0.2, tailTop - 0.03], [rear + 0.08, tailTop + 0.035], [tailX, tailTop + 0.055], [tailX + 0.25, tailTop + 0.03], [tailX + 1.2, tailTop - 0.6]], 0.12);

  const crown = 1 - 0.6 * box;
  const edge = 1 - 0.45 * box;
  const f: Field = (x, y, zz) => {
    const z = Math.abs(zz);
    const z2 = z * z;
    const a = z - side(x, y);
    // Bonnet with its two folds running to the lamps.
    const foldAt = 0.5 + 0.12 * step01(front, cowl, x);
    const fold = 0.0075 * step01(foldAt - 0.03, foldAt + 0.045, z);
    const bonnet = (y - wing(x, arches.front, hood(x) - crown * (0.075 * z2 + 0.05 * z2 * z2) + fold, z)) * 0.965;
    // Windscreen, roof.
    const sx = x + screenSweep(z);
    const screen = (y - cowlY - (cowl - sx) * rake) / rakeLength - 0.012 * Math.max(0, 1 - ((2 * (sx - (cowl + roofFront) / 2)) / (cowl - roofFront)) ** 2);
    const top = y - ((roofless ? H - 0.012 : roof(x)) - crown * (0.09 * z2 + 0.12 * z2 * z2));
    let house_ = smax(screen, top, roofless ? 0.03 : 0.11);
    if (roofless) house_ = smax(house_, ((cowl - 0.15 - sx) * rake - (y - cowlY)) / rakeLength, 0.03);
    else if (!gate && !cab) {
      const run = (x - tailX) / Math.max(0.05, roofRear - tailX);
      const bow = backBow > 0 && run > 0 && run < 1 ? backBow * 4 * run * (1 - run) : 0;
      house_ = smax(house_, (y - tailTop - 0.05 - (x - tailX - 0.2 * z2) * backRake) / backLength - bow, 0.12);
    }
    let upperBody = smin(bonnet, house_, 0.012);
    if (!gate && !cab) upperBody = smin(upperBody, (y - wing(x, arches.rear, deck(x) - 0.06 * z2, z)) * 0.84, 0.03);
    let d = smax(a, upperBody, (0.1 - 0.035 * step01(cowl + 0.1, cowl - 0.2, x)) * edge);
    d = smax(d, x - front - nose(y) + noseSweep(z), 0.11 * edge);
    // The rear edge is tighter: the air leaves the body there.
    d = smax(d, rear + tail(y) + tailSweep(z) - x, 0.055);
    return smax(d, sill - 0.045 - y, 0.03);
  };
  return {
    f, side, belt, light, roof, hood, nose, tail, noseSweep, tailSweep, cowl, screenSweep, arch, sill, gate, roofless, cab,
    screen: (x) => cowlY + (cowl - x) * rake,
    paneFoot,
    // Under a dome the opening for the wheel stays under it too.
    wellFrom: (x) => ((arches.front.includes(x) && winged(hood(x) - 0.06)) || (x === rearAxle && !gate && !cab && winged(deck(x) - 0.06)) ? half - 0.35 : 0.35),
    at: { front, rear, roofFront, roofRear, roofRearY, roofFrontY, tail: tailX, noseTop, tailTop },
  };
}

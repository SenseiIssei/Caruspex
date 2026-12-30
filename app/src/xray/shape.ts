// The shape of the car's body for the X-ray view: a handful of numbers that
// make a silhouette recognisable (where the windscreen starts and how steep
// it is, how the roof runs out at the back, how high the window line sits,
// how the side windows are split), and the profile the hull is built from.
//
// The numbers come in three steps:
//
// 1. Defaults per body type, adjusted for the era (older cars have steeper
//    windscreens and lower window lines) and the drivetrain (an engine along
//    the car means a long bonnet, an electric car a short one). The era also
//    sets the lamps and the grille: round or upright lamps and a wide grille
//    on older cars, lamps that wrap round the corners and sweep back later,
//    slim strips and a closed front on electric cars.
// 2. The row of the generation in data/shapes/*.csv, so a Golf, a BMW Gran
//    Coupe or a Fiat 500 reads as itself. The rows hold the shape and the
//    outlines of lamps and grille openings; dimensions come from the makers,
//    Wikidata or the register (see anatomy.rs), where none has them a row may
//    hold an estimated size, which the app names as such. The values are
//    estimates of proportions from the published dimensions (overhangs from
//    length minus wheelbase), the standard tyre size and well known traits of
//    the body, not measurements of a drawing. tools/gen_shapes.py checks and
//    packs them, the backend sends only those of the car shown
//    (VehicleAnatomy.shapes).
// 3. The profile: the roof line from end to end, the stations of the
//    windscreen, roof and rear window, the side window opening with its
//    pillars, the door seams and the top edges of the front and rear faces
//    the lamps hang from, all in metres for one car.
//
// The detailed surface (body/) and the parts under it (parts/) are built from
// these numbers by code of this project alone: no third-party 3D model, scan,
// drawing or photo is a template for them.
//
// Coordinates as in layout.ts: x along the car (front is +x, 0 the middle),
// y up from the road, stations u from 0 (rear end) to 1 (front end). No
// logos, badges or brand graphics are drawn, only the body.
import { BodyType, DrivenAxles, EngineLayout, type BodyShape, type VehicleAnatomy } from "../api/types";

export type RearStyle =
  | "notchback"
  | "fastback"
  | "hatchback"
  | "estate"
  | "suv"
  | "van"
  | "pickup"
  | "roadster"
  | "convertible";

// A lamp on the front or the rear face, measured along the body surface
// from the centre line outwards (and on round the corner to the side).
export interface Lamp {
  // Length along the surface, and where its outer end sits: metres past the
  // corner of the face on to the side (a lamp that wraps round), negative
  // when it ends before the corner.
  width: number;
  wrap: number;
  // Metres from the top edge of the face (the bonnet's front edge, the boot
  // lid or the bottom of the tailgate glass) down to the lamp, and its height.
  drop: number;
  height: number;
  // Corners: 2 a round or oval lamp, 4 soft, 8 and more sharp.
  round: number;
  // Metres the outer end sits higher than the inner one (a swept lamp).
  rise: number;
  // Two round lamps side by side instead of one (older cars).
  twin: boolean;
  // A thin light strip across the car between the two lamps.
  bar: boolean;
}

// The air openings in the front: the grille under the bonnet's edge and the
// intake low in the bumper. Only the openings, never a badge.
export interface Grille {
  // Half the width, the height and the drop from the bonnet's front edge in
  // metres; corners as for the lamps.
  width: number;
  height: number;
  drop: number;
  round: number;
  // 1 one opening, 2 two side by side (BMW), 0 closed (most electric cars).
  openings: 0 | 1 | 2;
  // The intake in the bumper: half the width and the height in metres, 0
  // for none.
  intakeWidth: number;
  intakeHeight: number;
}

export interface ShapeSpec {
  style: RearStyle;
  // Side doors (a tailgate does not count).
  doors: 2 | 4;
  // Share of the overhangs (length minus wheelbase) in front of the front axle.
  frontShare: number;
  // Metres from the front axle back to the base of the windscreen; negative
  // when the windscreen starts ahead of the axle (vans).
  cowl: number;
  // Rake of the windscreen and of the rear window (or tailgate glass) in
  // degrees from the horizontal.
  windscreen: number;
  rearWindow: number;
  // Metres the roof bulges above the line between its ends, and where along
  // the roof the highest point is (0 its rear end, 1 its front end).
  roofCrown: number;
  roofPeak: number;
  // Metres the rear end of the roof sits below its front end (a
  // hatchback's roof falling towards the spoiler).
  roofDrop: number;
  // Boot lid (notchback, fastback), rear deck (roadster) or load bed
  // (pickup) in metres.
  deck: number;
  // Share of the height at the base of the side windows at the windscreen,
  // and how many metres the line rises towards the back.
  belt: number;
  beltRise: number;
  // Ground to sill in metres.
  rideHeight: number;
  // Share of the height of the bonnet's front edge and of the boot lid.
  nose: number;
  tail: number;
  // How much narrower the glass house is than the body at the window line.
  tumblehome: number;
  // Roundness of the nose and the tail in plan view (exponent, small = round).
  noseRound: number;
  tailRound: number;
  // Width of the last pillar at the window line in metres (a Golf's broad
  // C-pillar, a thin D-pillar of an estate).
  lastPillar: number;
  // Doors without window frames: the pillars between the windows are thin.
  frameless: boolean;
  // A fixed window behind the last door.
  quarterWindow: boolean;
  // The forward kink at the rear end of the side windows (BMW).
  kink: boolean;
  // Pickups: two seats, two with a short space behind them, or a second
  // row; the bed takes the rest of the length.
  cab: "single" | "extended" | "double";
  // Vans: a raised roof behind the windscreen header, a sliding side door.
  highRoof: boolean;
  sliding: boolean;
  // Off-roaders: the spare wheel on the tail door; a body on a ladder frame
  // (pickups too).
  spare: boolean;
  frame: boolean;
  // Where the wheels stand: one in the middle in front or at the back, a rear
  // pair close together under the tail (an Isetta), two steered axles in
  // front (six; frontAxle is the foremost).
  wheels: "four" | "one-front" | "one-rear" | "close-rear" | "six";
  // Exponent of the cross-section: 5 a car's rounded flanks and roof
  // edges, more for a box (an off-roader, a van, a truck's cab).
  section: number;
  // Headlights, tail lights and the openings in the front.
  headlight: Lamp;
  taillight: Lamp;
  grille: Grille;
}

// What a row may set: any value, the lamps and the grille in part; outer
// wheel diameter in metres, when the row knows the standard tyre.
export type ShapeOverride = Partial<Omit<ShapeSpec, "headlight" | "taillight" | "grille">> & {
  wheel?: number;
  headlight?: Partial<Lamp>;
  taillight?: Partial<Lamp>;
  grille?: Partial<Grille>;
};

export interface Shape extends ShapeSpec {
  body: BodyType;
  // Outer wheel diameter in metres.
  wheel: number;
  source: "typical" | "profile";
}

// --- Defaults ----------------------------------------------------------------------

type Traits = "cab" | "highRoof" | "sliding" | "spare" | "frame" | "wheels" | "section";
type BodySpec = Omit<ShapeSpec, "headlight" | "taillight" | "grille" | Traits>;

// Most bodies have none of these; the body defaults switch them on.
const TRAITS: Pick<ShapeSpec, Traits> = { cab: "double", highRoof: false, sliding: false, spare: false, frame: false, wheels: "four", section: 5 };

const BASE: Record<BodyType, BodySpec> = {
  [BodyType.Hatchback]: {
    style: "hatchback", doors: 4, frontShare: 0.55, cowl: 0.42, windscreen: 28, rearWindow: 58, roofCrown: 0.035, roofPeak: 0.5, roofDrop: 0.05,
    deck: 0, belt: 0.65, beltRise: 0.04, rideHeight: 0.14, nose: 0.5, tail: 0.66, tumblehome: 0.17, noseRound: 4.5, tailRound: 7,
    lastPillar: 0.4, frameless: false, quarterWindow: false, kink: false,
  },
  [BodyType.Sedan]: {
    style: "notchback", doors: 4, frontShare: 0.47, cowl: 0.5, windscreen: 27, rearWindow: 27, roofCrown: 0.04, roofPeak: 0.55, roofDrop: 0.07,
    deck: 0.5, belt: 0.66, beltRise: 0.04, rideHeight: 0.14, nose: 0.48, tail: 0.68, tumblehome: 0.18, noseRound: 4.5, tailRound: 7,
    lastPillar: 0.22, frameless: false, quarterWindow: false, kink: false,
  },
  [BodyType.Estate]: {
    style: "estate", doors: 4, frontShare: 0.47, cowl: 0.5, windscreen: 28, rearWindow: 70, roofCrown: 0.025, roofPeak: 0.6, roofDrop: 0.015,
    deck: 0, belt: 0.65, beltRise: 0.04, rideHeight: 0.14, nose: 0.48, tail: 0.66, tumblehome: 0.16, noseRound: 4.5, tailRound: 8,
    lastPillar: 0.12, frameless: false, quarterWindow: true, kink: false,
  },
  [BodyType.Suv]: {
    style: "suv", doors: 4, frontShare: 0.5, cowl: 0.45, windscreen: 30, rearWindow: 64, roofCrown: 0.025, roofPeak: 0.6, roofDrop: 0.02,
    deck: 0, belt: 0.63, beltRise: 0.04, rideHeight: 0.19, nose: 0.53, tail: 0.66, tumblehome: 0.15, noseRound: 5, tailRound: 8,
    lastPillar: 0.16, frameless: false, quarterWindow: true, kink: false,
  },
  [BodyType.Van]: {
    style: "van", doors: 4, frontShare: 0.47, cowl: -0.05, windscreen: 33, rearWindow: 84, roofCrown: 0.02, roofPeak: 0.5, roofDrop: 0,
    deck: 0, belt: 0.56, beltRise: 0, rideHeight: 0.17, nose: 0.5, tail: 0.6, tumblehome: 0.08, noseRound: 5, tailRound: 10,
    lastPillar: 0.1, frameless: false, quarterWindow: true, kink: false,
  },
  [BodyType.Coupe]: {
    style: "fastback", doors: 2, frontShare: 0.47, cowl: 0.55, windscreen: 25, rearWindow: 22, roofCrown: 0.04, roofPeak: 0.55, roofDrop: 0,
    deck: 0.32, belt: 0.67, beltRise: 0.05, rideHeight: 0.13, nose: 0.47, tail: 0.69, tumblehome: 0.2, noseRound: 4.5, tailRound: 7,
    lastPillar: 0.2, frameless: true, quarterWindow: true, kink: false,
  },
  [BodyType.Convertible]: {
    style: "convertible", doors: 2, frontShare: 0.48, cowl: 0.5, windscreen: 27, rearWindow: 30, roofCrown: 0.02, roofPeak: 0.5, roofDrop: 0,
    deck: 0.55, belt: 0.69, beltRise: 0.03, rideHeight: 0.13, nose: 0.48, tail: 0.71, tumblehome: 0.2, noseRound: 4.5, tailRound: 7,
    lastPillar: 0.3, frameless: true, quarterWindow: true, kink: false,
  },
  [BodyType.Pickup]: {
    style: "pickup", doors: 4, frontShare: 0.42, cowl: 0.42, windscreen: 31, rearWindow: 85, roofCrown: 0.02, roofPeak: 0.5, roofDrop: 0,
    deck: 1.55, belt: 0.64, beltRise: 0.02, rideHeight: 0.22, nose: 0.56, tail: 0.62, tumblehome: 0.1, noseRound: 6, tailRound: 12,
    lastPillar: 0.14, frameless: false, quarterWindow: false, kink: false,
  },
  [BodyType.Mpv]: {
    style: "estate", doors: 4, frontShare: 0.53, cowl: 0.22, windscreen: 29, rearWindow: 72, roofCrown: 0.025, roofPeak: 0.55, roofDrop: 0.02,
    deck: 0, belt: 0.6, beltRise: 0.03, rideHeight: 0.15, nose: 0.47, tail: 0.6, tumblehome: 0.12, noseRound: 4.5, tailRound: 8,
    lastPillar: 0.14, frameless: false, quarterWindow: true, kink: false,
  },
  [BodyType.Microcar]: {
    style: "hatchback", doors: 2, frontShare: 0.5, cowl: 0.12, windscreen: 34, rearWindow: 78, roofCrown: 0.03, roofPeak: 0.5, roofDrop: 0.02,
    deck: 0, belt: 0.6, beltRise: 0.02, rideHeight: 0.14, nose: 0.48, tail: 0.6, tumblehome: 0.12, noseRound: 3.5, tailRound: 5,
    lastPillar: 0.25, frameless: false, quarterWindow: false, kink: false,
  },
  [BodyType.Roadster]: {
    style: "roadster", doors: 2, frontShare: 0.47, cowl: 0.6, windscreen: 27, rearWindow: 30, roofCrown: 0, roofPeak: 0.5, roofDrop: 0,
    deck: 0.85, belt: 0.74, beltRise: 0.02, rideHeight: 0.12, nose: 0.5, tail: 0.76, tumblehome: 0.2, noseRound: 4.5, tailRound: 7,
    lastPillar: 0.2, frameless: true, quarterWindow: false, kink: false,
  },
  // Motorcycles have no body to draw; the X-ray view falls back to the
  // open two-seater outline so the parts still have a place.
  [BodyType.Motorcycle]: {
    style: "roadster", doors: 2, frontShare: 0.47, cowl: 0.6, windscreen: 27, rearWindow: 30, roofCrown: 0, roofPeak: 0.5, roofDrop: 0,
    deck: 0.85, belt: 0.74, beltRise: 0.02, rideHeight: 0.12, nose: 0.5, tail: 0.76, tumblehome: 0.2, noseRound: 4.5, tailRound: 7,
    lastPillar: 0.2, frameless: true, quarterWindow: false, kink: false,
  },
  // Trucks are drawn with the van's shape.
  [BodyType.Truck]: {
    style: "van", doors: 4, frontShare: 0.47, cowl: -0.05, windscreen: 33, rearWindow: 84, roofCrown: 0.02, roofPeak: 0.5, roofDrop: 0,
    deck: 0, belt: 0.56, beltRise: 0, rideHeight: 0.17, nose: 0.5, tail: 0.6, tumblehome: 0.08, noseRound: 5, tailRound: 10,
    lastPillar: 0.1, frameless: false, quarterWindow: true, kink: false,
  },
};

// Lamps and grille by era: tall upright lamps (round ones before 1980) and
// a wide grille between them on older cars, then lamps that grow round the
// corners and sweep back, and slim LED strips with the grille below them
// on new ones. Values in metres, see Lamp and Grille.
function eraFront(year: number): { headlight: Lamp; taillight: Lamp; grille: Grille } {
  const lamp = (width: number, wrap: number, drop: number, height: number, round: number, rise = 0): Lamp => ({
    width, wrap, drop, height, round, rise, twin: false, bar: false,
  });
  const grille = (width: number, height: number, drop: number, round: number, intakeWidth: number, intakeHeight: number): Grille => ({
    width, height, drop, round, openings: 1, intakeWidth, intakeHeight,
  });
  if (year > 0 && year < 1980) {
    return { headlight: lamp(0.19, -0.07, 0.05, 0.17, 2.2), taillight: lamp(0.3, -0.03, 0.03, 0.12, 8), grille: grille(0.42, 0.16, 0.05, 10, 0, 0) };
  }
  if (year > 0 && year < 1995) {
    return { headlight: lamp(0.36, -0.01, 0.04, 0.14, 9), taillight: lamp(0.42, 0.03, 0.03, 0.14, 8), grille: grille(0.3, 0.1, 0.06, 9, 0.4, 0.06) };
  }
  if (year > 0 && year < 2008) {
    return { headlight: lamp(0.42, 0.08, 0.03, 0.15, 4, 0.04), taillight: lamp(0.36, 0.08, 0.02, 0.16, 4), grille: grille(0.26, 0.1, 0.08, 5, 0.45, 0.1) };
  }
  if (year > 0 && year < 2017) {
    return { headlight: lamp(0.45, 0.14, 0.03, 0.12, 5, 0.05), taillight: lamp(0.4, 0.14, 0.02, 0.12, 5, 0.02), grille: grille(0.3, 0.14, 0.1, 5, 0.5, 0.1) };
  }
  return { headlight: lamp(0.46, 0.18, 0.03, 0.08, 6, 0.04), taillight: lamp(0.44, 0.2, 0.03, 0.08, 7, 0.02), grille: grille(0.34, 0.16, 0.1, 5, 0.5, 0.1) };
}

// The defaults for a body, year and drivetrain.
export function defaultShape(body: BodyType, year: number, engine: EngineLayout, driven: DrivenAxles): ShapeSpec {
  const s: ShapeSpec = { ...TRAITS, ...(BASE[body] ?? BASE[BodyType.Hatchback]), ...eraFront(year) };
  // Tall bodies: a taller grille; estates, SUVs and vans: tail lights that
  // climb the last pillar beside the tailgate.
  switch (body) {
    case BodyType.Suv:
    case BodyType.Pickup:
      s.frame = body === BodyType.Pickup;
      s.grille = { ...s.grille, height: s.grille.height * 1.45, width: s.grille.width * 1.1 };
      s.taillight = { ...s.taillight, height: s.taillight.height * 1.5, width: s.taillight.width * 0.85 };
      break;
    case BodyType.Van:
      s.grille = { ...s.grille, height: s.grille.height * 1.3 };
      s.taillight = { ...s.taillight, width: 0.16, wrap: 0.04, height: 0.42, drop: -0.25, round: 8 };
      s.sliding = true;
      s.section = 6;
      break;
    case BodyType.Estate:
    case BodyType.Mpv:
      s.taillight = { ...s.taillight, height: s.taillight.height * 1.35, width: s.taillight.width * 0.85 };
      break;
    default:
      break;
  }
  // Older cars: steeper windscreens, lower window lines, flatter roofs,
  // longer boots; newer ones the other way round.
  if (year > 0 && year < 1990) {
    s.windscreen += 7;
    s.belt -= 0.07;
    s.roofCrown *= 0.5;
    s.deck *= 1.15;
    s.tumblehome *= 0.7;
    s.rearWindow = Math.min(88, s.rearWindow + 4);
  } else if (year > 0 && year < 2002) {
    s.windscreen += 3;
    s.belt -= 0.035;
    s.tumblehome *= 0.85;
  } else if (year >= 2015) {
    s.windscreen -= 1;
    s.belt += 0.01;
  }
  // The engine decides the bonnet: along the car a long one with the front
  // axle far forward, at the back or none a short and low one.
  switch (engine) {
    case EngineLayout.FrontLongitudinal:
      s.frontShare = Math.min(s.frontShare, driven === DrivenAxles.Front ? 0.5 : 0.43);
      s.cowl = Math.max(s.cowl, driven === DrivenAxles.Front ? 0.55 : 0.75);
      break;
    case EngineLayout.Mid:
    case EngineLayout.Rear:
      s.frontShare = 0.44;
      s.cowl = Math.min(s.cowl, 0.3);
      s.nose -= 0.04;
      break;
    case EngineLayout.None:
      s.frontShare = Math.min(s.frontShare, 0.48);
      s.cowl = Math.min(s.cowl, 0.3);
      s.nose -= 0.03;
      s.windscreen -= 2;
      // No radiator to feed: the grille is closed, a slim intake below
      // cools the battery and the brakes.
      s.grille = { ...s.grille, openings: 0, intakeWidth: s.grille.intakeWidth * 0.8, intakeHeight: Math.max(0.05, s.grille.intakeHeight * 0.7) };
      break;
    default:
      break;
  }
  return s;
}

// --- Choosing ------------------------------------------------------------------------

// The bodies a generation is drawn in: the catalog's own first, then the
// variants it has rows for.
export function bodyVariants(anatomy: Pick<VehicleAnatomy, "shapes">, catalogBody: BodyType): BodyType[] {
  return [...new Set([catalogBody, ...anatomy.shapes.map((r) => r.body)])];
}

// The values of a row, named as in the CSV ("headlight.width"), in the form
// of the spec. What belongs to the backend (size, drive, motor) stays out.
const PARTS = new Set(["headlight", "taillight", "grille"]);
const NOT_SHAPE = new Set(["length", "width", "height", "wheelbase", "drive", "motor"]);

export function shapeOverride(values: BodyShape["values"]): ShapeOverride {
  const out: Record<string, unknown> = {};
  for (const [name, raw] of Object.entries(values)) {
    if (NOT_SHAPE.has(name)) continue;
    const value = raw === "yes" ? true : raw === "no" ? false : raw;
    const [part, field] = name.split(".") as [string, string | undefined];
    if (field === undefined) out[name] = value;
    else if (PARTS.has(part)) out[part] = { ...(out[part] as object | undefined), [field]: value };
  }
  return out;
}

// --- Classes inside a body type ----------------------------------------------------------

// The catalog has one body type for a Caddy and a Sprinter, one for a
// Hilux and an F-150; the name tells them apart. Compact vans are tall
// cars with a bonnet, large ones stand high with a short bonnet.
export type VanClass = "compact" | "mid" | "large";
const COMPACT_VANS = /^(CADDY|KANGOO|BERLINGO|PARTNER|RIFTER|COMBO|DOBL|CITAN|TOWNSTAR|NV200|TRANSIT CONNECT|TRANSIT COURIER|DOKKER|FIORINO|INCA|PROACE CITY|EDELIVER 3)/;
const LARGE_VANS = /^(SPRINTER|CRAFTER|LT$|TRANSIT$|DUCATO|BOXER|JUMPER|MASTER|MOVANO|INTERSTAR|DAILY|PROMASTER|EXPRESS|SAVANA|E-SERIES|DELIVER 9|EDELIVER 9)/;

export function vanClass(model: string): VanClass {
  const upper = model.toUpperCase();
  if (COMPACT_VANS.test(upper)) return "compact";
  if (LARGE_VANS.test(upper)) return "large";
  return "mid";
}

// Full-size pickups of the US makers, a size above a Hilux.
const FULL_SIZE_PICKUPS = /^(F-150|F-250|SILVERADO|SIERRA|1500|2500|RAM$|TUNDRA|TITAN|AVALANCHE|CYBERTRUCK|R1T|HUMMER EV)/;

// A raised roof the name asks for (Hochdach, high roof, H2 and H3 of the
// length and height codes).
const HIGH_ROOF_WORDS = /HOCHDACH|HIGH ?ROOF|SUPERHOCH|\bL\dH[23]\b|\bH[23]\b/;

// Words of the name that give the cab of a pickup.
const CAB_WORDS: [RegExp, ShapeSpec["cab"]][] = [
  [/SINGLE ?CAB|REGULAR ?CAB|EINZELKABINE|\bSC\b/, "single"],
  [/EXTRA ?CAB|KING ?CAB|SUPER ?CAB|SPACE ?CAB|CLUB ?CAB|EXTENDED|ACCESS ?CAB|\bXTRACAB\b/, "extended"],
  [/DOUBLE ?CAB|CREW ?CAB|SUPER ?CREW|DOPPELKABINE|QUAD ?CAB|\bDC\b/, "double"],
];

// An off-roader: a box with upright glass, flat sides, a high ground
// clearance, the spare wheel on the tail door and a ladder frame. Small
// upright tail lights beside the door.
const OFFROAD: ShapeOverride = {
  taillight: { width: 0.12, wrap: 0.04, drop: 0.02, height: 0.2, round: 8, rise: 0 },
  style: "suv", spare: true, frame: true, windscreen: 58, rearWindow: 88, roofCrown: 0.004, roofPeak: 0.5, roofDrop: 0,
  belt: 0.57, beltRise: 0, rideHeight: 0.25, nose: 0.6, tail: 0.62, tumblehome: 0.05, noseRound: 9, tailRound: 14,
  lastPillar: 0.16, quarterWindow: true, section: 7.5,
};

// Off-roaders without a row of their own: the box above.
const OFFROAD_WORDS = /DEFENDER|G-KLASSE|WRANGLER|JIMNY|GRENADIER|^BRONCO$/;

// The traits the name and the size give before any row: the van's class
// and roof, the pickup's cab, the off-roader's box.
function namePreset(anatomy: VehicleAnatomy, body: BodyType): ShapeOverride {
  const upper = `${anatomy.model} ${anatomy.generation}`.toUpperCase();
  switch (body) {
    case BodyType.Van: {
      const cls = vanClass(anatomy.model);
      // Only a measured height or the name make the roof a high one: the
      // typical large van has the middle roof.
      const tall = (anatomy.measuredFields & 4) !== 0 && anatomy.heightMm >= (cls === "large" ? 2500 : 2250);
      const highRoof = HIGH_ROOF_WORDS.test(upper) || tall;
      if (cls === "compact") return { highRoof, frontShare: 0.53, cowl: 0.3, windscreen: 30, rearWindow: 82, belt: 0.55, nose: 0.47, tumblehome: 0.1 };
      if (cls === "large") return { highRoof, section: 7, frontShare: 0.47, cowl: 0.3, windscreen: 36, rearWindow: 88, belt: 0.48, nose: 0.42, tumblehome: 0.06 };
      return { highRoof };
    }
    case BodyType.Pickup:
      return { cab: CAB_WORDS.find(([re]) => re.test(upper))?.[1] ?? "double" };
    case BodyType.Suv:
      return OFFROAD_WORDS.test(anatomy.model.toUpperCase()) ? OFFROAD : {};
    default:
      return {};
  }
}

// The size of the class when the catalog has no dimensions of the
// generation: its typical van is a Transporter and its typical pickup a
// Hilux, so a Sprinter, a Caddy or an F-150 get the size of their class.
// Values the catalog does have stay (measuredFields).
export interface Size {
  lengthMm: number;
  widthMm: number;
  heightMm: number;
  wheelbaseMm: number;
  trackMm: number;
  wheelMm: number;
}

export function classSize(anatomy: VehicleAnatomy, body: BodyType): Size {
  const own: Size = {
    lengthMm: anatomy.lengthMm,
    widthMm: anatomy.widthMm,
    heightMm: anatomy.heightMm,
    wheelbaseMm: anatomy.wheelbaseMm,
    trackMm: anatomy.trackMm,
    wheelMm: anatomy.wheelMm,
  };
  if (anatomy.dimensionSource !== "typical") return own;
  let typical: Omit<Size, "wheelMm"> & { wheelMm?: number };
  if (body === BodyType.Van && vanClass(anatomy.model) === "compact") {
    typical = { lengthMm: 4400, widthMm: 1800, heightMm: 1830, wheelbaseMm: 2750, trackMm: 1540, wheelMm: 650 };
  } else if (body === BodyType.Van && vanClass(anatomy.model) === "large") {
    // A middle wheelbase with the middle roof (Sprinter, Transit, Ducato).
    typical = { lengthMm: 5930, widthMm: 2020, heightMm: 2550, wheelbaseMm: 3665, trackMm: 1720, wheelMm: 720 };
  } else if (body === BodyType.Pickup && FULL_SIZE_PICKUPS.test(anatomy.model.toUpperCase())) {
    typical = { lengthMm: 5890, widthMm: 2030, heightMm: 1960, wheelbaseMm: 3680, trackMm: 1720, wheelMm: 810 };
  } else {
    return own;
  }
  const bit = (b: number) => (anatomy.measuredFields & b) !== 0;
  return {
    lengthMm: bit(1) ? own.lengthMm : typical.lengthMm,
    widthMm: bit(2) ? own.widthMm : typical.widthMm,
    heightMm: bit(4) ? own.heightMm : typical.heightMm,
    wheelbaseMm: bit(8) ? own.wheelbaseMm : typical.wheelbaseMm,
    trackMm: bit(16) ? own.trackMm : typical.trackMm,
    wheelMm: typical.wheelMm ?? own.wheelMm,
  };
}

// The shape of a car: the defaults for its body, year and drivetrain, the
// traits its name gives, with the row of its generation and body on top.
export function shapeFor(anatomy: VehicleAnatomy, catalogBody: BodyType, body: BodyType = catalogBody): Shape {
  const row = anatomy.shapes.find((r) => r.body === body);
  const base = defaultShape(body, anatomy.year, anatomy.engine, anatomy.driven);
  const { wheel: presetWheel, headlight: presetHead, taillight: presetTail, grille: presetGrille, ...preset } = namePreset(anatomy, body);
  const { wheel, headlight, taillight, grille, ...spec } = row ? shapeOverride(row.values) : {};
  return {
    ...base,
    ...preset,
    ...spec,
    headlight: { ...base.headlight, ...presetHead, ...headlight },
    taillight: { ...base.taillight, ...presetTail, ...taillight },
    grille: { ...base.grille, ...presetGrille, ...grille },
    body,
    wheel: wheel ?? presetWheel ?? classSize(anatomy, body).wheelMm / 1000,
    source: row ? "profile" : "typical",
  };
}

// --- The profile ----------------------------------------------------------------------

export interface Seam {
  x: number;
  top: number;
  bottom: number;
}

export interface Profile {
  // Roof line: (station from the rear 0 to the front 1, share of the height).
  top: [number, number][];
  // Shares of the height of the window line at the windscreen and at the
  // rear end of the side windows.
  belt: number;
  beltRear: number;
  // Stations of the base of the windscreen, the front and rear end of the
  // roof and the base of the rear window (or the top of the bed).
  cowl: number;
  roofFront: number;
  roofRear: number;
  tail: number;
  // The side window opening: stations of its front edge at the window line
  // and at the roof, of its rear edge at the window line and at the roof.
  dlo: [number, number, number, number];
  // Pillars and dividers inside the opening (stations) and their widths.
  pillars: number[];
  pillarWidths: number[];
  // Depth of the kink at the rear lower corner, as a station difference.
  kink: number;
  // Vertical door seams below the window line (metres).
  seams: Seam[];
  clearance: number;
  rearSeats: boolean;
  tumblehome: number;
  noseRound: number;
  tailRound: number;
  // Stations where the underbody starts to rise towards the ends.
  rearLift: number;
  frontLift: number;
  // Lamps and grille, and the top edges of the front and rear faces they
  // hang from (metres above the road).
  headlight: Lamp;
  taillight: Lamp;
  grille: Grille;
  noseTop: number;
  tailTop: number;
  // The rear part (stations 0 to open) where the hull is only the envelope
  // the parts are kept in and is not drawn: the bed of a pickup, the spare
  // wheel behind the tail door, the frame behind a truck's cab. The drawn
  // body ends there with a flat wall. 0 for a closed body.
  open: number;
  // The bed of a pickup: heights of its floor and rim in metres. Its walls
  // are parts of the layout, flush with the envelope.
  bed: { floor: number; rim: number } | null;
  // The spare wheel on the tail door: centre and radius in metres.
  spare: { x: number; y: number; r: number } | null;
  // Station of the rear face the tail lights are drawn on; -1 for none on
  // the body (a truck has its lamps on the frame).
  rearFace: number;
  // Top edge of the side windows, the windscreen and the rear window in
  // metres where they end below the roof (a high roof, a truck cab, a
  // bus); 99 where they reach it.
  glassTop: number;
  // The rail of a sliding door along the side: from x to x at height y.
  rail: [number, number, number] | null;
  // Station from which the window line runs to its height at the
  // windscreen; omitted: the rear end of the side windows. A coach's
  // windows stay high to its front door, its windscreen comes down low.
  beltRun?: number;
  // Exponent of the cross-section (5 when omitted): higher for a box.
  section?: number;
}

export interface BodyGeometry {
  profile: Profile;
  frontAxle: number;
  rearAxle: number;
  wheelRadius: number;
}

const rad = (deg: number) => (deg * Math.PI) / 180;
const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

// Length of a pickup's cab from the base of the windscreen to its back wall.
const CAB_LENGTH: Record<ShapeSpec["cab"], number> = { single: 1.3, extended: 1.72, double: 2.15 };

// The profile of one car in metres: length, height, wheelbase and the shape.
export function bodyGeometry(length: number, height: number, wheelbase: number, wheelRadius: number, s: Shape): BodyGeometry {
  const L = length;
  const H = height;
  const xF = L / 2;
  const xR = -L / 2;
  const station = (x: number) => (x - xR) / L;
  const wb = Math.min(wheelbase, L * 0.8);
  const r = Math.min(wheelRadius, (H - 0.2) / 2.6);
  // Overhangs: each at least a wheel radius and a bit.
  const over = L - wb;
  const minOver = r + 0.08;
  const fo = clamp(over * s.frontShare, Math.min(minOver, over / 2), Math.max(over / 2, over - minOver));
  const frontAxle = xF - fo;
  const rearAxle = frontAxle - wb;

  // A body with a tailgate and the spare wheel on it ends that much ahead
  // of the length, which makers measure over the wheel.
  const gate = s.style === "hatchback" || s.style === "estate" || s.style === "suv" || s.style === "van";
  const spareDepth = s.spare && gate ? clamp(r * 0.62, 0.2, 0.3) : 0;
  const xB = xR + spareDepth;

  const belt = clamp(s.belt, 0.45, 0.82) * H;
  const beltRear = Math.min(belt + s.beltRise, H - 0.25);
  const crown = s.roofCrown;
  // The ends of the roof: the front one a crown below the top, the rear one
  // lower by the drop (a hatchback's roof falls towards its spoiler). A high
  // roof starts that much lower at the windscreen header and rises behind it.
  const step = s.style === "van" && s.highRoof ? clamp(H - 2.0, 0.22, 0.6) : 0;
  const roofY = H - crown;
  const roofRearY = roofY - clamp(s.roofDrop, 0, 0.2);
  const noseY = clamp(s.nose * H, s.rideHeight + 0.3, belt - 0.05);
  const tan = (deg: number) => Math.tan(rad(clamp(deg, 8, 89)));

  // The base of the windscreen: behind the front axle by the bonnet length,
  // never past the middle of the wheelbase or into the nose.
  const cowlX = clamp(frontAxle - s.cowl, rearAxle + wb * 0.55, xF - 0.3);
  const cowlY = belt + 0.02;
  // A roadster's height is the top of its windscreen frame.
  const roofTop = s.style === "roadster" ? H : roofY - step;
  let roofFrontX = cowlX - (roofTop - cowlY) / tan(s.windscreen);

  // The rear: where the roof ends and what follows.
  let roofRearX: number;
  let tailX: number;
  // The top edge of the rear face: boot lid, deck, bed or tailgate glass.
  let tailTop: number;
  let bed: Profile["bed"] = null;
  let open = 0;
  const rear: [number, number][] = [];
  const glassBottom = beltRear + 0.03;
  const bumperY = Math.max(s.rideHeight + 0.35, belt - 0.45);
  // A fastback may run out far below the window line (a Beetle).
  const tailY = clamp(s.tail * H, s.style === "fastback" ? Math.min(belt - 0.04, bumperY + 0.12) : belt - 0.04, H - 0.2);
  switch (s.style) {
    case "notchback":
    case "fastback":
    case "convertible": {
      const deck = clamp(s.deck, 0.04, L * 0.2);
      tailX = xR + 0.06 + deck;
      roofRearX = tailX + (roofRearY - tailY) / tan(s.rearWindow);
      rear.push([xR, bumperY], [xR + 0.025, tailY - 0.05], [xR + 0.07, tailY - 0.005], [tailX, tailY + 0.01]);
      tailTop = tailY - 0.04;
      break;
    }
    case "pickup": {
      // The cab ends a cab length behind the windscreen, the bed takes the
      // rest; its rim is about the window line, its floor clears the tyres.
      // The bed is open on top: the hull over it is only the envelope.
      const rim = clamp(beltRear, 2 * r + 0.3, H - 0.4);
      tailX = clamp(cowlX - CAB_LENGTH[s.cab], xR + 0.9, cowlX - 1.1);
      roofRearX = tailX + 0.1;
      rear.push([xR, rim - 0.03], [xR + 0.03, rim], [tailX - 0.04, rim], [tailX, rim + 0.005]);
      tailTop = rim - 0.02;
      bed = { floor: clamp(2 * r + 0.07, rim - 0.6, rim - 0.25), rim };
      open = station(tailX);
      break;
    }
    case "roadster": {
      const deck = clamp(s.deck, 0.3, L * 0.3);
      tailX = xR + 0.06 + deck;
      roofRearX = roofFrontX - 0.08;
      rear.push([xR, bumperY], [xR + 0.03, tailY - 0.04], [xR + 0.08, tailY], [tailX, tailY + 0.02]);
      tailTop = tailY - 0.03;
      break;
    }
    default: {
      // Hatchback, estate, SUV, van: a tailgate whose glass starts at the
      // window line.
      const set = s.style === "hatchback" ? 0.15 : s.style === "van" ? 0.04 : 0.09;
      tailX = xB + set;
      roofRearX = tailX + (roofRearY - glassBottom) / tan(s.rearWindow);
      rear.push([xB, bumperY], [xB + 0.025, glassBottom - 0.16], [tailX, glassBottom]);
      tailTop = glassBottom - 0.02;
      break;
    }
  }
  // The spare wheel hangs on the tail door: the envelope reaches round it,
  // the drawn body ends at the door.
  let spare: Profile["spare"] = null;
  if (spareDepth > 0) {
    const y = clamp(belt - 0.12, r + 0.3, H - r - 0.12);
    spare = { x: xR + spareDepth / 2, y, r };
    rear.push([xR, y + r + 0.04], [xB - 0.03, y + r + 0.04]);
    open = station(xB);
  }
  // The roof needs some length: a too flat rear window or windscreen for
  // this car gets steeper.
  const minRoof = s.style === "roadster" ? 0.08 : Math.min(0.9, L * 0.18);
  if (roofFrontX - roofRearX < minRoof) {
    const mid = (roofFrontX + roofRearX) / 2;
    roofFrontX = Math.min(cowlX - 0.15, mid + minRoof / 2);
    roofRearX = Math.max(tailX + 0.05, roofFrontX - minRoof);
  }

  // The roof line from the rear to the front end.
  const pts: [number, number][] = [...rear];
  if (s.style === "roadster") {
    // The open cockpit behind the windscreen frame, at the height of the doors.
    const rim = beltRear + 0.06;
    pts.push([tailX + 0.25, rim], [roofRearX - 0.12, rim], [roofRearX, roofTop - 0.06], [roofFrontX, roofTop]);
  } else if (step > 0) {
    // A high roof: flat from the back doors, a rounded front over the cab
    // that drops to the windscreen header.
    const riseX = Math.max(roofRearX + 0.3, roofFrontX - 0.55);
    pts.push([roofRearX, roofY], [(roofRearX + riseX) / 2, H], [riseX, H - 0.01], [roofFrontX - 0.2, roofTop + step * 0.45], [roofFrontX, roofTop]);
  } else {
    const n = 8;
    const p = clamp(s.roofPeak, 0.2, 0.8);
    for (let i = 0; i <= n; i++) {
      const t = i / n;
      const k = t < p ? (t - p) / p : (t - p) / (1 - p);
      const end = t < p ? roofRearY : roofY;
      pts.push([roofRearX + (roofFrontX - roofRearX) * t, end + (H - end) * (1 - k * k)]);
    }
  }
  // Windscreen, bonnet and nose.
  pts.push([(roofFrontX + cowlX) / 2, (roofTop + cowlY) / 2], [cowlX, cowlY]);
  const noseX = xF - 0.12;
  pts.push([(cowlX + noseX) / 2, noseY + (cowlY - noseY) * 0.62], [noseX, noseY], [xF - 0.03, noseY - 0.05], [xF, noseY - 0.17]);
  const top: [number, number][] = [];
  for (const [x, y] of pts.sort((a, b) => a[0] - b[0])) {
    const u = clamp(station(x), 0, 1);
    const last = top[top.length - 1];
    if (last && u - last[0] < 0.004) continue;
    top.push([u, clamp(y, s.rideHeight + 0.2, H) / H]);
  }
  top[0]![0] = 0;
  top[top.length - 1]![0] = 1;

  // The side window opening.
  const aPillar = 0.07;
  const dloFrontBottom = cowlX - 0.05;
  const dloFrontTop = roofFrontX - aPillar;
  let dloRearBottom: number;
  let dloRearTop: number;
  if (s.style === "pickup") {
    dloRearBottom = tailX + 0.14;
    dloRearTop = tailX + 0.16;
  } else if (s.style === "roadster") {
    dloRearBottom = Math.max(cowlX - 1.25, tailX + 0.3);
    dloRearTop = dloRearBottom;
  } else {
    // Where the rear glass crosses the window line, then the last pillar.
    const glassAtBelt = s.style === "notchback" || s.style === "fastback" || s.style === "convertible"
      ? roofRearX - (roofRearY - beltRear) / tan(s.rearWindow)
      : tailX + (beltRear + 0.03 - glassBottom) / tan(s.rearWindow);
    dloRearBottom = glassAtBelt + s.lastPillar;
    dloRearTop = roofRearX + Math.max(0.08, s.lastPillar * 0.45);
  }
  dloRearBottom = clamp(dloRearBottom, xB + 0.15, dloFrontBottom - 0.8);
  dloRearTop = clamp(dloRearTop, dloRearBottom - 0.6, dloFrontTop - 0.4);

  // Pillars and dividers between the windows, and the door seams below.
  const pillars: number[] = [];
  const widths: number[] = [];
  const thick = s.frameless ? 0.03 : 0.075;
  const seams: Seam[] = [];
  const archTop = r + 0.07;
  const sill = s.rideHeight + 0.08;
  const seamBottom = (x: number) =>
    Math.abs(x - frontAxle) < r + 0.06 || Math.abs(x - rearAxle) < r + 0.06 ? archTop + 0.02 : sill;
  const addSeam = (x: number) => seams.push({ x, top: belt + (beltRear - belt) * (1 - (x - dloRearBottom) / Math.max(0.1, dloFrontBottom - dloRearBottom)), bottom: seamBottom(x) });
  let rail: Profile["rail"] = null;
  addSeam(cowlX - 0.02);
  if (s.style === "van") {
    const b = cowlX - 0.95;
    pillars.push(b, rearAxle + 0.1);
    widths.push(thick, thick);
    addSeam(b);
    if (s.sliding) {
      // The sliding door behind the B-pillar and the rail it runs in along
      // the side below the windows, back from its rear edge.
      const back = Math.max(rearAxle + r + 0.1, b - 1.25);
      addSeam(back);
      rail = [Math.max(xB + 0.3, back - 1.0), back, beltRear - 0.04];
    }
  } else if (s.doors === 4) {
    const b = cowlX - (s.style === "pickup" ? 1.0 : 1.02);
    pillars.push(b);
    widths.push(thick);
    addSeam(b);
    // The rear door ends over the rear wheel arch, a pickup's at the cab.
    const rearDoor = s.style === "pickup" ? Math.max(tailX + 0.12, b - 1.1) : clamp(rearAxle + r * 0.55, b - 1.15, b - 0.7);
    addSeam(rearDoor);
    if (s.style === "estate" || s.style === "suv") {
      pillars.push(rearDoor + 0.02);
      widths.push(s.frameless ? 0.035 : 0.06);
    } else if (s.quarterWindow) {
      pillars.push(Math.max(rearDoor + 0.02, dloRearBottom + 0.18));
      widths.push(0.025);
    }
  } else if (s.style !== "roadster") {
    const door = s.style === "pickup" ? Math.max(tailX + 0.12, cowlX - 1.28) : cowlX - 1.28;
    addSeam(door);
    if (s.quarterWindow || (s.style === "pickup" && s.cab === "extended")) {
      pillars.push(door + 0.02);
      widths.push(s.frameless ? 0.025 : 0.05);
    }
  } else {
    addSeam(cowlX - 1.15);
  }
  const keep = pillars.map((p, i) => [p, widths[i]!] as const).filter(([p]) => p > dloRearBottom + 0.1 && p < dloFrontBottom - 0.2);

  const profile: Profile = {
    top,
    belt: belt / H,
    beltRear: beltRear / H,
    cowl: station(cowlX),
    roofFront: station(roofFrontX),
    roofRear: station(roofRearX),
    tail: station(tailX),
    dlo: [station(dloFrontBottom), station(dloFrontTop), station(dloRearBottom), station(dloRearTop)],
    pillars: keep.map(([p]) => station(p)),
    pillarWidths: keep.map(([, w]) => w / L),
    kink: s.kink ? 0.09 / L : 0,
    seams,
    clearance: s.rideHeight,
    rearSeats: s.style !== "roadster" && L > 3.1 && !(s.style === "pickup" && s.cab !== "double"),
    tumblehome: s.tumblehome,
    noseRound: s.noseRound,
    tailRound: s.tailRound,
    rearLift: station(rearAxle - r * 0.9),
    frontLift: station(frontAxle + r * 0.9),
    headlight: s.headlight,
    taillight: s.taillight,
    grille: s.grille,
    noseTop: noseY - 0.02,
    tailTop,
    open,
    bed,
    spare,
    rearFace: spare ? open : 0,
    glassTop: step > 0 ? roofTop - 0.03 : 99,
    rail,
    section: s.section,
  };
  return { profile, frontAxle, rearAxle, wheelRadius: r };
}

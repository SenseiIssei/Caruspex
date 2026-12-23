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
// 2. A hand-tuned row of SHAPES for common generations, so a Golf, a BMW Gran
//    Coupe or a Fiat 500 reads as itself. The rows hold only shape, never
//    dimensions (those come from the makers, Wikidata or stay typical, see
//    anatomy.rs), and the outlines of lamps and grille openings per maker,
//    and each says where its values come from: the published dimensions
//    (overhangs from length minus wheelbase), the standard tyre size, and
//    well known traits of the body visible on any press photo. They are
//    estimates of proportions, not measurements of a drawing.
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
import { BodyType, DrivenAxles, EngineLayout, type VehicleAnatomy } from "../api/types";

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

export interface ShapeRow {
  brand: string;
  model: string;
  generations: string[];
  // The body this row describes; omitted: the catalog's own. Several rows
  // for one generation are its body variants (saloon, estate, coupe).
  body?: BodyType;
  shape: ShapeOverride;
  // Where the values come from.
  note: string;
}

export interface Shape extends ShapeSpec {
  body: BodyType;
  // Outer wheel diameter in metres.
  wheel: number;
  source: "typical" | "profile";
  note: string;
}

// --- Defaults ----------------------------------------------------------------------

type Traits = "cab" | "highRoof" | "sliding" | "spare" | "frame" | "section";
type BodySpec = Omit<ShapeSpec, "headlight" | "taillight" | "grille" | Traits>;

// Most bodies have none of these; the body defaults switch them on.
const TRAITS: Pick<ShapeSpec, Traits> = { cab: "double", highRoof: false, sliding: false, spare: false, frame: false, section: 5 };

const BASE: Record<BodyType, BodySpec> = {
  [BodyType.Hatchback]: {
    style: "hatchback", doors: 4, frontShare: 0.55, cowl: 0.42, windscreen: 28, rearWindow: 58, roofCrown: 0.035, roofPeak: 0.5, roofDrop: 0.05,
    deck: 0, belt: 0.65, beltRise: 0.04, rideHeight: 0.14, nose: 0.5, tail: 0.66, tumblehome: 0.17, noseRound: 4.5, tailRound: 7,
    lastPillar: 0.4, frameless: false, quarterWindow: false, kink: false,
  },
  [BodyType.Sedan]: {
    style: "notchback", doors: 4, frontShare: 0.47, cowl: 0.5, windscreen: 27, rearWindow: 27, roofCrown: 0.04, roofPeak: 0.55, roofDrop: 0,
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

// --- Hand-tuned rows ------------------------------------------------------------------

// Overhang shares are front / (length - wheelbase) from the published
// dimensions of the generation; wheels the outer diameter of the standard
// tyre (225/45 R18 = 0.66 m); angles and the rest read off side views. The
// note names the traits the row is about.
const B = BodyType;

// Front and rear graphics shared by the rows of one maker or family: where
// the lamps sit and how far they wrap round, the grille opening and the
// intake. Only the outlines of openings and lamps, never a badge. Read off
// the same press photos as the rest of a row.
const BMW: ShapeOverride = {
  grille: { openings: 2, width: 0.26, height: 0.13, drop: 0.05, round: 4, intakeWidth: 0.55, intakeHeight: 0.1 },
  headlight: { width: 0.6, wrap: 0.12, drop: 0.03, height: 0.11, round: 5, rise: 0.03 },
  taillight: { width: 0.44, wrap: 0.24, drop: 0.02, height: 0.11, round: 6, rise: 0 },
};
const BMW_LARGE: ShapeOverride = { ...BMW, grille: { ...BMW.grille, width: 0.3, height: 0.16 } };
const AUDI: ShapeOverride = {
  grille: { openings: 1, width: 0.3, height: 0.28, drop: 0.05, round: 3.5, intakeWidth: 0, intakeHeight: 0 },
  headlight: { width: 0.52, wrap: 0.14, drop: 0.03, height: 0.1, round: 5, rise: 0.05 },
};
const MERCEDES: ShapeOverride = {
  grille: { openings: 1, width: 0.32, height: 0.15, drop: 0.05, round: 6 },
  headlight: { width: 0.5, wrap: 0.14, drop: 0.03, height: 0.11, round: 5, rise: 0.04 },
};
// A slim grille band that runs into the lamps, the intake below.
const VW_BAND: ShapeOverride = {
  grille: { openings: 1, width: 0.42, height: 0.06, drop: 0.03, round: 8, intakeWidth: 0.48, intakeHeight: 0.12 },
  headlight: { width: 0.46, wrap: 0.1, drop: 0.02, height: 0.1, round: 6, rise: 0.02 },
  taillight: { width: 0.42, wrap: 0.18, drop: 0.02, height: 0.1, round: 6, rise: 0 },
};
// Electric: closed front, slim lamps that sweep far back.
const EV_CLOSED: ShapeOverride = {
  grille: { openings: 0, intakeWidth: 0.32, intakeHeight: 0.06 },
  headlight: { width: 0.48, wrap: 0.16, drop: 0.03, height: 0.07, round: 4, rise: 0.05 },
  taillight: { width: 0.42, wrap: 0.24, drop: 0.02, height: 0.1, round: 5, rise: 0 },
};
// An off-roader: a box with upright glass, flat sides, a high ground
// clearance, the spare wheel on the tail door and a ladder frame. Small
// upright tail lights beside the door.
const OFFROAD: ShapeOverride = {
  taillight: { width: 0.12, wrap: 0.04, drop: 0.02, height: 0.2, round: 8, rise: 0 },
  style: "suv", spare: true, frame: true, windscreen: 58, rearWindow: 88, roofCrown: 0.004, roofPeak: 0.5, roofDrop: 0,
  belt: 0.57, beltRise: 0, rideHeight: 0.25, nose: 0.6, tail: 0.62, tumblehome: 0.05, noseRound: 9, tailRound: 14,
  lastPillar: 0.16, quarterWindow: true, section: 7.5,
};

export const SHAPES: ShapeRow[] = [
  // --- BMW: engine along the car, long bonnet, short front overhang, the kink
  // at the rear of the side windows.
  {
    brand: "BMW", model: "4er Gran Coupé", generations: ["F36"],
    shape: { ...BMW, style: "fastback", doors: 4, frameless: true, quarterWindow: true, kink: true, frontShare: 0.43, cowl: 0.78, windscreen: 25, rearWindow: 18, deck: 0.2, roofCrown: 0.045, roofPeak: 0.62, belt: 0.67, beltRise: 0.05, nose: 0.46, tail: 0.69, tumblehome: 0.21, lastPillar: 0.16, rideHeight: 0.13, wheel: 0.66 },
    note: "Four-door coupe with a tailgate: long sloping rear window down to a short boot lid, frameless door windows, small window behind the rear door, BMW kink. Overhangs 790/1038 mm (4638 mm long, 2810 mm wheelbase), 225/45 R18.",
  },
  {
    brand: "BMW", model: "4er", generations: ["F32"],
    shape: { ...BMW, style: "fastback", doors: 2, frameless: true, quarterWindow: true, kink: true, frontShare: 0.43, cowl: 0.8, windscreen: 25, rearWindow: 21, deck: 0.38, roofCrown: 0.04, belt: 0.68, beltRise: 0.05, nose: 0.46, tail: 0.7, tumblehome: 0.21, wheel: 0.66 },
    note: "Coupe: long doors without frames, short glass house, BMW kink. Overhangs 790/1038 mm, 225/45 R18.",
  },
  {
    brand: "BMW", model: "3er", generations: ["F30"],
    shape: { ...BMW, style: "notchback", kink: true, frontShare: 0.41, cowl: 0.76, windscreen: 26, rearWindow: 26, deck: 0.5, belt: 0.66, beltRise: 0.04, nose: 0.47, tail: 0.69, wheel: 0.65 },
    note: "Saloon with a classic three-box profile, long bonnet, BMW kink. Overhangs 745/1069 mm (4624, 2810), 225/50 R17.",
  },
  {
    brand: "BMW", model: "3er", generations: ["F30"], body: B.Estate,
    shape: { ...BMW, style: "estate", kink: true, frontShare: 0.41, cowl: 0.76, windscreen: 26, rearWindow: 66, lastPillar: 0.14, wheel: 0.65 },
    note: "Touring (F31): the estate of the F30, sloping D-pillar.",
  },
  {
    brand: "BMW", model: "3er", generations: ["G20"],
    shape: { ...BMW_LARGE, style: "notchback", kink: true, frontShare: 0.43, cowl: 0.76, windscreen: 25, rearWindow: 25, deck: 0.48, belt: 0.67, beltRise: 0.05, nose: 0.46, tail: 0.7, wheel: 0.67 },
    note: "Saloon, a little longer at the front than the F30, BMW kink. Overhangs 798/1060 mm (4709, 2851), 225/45 R18.",
  },
  {
    brand: "BMW", model: "3er", generations: ["G20"], body: B.Estate,
    shape: { ...BMW_LARGE, style: "estate", kink: true, frontShare: 0.43, cowl: 0.76, windscreen: 25, rearWindow: 64, lastPillar: 0.14, wheel: 0.67 },
    note: "Touring (G21).",
  },
  {
    brand: "BMW", model: "1er", generations: ["F20"],
    shape: { ...BMW, style: "hatchback", kink: true, frontShare: 0.44, cowl: 0.7, windscreen: 27, rearWindow: 58, belt: 0.66, beltRise: 0.05, nose: 0.47, lastPillar: 0.3, wheel: 0.63 },
    note: "The rear-wheel drive hatchback: long bonnet for its size, short front overhang, BMW kink. Overhangs 724/910 mm (4324, 2690), 205/55 R16.",
  },
  {
    brand: "BMW", model: "5er", generations: ["F10"],
    shape: { ...BMW, style: "notchback", kink: true, frontShare: 0.43, cowl: 0.82, windscreen: 26, rearWindow: 25, deck: 0.55, belt: 0.67, beltRise: 0.04, nose: 0.48, tail: 0.69, wheel: 0.68 },
    note: "Large saloon with a long bonnet, BMW kink. Overhangs 853/1133 mm (4899, 2968), 225/55 R17.",
  },
  {
    brand: "BMW", model: "5er", generations: ["F10"], body: B.Estate,
    shape: { ...BMW, style: "estate", kink: true, frontShare: 0.43, cowl: 0.82, windscreen: 26, rearWindow: 64, lastPillar: 0.14, wheel: 0.68 },
    note: "Touring (F11).",
  },
  {
    brand: "BMW", model: "5er", generations: ["G30"],
    shape: { ...BMW_LARGE, style: "notchback", kink: true, frontShare: 0.45, cowl: 0.82, windscreen: 25, rearWindow: 24, deck: 0.52, belt: 0.68, beltRise: 0.04, nose: 0.47, tail: 0.7, wheel: 0.69 },
    note: "Saloon, rear window a little flatter than the F10, BMW kink. Overhangs 880/1093 mm (4936, 2975), 225/55 R17.",
  },
  {
    brand: "BMW", model: "5er", generations: ["G30"], body: B.Estate,
    shape: { ...BMW_LARGE, style: "estate", kink: true, frontShare: 0.45, cowl: 0.82, windscreen: 25, rearWindow: 63, lastPillar: 0.14, wheel: 0.69 },
    note: "Touring (G31).",
  },
  // --- Volkswagen and the group's compact cars: engine across, broad C-pillar.
  {
    brand: "Volkswagen", model: "Golf", generations: ["IV"],
    shape: { roofDrop: 0.05, frontShare: 0.53, cowl: 0.4, windscreen: 31, rearWindow: 62, roofCrown: 0.03, belt: 0.6, beltRise: 0.03, nose: 0.47, lastPillar: 0.5, wheel: 0.62 },
    note: "Upright hatchback with the broad Golf C-pillar and a low window line. 195/65 R15.",
  },
  {
    brand: "Volkswagen", model: "Golf", generations: ["V", "VI"],
    shape: { roofDrop: 0.05, frontShare: 0.54, cowl: 0.42, windscreen: 29, rearWindow: 60, belt: 0.63, beltRise: 0.035, nose: 0.49, lastPillar: 0.5, wheel: 0.63 },
    note: "Hatchback, taller and rounder than the IV, broad C-pillar. 195/65 R15.",
  },
  {
    brand: "Volkswagen", model: "Golf", generations: ["VII"],
    shape: { ...VW_BAND, roofDrop: 0.06, frontShare: 0.53, cowl: 0.46, windscreen: 27, rearWindow: 60, roofCrown: 0.03, belt: 0.66, beltRise: 0.04, nose: 0.5, lastPillar: 0.48, wheel: 0.63 },
    note: "Hatchback with a long low bonnet line, the windscreen moved back, broad C-pillar. Overhangs 863/755 mm (4255, 2637), 205/55 R16.",
  },
  {
    brand: "Volkswagen", model: "Golf", generations: ["VIII"],
    shape: { ...VW_BAND, roofDrop: 0.06, frontShare: 0.55, cowl: 0.46, windscreen: 26, rearWindow: 58, roofCrown: 0.03, belt: 0.67, beltRise: 0.04, nose: 0.49, lastPillar: 0.46, wheel: 0.64 },
    note: "Hatchback, flatter windscreen than the VII, broad C-pillar. 205/55 R16.",
  },
  {
    brand: "Volkswagen", model: "Polo", generations: ["V", "VI"],
    shape: { ...VW_BAND, frontShare: 0.54, cowl: 0.4, windscreen: 28, rearWindow: 62, belt: 0.65, nose: 0.5, lastPillar: 0.42, wheel: 0.6 },
    note: "Small hatchback in the Golf's style, broad C-pillar. 185/65 R15.",
  },
  {
    brand: "Volkswagen", model: "Passat", generations: ["B6", "B7"],
    shape: { style: "notchback", frontShare: 0.48, cowl: 0.45, windscreen: 27, rearWindow: 27, deck: 0.5, belt: 0.66, nose: 0.48, wheel: 0.65 },
    note: "Saloon with the engine across, long front overhang. 215/55 R16.",
  },
  {
    brand: "Volkswagen", model: "Passat", generations: ["B6", "B7"], body: B.Estate,
    shape: { style: "estate", frontShare: 0.48, cowl: 0.45, windscreen: 27, rearWindow: 70, lastPillar: 0.12, wheel: 0.65 },
    note: "Variant: estate with an upright tailgate.",
  },
  {
    brand: "Volkswagen", model: "Passat", generations: ["B8"],
    shape: { ...VW_BAND, style: "estate", frontShare: 0.47, cowl: 0.5, windscreen: 26, rearWindow: 68, belt: 0.67, beltRise: 0.03, lastPillar: 0.12, wheel: 0.66 },
    note: "Variant, the body most B8 have: long flat roof, upright tailgate. 215/55 R17.",
  },
  {
    brand: "Volkswagen", model: "Passat", generations: ["B8"], body: B.Sedan,
    shape: { ...VW_BAND, style: "notchback", frontShare: 0.47, cowl: 0.5, windscreen: 26, rearWindow: 26, deck: 0.5, wheel: 0.66 },
    note: "Saloon of the B8.",
  },
  {
    brand: "Volkswagen", model: "Tiguan", generations: ["I"],
    shape: { windscreen: 31, rearWindow: 66, belt: 0.62, rideHeight: 0.19, wheel: 0.7 },
    note: "Compact SUV with an upright tailgate. 235/55 R17.",
  },
  {
    brand: "Volkswagen", model: "Tiguan", generations: ["II"],
    shape: { windscreen: 28, rearWindow: 62, belt: 0.64, beltRise: 0.04, rideHeight: 0.19, wheel: 0.71 },
    note: "Compact SUV, longer and lower than the first. 215/65 R17.",
  },
  {
    brand: "Audi", model: "A2", generations: ["8Z"],
    shape: { grille: { width: 0.18, height: 0.12, drop: 0.06, round: 4, intakeWidth: 0.4, intakeHeight: 0.08 }, headlight: { width: 0.4, wrap: 0.1, drop: 0.03, height: 0.13, round: 4, rise: 0.03 }, style: "hatchback", frontShare: 0.53, cowl: 0.08, windscreen: 30, rearWindow: 52, roofCrown: 0.09, roofPeak: 0.62, belt: 0.56, beltRise: 0.03, nose: 0.46, tumblehome: 0.22, noseRound: 3.2, tailRound: 5, lastPillar: 0.32, wheel: 0.59 },
    note: "Aluminium one-box: the windscreen starts far forward over a short bonnet, the roof is one high arch falling to a short tail with a spoiler, low window line. Overhangs 755/666 mm (3826, 2405), 175/60 R15.",
  },
  {
    brand: "Audi", model: "A3", generations: ["8P"],
    shape: { ...AUDI, roofDrop: 0.06, frontShare: 0.55, cowl: 0.45, windscreen: 28, rearWindow: 54, belt: 0.64, nose: 0.49, lastPillar: 0.36, wheel: 0.63 },
    note: "Compact hatchback, more sloping tailgate than the Golf it shares parts with. 205/55 R16.",
  },
  {
    brand: "Audi", model: "A3", generations: ["8V"],
    shape: { ...AUDI, roofDrop: 0.06, frontShare: 0.55, cowl: 0.48, windscreen: 27, rearWindow: 54, belt: 0.66, nose: 0.48, lastPillar: 0.34, wheel: 0.64 },
    note: "Hatchback (Sportback), sharp shoulder line. 205/55 R16.",
  },
  {
    brand: "Audi", model: "A4", generations: ["B7", "B8", "B9"],
    shape: { ...AUDI, style: "notchback", frontShare: 0.5, cowl: 0.58, windscreen: 26, rearWindow: 26, deck: 0.5, belt: 0.66, nose: 0.47, wheel: 0.66 },
    note: "Saloon with the engine along the car ahead of the front axle: long front overhang, short rear one. Overhangs 948/945 mm (B8: 4701, 2808), 225/50 R17.",
  },
  {
    brand: "Audi", model: "A4", generations: ["B7", "B8", "B9"], body: B.Estate,
    shape: { ...AUDI, style: "estate", frontShare: 0.5, cowl: 0.58, windscreen: 26, rearWindow: 62, lastPillar: 0.13, wheel: 0.66 },
    note: "Avant: estate with a sloping D-pillar.",
  },
  {
    brand: "Audi", model: "A6", generations: ["C7", "C8"],
    shape: { ...AUDI, style: "notchback", frontShare: 0.48, cowl: 0.62, windscreen: 25, rearWindow: 25, deck: 0.52, belt: 0.67, nose: 0.47, wheel: 0.69 },
    note: "Large saloon, engine along the car ahead of the front axle, coupe-like roof. 225/55 R18.",
  },
  {
    brand: "Audi", model: "A6", generations: ["C7", "C8"], body: B.Estate,
    shape: { ...AUDI, style: "estate", frontShare: 0.48, cowl: 0.62, windscreen: 25, rearWindow: 58, lastPillar: 0.14, wheel: 0.69 },
    note: "Avant: estate with a strongly sloping tailgate.",
  },
  // --- Mercedes-Benz: engine along the car, cabin set back.
  {
    brand: "Mercedes-Benz", model: "C-Klasse", generations: ["W204"],
    shape: { ...MERCEDES, style: "notchback", frontShare: 0.43, cowl: 0.78, windscreen: 27, rearWindow: 27, deck: 0.5, belt: 0.65, nose: 0.48, wheel: 0.65 },
    note: "Saloon with a long bonnet and short front overhang. 205/55 R16.",
  },
  {
    brand: "Mercedes-Benz", model: "C-Klasse", generations: ["W205"],
    shape: { ...MERCEDES, style: "notchback", frontShare: 0.43, cowl: 0.8, windscreen: 25, rearWindow: 25, deck: 0.47, roofCrown: 0.05, belt: 0.66, beltRise: 0.03, nose: 0.47, wheel: 0.66 },
    note: "Saloon, rounder roof and flatter windscreen than the W204. Overhangs 789/1057 mm (4686, 2840), 205/60 R16.",
  },
  {
    brand: "Mercedes-Benz", model: "C-Klasse", generations: ["W204", "W205"], body: B.Estate,
    shape: { ...MERCEDES, style: "estate", frontShare: 0.43, cowl: 0.8, windscreen: 26, rearWindow: 62, lastPillar: 0.14, wheel: 0.66 },
    note: "T-Modell: estate (S204, S205).",
  },
  {
    brand: "Mercedes-Benz", model: "E-Klasse", generations: ["W212"],
    shape: { ...MERCEDES, style: "notchback", frontShare: 0.44, cowl: 0.82, windscreen: 26, rearWindow: 26, deck: 0.55, belt: 0.66, nose: 0.48, wheel: 0.68 },
    note: "Large saloon, long bonnet. 225/55 R16.",
  },
  {
    brand: "Mercedes-Benz", model: "E-Klasse", generations: ["W213"],
    shape: { ...MERCEDES, style: "notchback", frontShare: 0.43, cowl: 0.85, windscreen: 25, rearWindow: 24, deck: 0.52, roofCrown: 0.05, belt: 0.67, beltRise: 0.03, nose: 0.47, wheel: 0.69 },
    note: "Large saloon, long bonnet, flowing roof. Overhangs 850/1134 mm (4923, 2939), 225/55 R17.",
  },
  {
    brand: "Mercedes-Benz", model: "E-Klasse", generations: ["W212", "W213"], body: B.Estate,
    shape: { ...MERCEDES, style: "estate", frontShare: 0.43, cowl: 0.85, windscreen: 25, rearWindow: 66, roofCrown: 0.03, lastPillar: 0.12, belt: 0.66, wheel: 0.69 },
    note: "T-Modell: estate (S212, S213) with a long flat roof and a sloping tailgate.",
  },
  {
    brand: "Mercedes-Benz", model: "E-Klasse", generations: ["W212", "W213"], body: B.Coupe,
    shape: { ...MERCEDES, style: "fastback", doors: 2, frameless: true, quarterWindow: false, frontShare: 0.43, cowl: 0.85, windscreen: 24, rearWindow: 20, deck: 0.4, belt: 0.68, wheel: 0.69 },
    note: "Coupe (C207, C238): no B-pillar, one sweep of glass.",
  },
  {
    brand: "Mercedes-Benz", model: "E-Klasse", generations: ["W212", "W213"], body: B.Convertible,
    shape: { ...MERCEDES, style: "convertible", doors: 2, frontShare: 0.43, cowl: 0.85, windscreen: 26, wheel: 0.69 },
    note: "Cabriolet (A207, A238) with the soft top closed.",
  },
  {
    brand: "Mercedes-Benz", model: "A-Klasse", generations: ["W176", "W177"],
    shape: { roofDrop: 0.08, frontShare: 0.55, cowl: 0.45, windscreen: 26, rearWindow: 50, roofCrown: 0.04, belt: 0.66, beltRise: 0.07, nose: 0.47, lastPillar: 0.35, wheel: 0.65 },
    note: "Low hatchback with a strongly rising window line and a sloping tailgate. 205/55 R16.",
  },
  // --- Other compact and small cars.
  {
    brand: "Opel", model: "Corsa", generations: ["D", "E"],
    shape: { windscreen: 29, rearWindow: 60, belt: 0.64, beltRise: 0.05, lastPillar: 0.38, wheel: 0.6 },
    note: "Small hatchback with a rising window line. 185/65 R15.",
  },
  {
    brand: "Opel", model: "Corsa", generations: ["F"],
    shape: { windscreen: 27, rearWindow: 58, belt: 0.65, beltRise: 0.04, lastPillar: 0.36, wheel: 0.61 },
    note: "Small hatchback, lower than the E. 195/55 R16.",
  },
  {
    brand: "Opel", model: "Astra", generations: ["H", "J", "K"],
    shape: { windscreen: 27, rearWindow: 56, belt: 0.65, beltRise: 0.05, lastPillar: 0.38, wheel: 0.63 },
    note: "Compact hatchback. 205/55 R16.",
  },
  {
    brand: "Ford", model: "Focus", generations: ["Mk2", "Mk3", "Mk4"],
    shape: { windscreen: 27, rearWindow: 57, belt: 0.65, beltRise: 0.05, lastPillar: 0.36, wheel: 0.63 },
    note: "Compact hatchback with a long rising window line. 205/55 R16.",
  },
  {
    brand: "Ford", model: "Fiesta", generations: ["Mk6", "Mk7"],
    shape: { windscreen: 27, rearWindow: 58, belt: 0.64, beltRise: 0.06, lastPillar: 0.38, wheel: 0.6 },
    note: "Small hatchback with a strongly rising window line. 195/60 R15.",
  },
  {
    brand: "Toyota", model: "Corolla", generations: ["E210"],
    shape: { windscreen: 26, rearWindow: 50, belt: 0.66, beltRise: 0.04, lastPillar: 0.36, wheel: 0.64 },
    note: "Hatchback with a sloping tailgate. 205/55 R16.",
  },
  {
    brand: "Toyota", model: "Corolla", generations: ["E210"], body: B.Estate,
    shape: { style: "estate", windscreen: 26, rearWindow: 60, lastPillar: 0.14, wheel: 0.64 },
    note: "Touring Sports: the estate.",
  },
  {
    brand: "Toyota", model: "Yaris", generations: ["XP130", "XP210"],
    shape: { windscreen: 28, rearWindow: 60, belt: 0.64, beltRise: 0.04, lastPillar: 0.36, wheel: 0.6 },
    note: "Small hatchback. 185/60 R15.",
  },
  {
    brand: "Toyota", model: "Prius", generations: ["XW30", "XW50"],
    shape: { grille: { openings: 0, intakeWidth: 0.5, intakeHeight: 0.14 }, headlight: { width: 0.5, wrap: 0.22, drop: 0.03, height: 0.1, round: 4, rise: 0.1 }, style: "fastback", frontShare: 0.51, cowl: 0.18, windscreen: 23, rearWindow: 22, deck: 0.06, roofCrown: 0.06, roofPeak: 0.68, belt: 0.64, beltRise: 0.05, nose: 0.43, tail: 0.72, lastPillar: 0.25, wheel: 0.63 },
    note: "The hybrid wedge: very flat windscreen starting far forward, one roof arch falling to a cut-off tail (Kamm tail) with a split rear window. 195/65 R15.",
  },
  {
    brand: "Toyota", model: "Prius", generations: ["XW60"],
    shape: { grille: { openings: 0, intakeWidth: 0.52, intakeHeight: 0.1 }, headlight: { width: 0.5, wrap: 0.18, drop: 0.02, height: 0.05, round: 6, rise: 0.08 }, taillight: { width: 0.5, wrap: 0.2, drop: 0.02, height: 0.06, round: 8, rise: 0, bar: true }, style: "fastback", frontShare: 0.5, cowl: 0.2, windscreen: 21, rearWindow: 20, deck: 0.08, roofCrown: 0.05, roofPeak: 0.6, belt: 0.66, beltRise: 0.06, nose: 0.42, tail: 0.73, lastPillar: 0.22, wheel: 0.67 },
    note: "Low coupe-like hybrid with an extremely flat windscreen. 195/50 R19.",
  },
  {
    brand: "Škoda", model: "Octavia", generations: ["II", "III", "IV"],
    shape: { style: "notchback", windscreen: 27, rearWindow: 28, deck: 0.38, belt: 0.65, beltRise: 0.03, tail: 0.7, wheel: 0.63 },
    note: "Liftback: looks like a saloon, the boot lid lifts with the rear window. 205/55 R16.",
  },
  {
    brand: "Škoda", model: "Octavia", generations: ["II", "III", "IV"], body: B.Estate,
    shape: { style: "estate", windscreen: 27, rearWindow: 70, lastPillar: 0.12, wheel: 0.63 },
    note: "Combi: the estate.",
  },
  {
    brand: "Škoda", model: "Fabia", generations: ["II"],
    shape: { windscreen: 31, rearWindow: 68, roofCrown: 0.02, belt: 0.62, lastPillar: 0.3, wheel: 0.6 },
    note: "Small hatchback with a tall, square roof. 185/60 R15.",
  },
  {
    brand: "Škoda", model: "Fabia", generations: ["III"],
    shape: { windscreen: 28, rearWindow: 62, belt: 0.64, lastPillar: 0.34, wheel: 0.6 },
    note: "Small hatchback, lower and wider than the II. 185/60 R15.",
  },
  {
    brand: "SEAT", model: "Leon", generations: ["II"],
    shape: { roofDrop: 0.08, windscreen: 26, rearWindow: 48, roofCrown: 0.05, belt: 0.65, beltRise: 0.05, lastPillar: 0.28, wheel: 0.63 },
    note: "Hatchback shaped like a coupe: rear door handles hidden in the window frame, roof falling far back. 205/55 R16.",
  },
  {
    brand: "SEAT", model: "Leon", generations: ["III"],
    shape: { windscreen: 27, rearWindow: 56, belt: 0.66, beltRise: 0.04, lastPillar: 0.34, wheel: 0.63 },
    note: "Compact hatchback with sharp lines. 205/55 R16.",
  },
  {
    brand: "Renault", model: "Clio", generations: ["IV", "V"],
    shape: { roofDrop: 0.07, windscreen: 27, rearWindow: 52, roofCrown: 0.045, belt: 0.65, beltRise: 0.05, lastPillar: 0.32, wheel: 0.61 },
    note: "Small hatchback with a coupe-like roof, rear door handles in the window frame. 195/55 R16.",
  },
  {
    brand: "Renault", model: "Zoe", generations: ["I"],
    shape: { ...EV_CLOSED, windscreen: 26, rearWindow: 52, roofCrown: 0.05, belt: 0.64, beltRise: 0.04, nose: 0.45, lastPillar: 0.32, wheel: 0.62 },
    note: "Small electric hatchback, rounded with a short bonnet. 195/55 R16.",
  },
  {
    brand: "Peugeot", model: "208", generations: ["I", "II"],
    shape: { windscreen: 27, rearWindow: 58, belt: 0.65, beltRise: 0.04, lastPillar: 0.36, wheel: 0.6 },
    note: "Small hatchback. 185/65 R15.",
  },
  {
    brand: "Peugeot", model: "308", generations: ["I", "II"],
    shape: { windscreen: 26, rearWindow: 56, belt: 0.65, beltRise: 0.04, lastPillar: 0.36, wheel: 0.63 },
    note: "Compact hatchback with a long, flat windscreen. 205/55 R16.",
  },
  {
    brand: "Hyundai", model: "i30", generations: ["GD", "PD"],
    shape: { windscreen: 27, rearWindow: 56, belt: 0.65, beltRise: 0.04, lastPillar: 0.36, wheel: 0.63 },
    note: "Compact hatchback. 205/55 R16.",
  },
  {
    brand: "Hyundai", model: "Kona", generations: ["OS"],
    shape: { windscreen: 28, rearWindow: 58, belt: 0.62, rideHeight: 0.17, lastPillar: 0.2, wheel: 0.66 },
    note: "Small SUV, low for its class, with a sloping tailgate. 215/55 R17.",
  },
  {
    brand: "Kia", model: "Ceed", generations: ["CD"],
    shape: { windscreen: 27, rearWindow: 56, belt: 0.65, beltRise: 0.04, lastPillar: 0.36, wheel: 0.63 },
    note: "Compact hatchback. 205/55 R16.",
  },
  // --- Electric cars.
  {
    brand: "Tesla", model: "Model 3", generations: ["I", "Highland"],
    shape: { ...EV_CLOSED, style: "fastback", frontShare: 0.46, cowl: 0.25, windscreen: 22, rearWindow: 20, deck: 0.28, roofCrown: 0.06, roofPeak: 0.55, belt: 0.66, beltRise: 0.04, nose: 0.42, tail: 0.7, frameless: true, quarterWindow: true, lastPillar: 0.14, wheel: 0.67 },
    note: "Saloon with a short boot lid behind one long sweep of glass from the windscreen over the roof, short low bonnet, frameless door windows. Overhangs 838/981 mm (4694, 2875), 235/45 R18.",
  },
  {
    brand: "Tesla", model: "Model Y", generations: ["I", "Juniper"],
    shape: { ...EV_CLOSED, roofDrop: 0.08, style: "suv", frontShare: 0.46, cowl: 0.25, windscreen: 23, rearWindow: 30, roofCrown: 0.05, roofPeak: 0.6, belt: 0.64, beltRise: 0.04, nose: 0.43, frameless: true, quarterWindow: true, lastPillar: 0.18, rideHeight: 0.17, wheel: 0.7 },
    note: "Crossover with the Model 3's front and a sloping fastback tailgate. 255/45 R19.",
  },
  {
    brand: "Nissan", model: "Leaf", generations: ["ZE0"],
    shape: { ...EV_CLOSED, windscreen: 25, rearWindow: 55, roofCrown: 0.06, belt: 0.62, nose: 0.47, lastPillar: 0.34, wheel: 0.63 },
    note: "Tall electric hatchback with a high roof arch and a raked windscreen. 205/55 R16.",
  },
  {
    brand: "Nissan", model: "Leaf", generations: ["ZE1"],
    shape: { ...EV_CLOSED, windscreen: 26, rearWindow: 54, roofCrown: 0.045, belt: 0.64, beltRise: 0.04, nose: 0.46, lastPillar: 0.32, wheel: 0.64 },
    note: "Electric hatchback, lower and sharper than the first. 205/55 R16.",
  },
  {
    brand: "Dacia", model: "Sandero", generations: ["II", "III"],
    shape: { windscreen: 29, rearWindow: 62, belt: 0.63, beltRise: 0.03, lastPillar: 0.34, wheel: 0.61 },
    note: "Small hatchback with plain upright lines. 185/65 R15.",
  },
  {
    brand: "Dacia", model: "Duster", generations: ["I", "II"],
    shape: { windscreen: 33, rearWindow: 70, roofCrown: 0.02, belt: 0.6, rideHeight: 0.21, lastPillar: 0.18, wheel: 0.69 },
    note: "Boxy small SUV with an upright windscreen and tailgate. 215/65 R16.",
  },
  {
    brand: "Fiat", model: "500", generations: ["I"],
    shape: { headlight: { width: 0.17, wrap: -0.12, drop: 0.14, height: 0.16, round: 2, rise: 0 }, grille: { openings: 1, width: 0.1, height: 0.035, drop: 0.06, round: 6, intakeWidth: 0.34, intakeHeight: 0.09 }, taillight: { width: 0.14, wrap: -0.02, drop: 0, height: 0.24, round: 3, rise: 0 }, roofDrop: 0.04, style: "hatchback", doors: 2, frontShare: 0.53, cowl: 0.18, windscreen: 33, rearWindow: 72, roofCrown: 0.06, roofPeak: 0.45, belt: 0.6, beltRise: 0.02, nose: 0.5, tumblehome: 0.18, noseRound: 2.6, tailRound: 3.5, lastPillar: 0.3, wheel: 0.58 },
    note: "Three-door city car after the 1957 original: round nose with round headlights low in it, a slim slot above the intake, short bonnet, rounded roof, upright rear. Overhangs 660/586 mm (3546, 2300), 185/55 R15.",
  },
  {
    brand: "Mini", model: "Mini", generations: ["R50", "R56", "F56"],
    shape: { headlight: { width: 0.21, wrap: -0.02, drop: 0.02, height: 0.2, round: 2, rise: 0 }, grille: { openings: 1, width: 0.3, height: 0.17, drop: 0.08, round: 3, intakeWidth: 0.3, intakeHeight: 0.06 }, taillight: { width: 0.16, wrap: 0, drop: 0, height: 0.26, round: 3, rise: 0 }, roofDrop: 0.0, style: "hatchback", doors: 2, frontShare: 0.53, cowl: 0.32, windscreen: 34, rearWindow: 76, roofCrown: 0.008, roofPeak: 0.5, belt: 0.66, beltRise: 0, nose: 0.53, tumblehome: 0.1, noseRound: 3.4, tailRound: 5, lastPillar: 0.18, wheel: 0.6 },
    note: "Three-door: round headlights in the wings, a large grille opening, upright windscreen, flat 'floating' roof over a band of glass, high window line, short overhangs, wheels at the corners. 175/65 R15 to 195/55 R16.",
  },
  // --- Off-roaders: a box on a ladder frame, upright glass, the spare wheel
  // on the side-hinged tail door.
  {
    brand: "Land Rover", model: "Defender", generations: ["Classic"],
    shape: { ...OFFROAD, headlight: { width: 0.2, wrap: -0.16, drop: 0.07, height: 0.19, round: 2, rise: 0 }, grille: { openings: 1, width: 0.4, height: 0.2, drop: 0.04, round: 12, intakeWidth: 0, intakeHeight: 0 }, frontShare: 0.42, cowl: 0.78, windscreen: 78, belt: 0.55, nose: 0.6, tumblehome: 0.13, wheel: 0.8 },
    note: "The 90 and 110 of 1983 to 2016: flat bonnet between the wings, near vertical windscreen, round headlights in the wings, the glasshouse leaning in, spare wheel on the side door, box frame. 235/85 R16.",
  },
  {
    brand: "Land Rover", model: "Defender", generations: ["L663"],
    shape: { ...OFFROAD, headlight: { width: 0.24, wrap: 0.02, drop: 0.05, height: 0.17, round: 4, rise: 0 }, frame: false, frontShare: 0.43, cowl: 0.62, windscreen: 48, roofCrown: 0.012, belt: 0.58, nose: 0.6, noseRound: 7, tumblehome: 0.06, rideHeight: 0.22, wheel: 0.81 },
    note: "Unit body of 2019 with the old one's stance: short overhangs, upright tail door with the spare wheel, rounded square lamps. The 110 is 5018 mm long with the spare wheel, wheelbase 3022 mm, 255/70 R18.",
  },
  {
    brand: "Mercedes-Benz", model: "G-Klasse", generations: ["W460", "W463", "W463 (2018)"],
    shape: { ...OFFROAD, headlight: { width: 0.2, wrap: -0.07, drop: 0.06, height: 0.2, round: 2, rise: 0 }, grille: { openings: 1, width: 0.36, height: 0.26, drop: 0.04, round: 10, intakeWidth: 0.3, intakeHeight: 0.06 }, frontShare: 0.42, cowl: 0.74, windscreen: 64, nose: 0.62, noseRound: 12, tailRound: 16, wheel: 0.78 },
    note: "The box since 1979: flat panels, round headlights on the wings, upright windscreen, the spare wheel on the side-hinged tail door, ladder frame. 265/60 R18 (W463).",
  },
  {
    brand: "Jeep", model: "Wrangler", generations: ["YJ", "TJ"],
    shape: { ...OFFROAD, headlight: { width: 0.19, wrap: -0.2, drop: 0.08, height: 0.18, round: 2, rise: 0 }, grille: { openings: 1, width: 0.3, height: 0.3, drop: 0.04, round: 10, intakeWidth: 0, intakeHeight: 0 }, doors: 2, frontShare: 0.47, cowl: 0.72, windscreen: 58, belt: 0.58, nose: 0.6, wheel: 0.76 },
    note: "Two-door with the slotted grille between the lamps, flat windscreen frame, spare wheel on the tailgate, ladder frame. 215/75 R15.",
  },
  {
    brand: "Jeep", model: "Wrangler", generations: ["JK", "JL"],
    shape: { ...OFFROAD, headlight: { width: 0.2, wrap: -0.2, drop: 0.08, height: 0.2, round: 2, rise: 0 }, grille: { openings: 1, width: 0.34, height: 0.32, drop: 0.04, round: 10, intakeWidth: 0, intakeHeight: 0 }, frontShare: 0.45, cowl: 0.74, windscreen: 57, belt: 0.58, nose: 0.6, wheel: 0.8 },
    note: "Unlimited, the four-door most of them are: round lamps, the slotted grille, spare wheel on the swing gate, ladder frame. 245/75 R17.",
  },
  {
    brand: "Suzuki", model: "Jimny", generations: ["JB43", "JB74"],
    shape: { ...OFFROAD, headlight: { width: 0.17, wrap: -0.1, drop: 0.07, height: 0.17, round: 2, rise: 0 }, doors: 2, frontShare: 0.48, cowl: 0.42, windscreen: 56, belt: 0.56, nose: 0.6, wheel: 0.69 },
    note: "Small three-door on a ladder frame: short bonnet, upright glass, the spare wheel on the tail door. 195/80 R15.",
  },
  {
    brand: "Toyota", model: "Land Cruiser", generations: ["J70"],
    shape: { ...OFFROAD, frontShare: 0.45, cowl: 0.8, windscreen: 62, belt: 0.56, nose: 0.6, wheel: 0.78 },
    note: "The working Land Cruiser since 1984: long flat bonnet, upright windscreen, rear barn doors with the spare wheel, ladder frame. 7.50 R16.",
  },
  {
    brand: "Lada", model: "Niva", generations: ["2121"],
    shape: { ...OFFROAD, spare: false, frame: false, headlight: { width: 0.18, wrap: -0.12, drop: 0.07, height: 0.18, round: 2, rise: 0 }, doors: 2, frontShare: 0.5, cowl: 0.5, windscreen: 50, rearWindow: 82, belt: 0.56, nose: 0.56, wheel: 0.69 },
    note: "Three-door unit body with round lamps and an upright tailgate; the spare wheel lives in the engine bay. 3740 mm long, wheelbase 2200 mm, 175/80 R16.",
  },
  {
    brand: "Ford", model: "Bronco", generations: ["VI"],
    shape: { ...OFFROAD, headlight: { width: 0.2, wrap: -0.18, drop: 0.08, height: 0.2, round: 2, rise: 0 }, frontShare: 0.45, cowl: 0.72, windscreen: 58, belt: 0.58, nose: 0.62, wheel: 0.8 },
    note: "Four-door of 2021: round lamps in a flat face, removable roof and doors, spare wheel on the swing gate, ladder frame. 255/70 R16.",
  },
  // --- Pickups: cab and an open bed on a ladder frame.
  {
    brand: "Toyota", model: "Hilux", generations: ["AN10", "AN120"],
    shape: { cab: "double", frontShare: 0.41, cowl: 0.68, windscreen: 30, belt: 0.66, nose: 0.6, rideHeight: 0.24, wheel: 0.78 },
    note: "Double cab, the body most of them have: long bonnet over the engine along the frame, bed behind the cab. 5330 mm long, wheelbase 3085 mm, 265/65 R17.",
  },
  {
    brand: "Volkswagen", model: "Amarok", generations: ["I", "II"],
    shape: { ...VW_BAND, cab: "double", frontShare: 0.42, cowl: 0.7, windscreen: 31, belt: 0.67, nose: 0.62, rideHeight: 0.24, wheel: 0.79 },
    note: "Double cab with a wide bed. 5254 mm long (I), wheelbase 3095 mm, 245/70 R16 to 255/60 R18.",
  },
  {
    brand: "Ford", model: "Ranger", generations: ["T6", "P703"],
    shape: { cab: "double", frontShare: 0.42, cowl: 0.7, windscreen: 31, belt: 0.67, nose: 0.62, rideHeight: 0.24, wheel: 0.79 },
    note: "Double cab, as sold in Europe. 5362 mm long, wheelbase 3220 mm, 265/65 R17.",
  },
  {
    brand: "Ford", model: "F-150", generations: ["XIII", "XIV"],
    shape: { grille: { openings: 1, width: 0.52, height: 0.36, drop: 0.03, round: 10, intakeWidth: 0.4, intakeHeight: 0.08 }, headlight: { width: 0.4, wrap: 0.08, drop: 0.03, height: 0.15, round: 6, rise: 0 }, taillight: { width: 0.14, wrap: 0.03, drop: 0.02, height: 0.36, round: 8, rise: 0 }, cab: "double", frontShare: 0.41, cowl: 0.82, windscreen: 31, belt: 0.67, nose: 0.68, rideHeight: 0.24, wheel: 0.82 },
    note: "SuperCrew, the four-door most of them are: tall square bonnet, upright tail lights at the bed corners, a long bed behind the cab. 5890 mm long with the 5.5 ft bed, wheelbase 3683 mm, 275/65 R18.",
  },
  {
    brand: "Ram", model: "1500", generations: ["IV", "V"],
    shape: { grille: { openings: 1, width: 0.5, height: 0.36, drop: 0.03, round: 10, intakeWidth: 0.4, intakeHeight: 0.08 }, taillight: { width: 0.14, wrap: 0.03, drop: 0.02, height: 0.34, round: 8, rise: 0 }, cab: "double", frontShare: 0.41, cowl: 0.82, windscreen: 30, belt: 0.67, nose: 0.68, rideHeight: 0.24, wheel: 0.82 },
    note: "Crew Cab: tall bonnet with a wide grille, four full doors, the bed behind. 5916 mm long, wheelbase 3672 mm, 275/65 R18.",
  },
  {
    brand: "Chevrolet", model: "SSR", generations: ["I"],
    shape: { cab: "single", doors: 2, frontShare: 0.45, cowl: 0.85, windscreen: 26, belt: 0.64, nose: 0.6, rideHeight: 0.18, wheel: 0.74 },
    note: "Two-seat roadster pickup: a short cab with a retractable hardtop and a short covered bed. 4864 mm long, wheelbase 2946 mm.",
  },
  {
    brand: "Volkswagen", model: "Caddy", generations: ["I"],
    shape: { cab: "single", doors: 2, frame: false, frontShare: 0.55, cowl: 0.42, windscreen: 30, belt: 0.6, nose: 0.5, rideHeight: 0.15, wheel: 0.58 },
    note: "The Golf I based pickup: front engine across, a single cab and a long bed on a unit body. 4380 mm long, wheelbase 2625 mm, 175/70 R13.",
  },
  {
    brand: "INEOS", model: "Grenadier Quartermaster", generations: ["I"],
    shape: { cab: "double", frontShare: 0.42, cowl: 0.72, windscreen: 64, rearWindow: 88, roofCrown: 0.005, belt: 0.58, nose: 0.62, noseRound: 10, tumblehome: 0.06, rideHeight: 0.26, wheel: 0.8 },
    note: "Double cab of the Grenadier: box frame, upright windscreen and flat panels, a short bed. 5440 mm long, wheelbase 3227 mm, 265/70 R17.",
  },
  // --- Vans.
  {
    brand: "Volkswagen", model: "Transporter", generations: ["T5", "T6", "T6.1"],
    shape: { frontShare: 0.49, cowl: 0.02, windscreen: 34, rearWindow: 86, belt: 0.53, nose: 0.5, wheel: 0.69 },
    note: "Short bonnet over the engine across, the windscreen starting over the front axle, sliding side door, tailgate. 4890 mm long (short wheelbase 3000 mm), 215/65 R16.",
  },
  {
    brand: "Mercedes-Benz", model: "Sprinter", generations: ["W906", "W907"],
    shape: { ...MERCEDES, frontShare: 0.45, cowl: 0.32, windscreen: 37, rearWindow: 88, belt: 0.48, nose: 0.42, wheel: 0.71 },
    note: "Large van with a short bonnet over the engine along the car, sliding door, rear barn doors. 5932 mm long with the middle wheelbase of 3665 mm, 235/65 R16.",
  },
  {
    brand: "Ford", model: "Transit", generations: ["Mk7", "Mk8"],
    shape: { frontShare: 0.47, cowl: 0.3, windscreen: 36, rearWindow: 88, belt: 0.48, nose: 0.42, wheel: 0.71 },
    note: "Large van, short bonnet, sliding door and rear barn doors. Mk8: 5531 mm long with the middle wheelbase of 3300 mm, 235/65 R16.",
  },
];

// --- Choosing ------------------------------------------------------------------------

function rowsFor(brand: string, model: string, generation: string): ShapeRow[] {
  if (!brand || !generation) return [];
  return SHAPES.filter((r) => r.brand === brand && r.model === model && r.generations.includes(generation));
}

// The bodies a generation is drawn in: the catalog's own first, then the
// variants the table knows.
export function bodyVariants(anatomy: Pick<VehicleAnatomy, "brand" | "model" | "generation">, catalogBody: BodyType): BodyType[] {
  const out = [catalogBody];
  for (const r of rowsFor(anatomy.brand, anatomy.model, anatomy.generation)) {
    const body = r.body ?? catalogBody;
    if (!out.includes(body)) out.push(body);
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

// Off-roaders outside the table: the same box as the rows.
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
// traits its name gives, with the hand-tuned row of its generation and
// body on top.
export function shapeFor(anatomy: VehicleAnatomy, catalogBody: BodyType, body: BodyType = catalogBody): Shape {
  const rows = rowsFor(anatomy.brand, anatomy.model, anatomy.generation);
  const row = rows.find((r) => (r.body ?? catalogBody) === body);
  const base = defaultShape(body, anatomy.year, anatomy.engine, anatomy.driven);
  const { wheel: presetWheel, headlight: presetHead, taillight: presetTail, grille: presetGrille, ...preset } = namePreset(anatomy, body);
  const { wheel, headlight, taillight, grille, ...spec } = row?.shape ?? {};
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
    note: row?.note ?? "",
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

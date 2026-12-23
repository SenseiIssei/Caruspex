// The kind of engine a car has: in line, V or flat, with how many cylinders.
// The catalog does not know it, so this table names the typical engine of a
// model line, the one most of its versions have. It is not the engine of the
// individual car: an S-Class also came with six and with twelve cylinders.
// Lines without a clear answer stay at the four in line most cars have.
// Pure data and one function, no three.js.
import { EngineLayout, type BodyType } from "../api/types";

export interface EngineType {
  kind: "inline" | "v" | "flat";
  cylinders: number;
  // Between the two banks in degrees: 0 in line, 180 flat.
  bankAngle: number;
  // The crankshaft lies across the car.
  across: boolean;
  // Cooled by a fan instead of water, spark plugs on leads from a
  // distributor: no coils on the head.
  air: boolean;
}

export interface EngineQuery {
  brand: string;
  model: string;
  generation: string;
  engine: EngineLayout;
  // For lines that need them; so far brand, model and generation tell enough.
  year?: number;
  body?: BodyType;
}

interface Form {
  kind: EngineType["kind"];
  cylinders: number;
  bankAngle: number;
  air?: boolean;
  // The way the crankshaft lies, where the place of the engine does not
  // tell: a V6 across behind the seats, a four in line along at the back.
  across?: boolean;
}
const inline = (cylinders: number, across?: boolean): Form => ({ kind: "inline", cylinders, bankAngle: 0, across });
const v = (cylinders: number, bankAngle: number, across?: boolean): Form => ({ kind: "v", cylinders, bankAngle, across });
const flat = (cylinders: number, air = false): Form => ({ kind: "flat", cylinders, bankAngle: 180, air });

const I3 = inline(3);
const I5 = inline(5);
const I6 = inline(6);
const V6 = v(6, 60);
const V6W = v(6, 90);
const V8 = v(8, 90);
const V10 = v(10, 90);
const V12 = v(12, 60);
const F4 = flat(4);
const F6 = flat(6);

// [brand, models, engine, generations]; models split by "|", "*" for every
// model of the brand; generations left out: all of them. First match wins.
export type EngineRow = [brand: string, models: string, form: Form, generations?: string];

export const ENGINE_ROWS: EngineRow[] = [
  // --- Flat engines
  ["Porsche", "911", flat(6, true), "G-Modell|964|993"],
  ["Porsche", "911|Boxster|Cayman", F6],
  ["Porsche", "718 Boxster|718 Cayman", F4],
  ["Volkswagen", "Käfer", flat(4, true)],
  // The T3 went from air to water in its fourth year.
  ["Volkswagen", "Transporter", F4, "T3"],
  ["Citroën", "2CV", flat(2, true)],
  ["Alfa Romeo", "Alfasud|33", F4],
  ["Subaru", "Justy|Trezia", inline(4)],
  ["Subaru", "SVX|Tribeca", F6],
  ["Subaru", "*", F4],
  ["Toyota", "GT86|GR86", F4],
  ["Scion", "FR-S", F4],

  // --- Germany
  ["Porsche", "928|918 Spyder", V8],
  ["Porsche", "Carrera GT", v(10, 68)],
  ["Porsche", "Cayenne", V8, "9PA"],
  ["Porsche", "Cayenne|Panamera", V6W],
  ["BMW", "7er", I6, "E23|E32|F01|G11|G70"],
  ["BMW", "7er", V8, "E38|E65"],
  ["BMW", "8er", V12, "E31"],
  ["BMW", "8er", I6, "G15"],
  ["BMW", "6er", I6, "E24|F12"],
  ["BMW", "6er", V8, "E63"],
  ["BMW", "6er Gran Turismo|X6|X7|Z1", I6],
  ["BMW", "5er", I6, "E28|E34|E39|E60"],
  ["BMW", "X5", I6, "E53|E70|F15|G05"],
  ["BMW", "Z4", I6, "E85"],
  ["BMW", "Z8|XM", V8],
  ["BMW", "i8", I3],
  ["Alpina", "B3", I6],
  ["Alpina", "B5|XB7", V8],
  ["Mercedes-Benz", "S-Klasse", I6, "W140|W223"],
  ["Mercedes-Benz", "S-Klasse", V8, "W126|W220|W221|W222"],
  ["Mercedes-Benz", "SL|CL|SLR|SLS AMG|AMG GT", V8],
  ["Mercedes-Benz", "G-Klasse", V8, "W463|W463 (2018)"],
  ["Mercedes-Benz", "GL", V8, "X164"],
  ["Mercedes-Benz", "GL", V6W, "X166"],
  ["Mercedes-Benz", "GLE|GLS", I6],
  ["Mercedes-Benz", "M-Klasse|R-Klasse", V6W],
  ["Mercedes-Benz", "CLS", V6W, "C219|C218"],
  ["Mercedes-Benz", "CLS", I6, "C257"],
  ["Maybach", "57/62", V12],
  ["Audi", "V8", V8],
  ["Audi", "A8", V8, "D2|D3"],
  ["Audi", "A8", V6W, "D4|D5"],
  ["Audi", "R8", V8, "42"],
  ["Audi", "R8", V10, "4S"],
  ["Audi", "Quattro", I5],
  ["Audi", "100", I5, "C3"],
  ["Audi", "A6", V6W, "C5|C6"],
  ["Audi", "A6 allroad|A7|Q7|Q8", V6W],
  ["Volkswagen", "Phaeton|Touareg", V6W],
  ["Volkswagen", "Amarok", V6W, "II"],

  // --- Italy
  ["Ferrari", "296|F80", v(6, 120)],
  ["Ferrari", "308|328", v(8, 90, true)],
  ["Ferrari", "Testarossa", flat(12)],
  ["Ferrari", "456|550|599|812|575M|Enzo|612 Scaglietti|FF|F12|Purosangue|12Cilindri", v(12, 65)],
  ["Ferrari", "*", V8],
  ["Lamborghini", "Gallardo|Huracán", V10],
  ["Lamborghini", "Urus|Temerario", V8],
  ["Lamborghini", "*", V12],
  ["Maserati", "Biturbo|Ghibli|Levante|MC20", V6W],
  ["Maserati", "Quattroporte", V8, "V"],
  ["Maserati", "Quattroporte", V6W],
  ["Maserati", "GranTurismo", V6W, "II"],
  ["Maserati", "GranTurismo|3200 GT|Coupé", V8],

  // --- Great Britain and Ireland
  ["Aston Martin", "DB7|Vanquish|DB9|Rapide|DB11", V12],
  ["Aston Martin", "*", V8],
  // Twelve cylinders in W form: two narrow double rows, drawn as a V.
  ["Bentley", "Continental GT", v(12, 72), "I"],
  ["Bentley", "*", V8],
  ["Rolls-Royce", "Silver Spirit", V8],
  ["Rolls-Royce", "*", V12],
  ["McLaren", "F1", V12],
  ["McLaren", "Artura", v(6, 120)],
  ["McLaren", "*", V8],
  ["Lotus", "Evora|Emira", v(6, 60, true)],
  ["Land Rover", "Range Rover", I6, "L460"],
  ["Land Rover", "Range Rover", V8],
  ["Land Rover", "Range Rover Sport", V8, "L320"],
  ["Land Rover", "Range Rover Sport", V6, "L494"],
  ["Land Rover", "Range Rover Sport", I6, "L461"],
  ["Land Rover", "Discovery", V6, "3|4"],
  ["Jaguar", "XJ", I6, "XJ40|X300"],
  ["Jaguar", "XJ", V8, "X308|X350"],
  ["Jaguar", "XJ", V6, "X351"],
  ["Jaguar", "XJS", V12],
  ["Jaguar", "XK", V8],
  ["Jaguar", "S-Type|F-Type", V6],
  ["Jaguar", "XF", V6, "X250"],
  ["DeLorean", "DMC-12", V6W],

  // --- France, Sweden, Czechia
  ["Alpine", "A610", V6W],
  ["Volvo", "760", V6W],
  ["Volvo", "850|S70", I5],
  ["Volvo", "V70", I5, "II"],
  ["Volvo", "S60|XC90", I5, "I"],
  ["Škoda", "105/120/130", inline(4, false)],

  // --- Japan
  ["Toyota", "Supra", I6],
  ["Toyota", "Land Cruiser", I6, "J80"],
  ["Toyota", "Land Cruiser", V8, "J100|J200"],
  ["Toyota", "Land Cruiser", V6, "J300"],
  ["Toyota", "Tundra|Sequoia", V8, "XK30|XK50|XK60"],
  ["Toyota", "Tundra|Sequoia", V6, "XK70|XK80"],
  ["Toyota", "Tacoma", V6, "N220|N300"],
  ["Toyota", "4Runner", V6, "N180|N210|N280"],
  ["Toyota", "FJ Cruiser|Avalon", V6],
  ["Lexus", "LS", V6, "XF50"],
  ["Lexus", "LS|SC|LC", V8],
  ["Lexus", "GS", I6, "S140|S160"],
  ["Lexus", "GS", V6, "S190|L10"],
  ["Lexus", "IS", I6, "XE10"],
  ["Lexus", "IS", V6, "XE20"],
  ["Lexus", "ES", V6, "XV20|XV30|XV40|XV60"],
  ["Lexus", "RX", V6, "XU10|XU30|AL10|AL20"],
  ["Lexus", "GX|LX", V6, "J250|J300"],
  ["Lexus", "GX|LX", V8],
  ["Lexus", "LFA", v(10, 72)],
  ["Honda", "NSX", v(6, 90, true), "NA1"],
  ["Honda", "NSX", v(6, 75), "NC1"],
  ["Honda", "Legend|Pilot|Ridgeline|Passport", V6],
  ["Honda", "Odyssey", V6],
  ["Acura", "Legend|RL|MDX|TL", V6],
  ["Nissan", "GT-R|350Z|370Z|300ZX|Z|Murano|Maxima|Quest", V6],
  ["Nissan", "Pathfinder", V6, "R50|R52|R53"],
  ["Nissan", "Patrol", I6, "Y60|Y61"],
  ["Nissan", "Patrol", V8, "Y62"],
  ["Nissan", "Titan", V8],
  ["Nissan", "Armada", V8, "TA60|Y62"],
  ["Nissan", "Armada", V6, "III"],
  ["Nissan", "Frontier", V6],
  ["Nissan", "Xterra", V6, "N50"],
  ["Infiniti", "Q45|QX56", V8],
  ["Infiniti", "QX80", V8, "Z62"],
  ["Infiniti", "QX80", V6, "Z63"],
  ["Infiniti", "I30|G35|G37|M|Q50|Q60|FX|EX", V6],
  ["Infiniti", "QX60", V6, "L50"],
  ["Mazda", "CX-90", I6],
  ["Mazda", "CX-9", V6, "TB"],
  ["Mazda", "Xedos 9|Millenia", V6],
  ["Mitsubishi", "3000GT", V6],

  // --- United States: the full-size pickups and what is built on them
  ["Chevrolet", "Corvette|Silverado|Tahoe|Suburban|Avalanche|SSR|Caprice|Express", V8],
  ["Chevrolet", "Camaro", V8, "III|IV"],
  ["Chevrolet", "Camaro", V6, "V"],
  ["Chevrolet", "Impala|Monte Carlo|Lumina|Venture|Uplander", V6],
  ["Chevrolet", "Traverse", V6, "I|II"],
  ["Chevrolet", "Astro", V6W],
  ["GMC", "Sierra|Yukon|Savana", V8],
  ["GMC", "Acadia", V6, "I|II"],
  ["Cadillac", "Escalade|XLR", V8],
  ["Cadillac", "CTS", V6, "I|II"],
  ["Cadillac", "Catera|SRX|XT6", V6],
  ["Hummer", "H1|H2", V8],
  ["Hummer", "H3", I5],
  ["Pontiac", "Firebird|GTO|G8", V8],
  ["Pontiac", "Grand Prix|Bonneville", V6W],
  ["Oldsmobile", "Eighty-Eight|Intrigue", V6W],
  ["Oldsmobile", "Cutlass Supreme|Silhouette", V6],
  ["Buick", "LeSabre|Park Avenue|Lucerne", V6W],
  ["Buick", "Century|Rendezvous", V6],
  ["Buick", "Enclave", V6, "I|II"],
  ["Saturn", "Outlook", V6],
  ["Ford", "F-150", V6, "XIII|XIV"],
  ["Ford", "F-150|F-250 Super Duty|Excursion|E-Series|Crown Victoria", V8],
  ["Ford", "Expedition", V6, "U553"],
  ["Ford", "Expedition", V8],
  ["Ford", "Bronco", V8, "V"],
  // The Mustang came with both; its V6 sold with the V8 up to the S197, from
  // the S550 on there is a four as well, so the later ones stay open.
  ["Ford", "Mustang", V6, "SN95|S197"],
  ["Ford", "GT", V8, "I"],
  ["Ford", "Explorer", V6, "I|II|III|IV|V"],
  ["Ford", "Edge", V6, "I"],
  ["Ford", "Taurus|Taurus X|Flex|Freestar|Windstar|Explorer Sport Trac", V6],
  ["Lincoln", "Town Car", V8],
  ["Lincoln", "Navigator", V8, "I|II|III"],
  ["Lincoln", "Navigator", V6, "IV"],
  ["Lincoln", "MKX|Aviator", V6],
  ["Mercury", "Grand Marquis", V8],
  ["Mercury", "Sable|Villager", V6],
  ["Dodge", "Viper", V10],
  ["Dodge", "Ram|Magnum", V8],
  ["Dodge", "Charger", V8, "VI|VII"],
  ["Dodge", "Charger", I6, "VIII"],
  ["Dodge", "Challenger", V8],
  ["Dodge", "Durango", V8, "I|II"],
  ["Dodge", "Durango", V6, "III"],
  ["Dodge", "Dakota|Nitro|Intrepid|Grand Caravan", V6],
  ["Ram", "1500|2500", V8],
  ["Ram", "ProMaster", V6],
  ["Chrysler", "300M|300C|Concorde|Pacifica", V6],
  ["Chrysler", "Crossfire", V6W],
  ["Plymouth", "Prowler", V6],
  ["Jeep", "Cherokee", V6, "KJ|KK"],
  ["Jeep", "Wrangler", I6, "TJ"],
  ["Jeep", "Wrangler", V6, "JK|JL"],
  ["Jeep", "Grand Cherokee", I6, "ZJ|WJ"],
  ["Jeep", "Grand Cherokee|Commander|Gladiator", V6],
  ["Jeep", "Wagoneer", I6],

  // --- Tiny city cars with a short nose: three in line
  ["Smart", "Fortwo|Roadster", I3],
  ["Smart", "Forfour", I3, "453"],
  ["Renault", "Twingo", I3, "III"],
  ["Volkswagen", "up!", I3],
  ["Škoda", "Citigo", I3],
  ["SEAT", "Mii", I3],
  ["Toyota", "Aygo|Aygo X|iQ", I3],
  ["Peugeot", "107|108", I3],
  ["Citroën", "C1", I3],
  ["Opel", "Karl", I3],
  ["Chevrolet", "Matiz", I3],
  ["Daihatsu", "Cuore|Trevis", I3],
  ["Suzuki", "Alto", I3, "SS80|GF"],
  ["Suzuki", "Celerio", I3],
  ["Nissan", "Pixo", I3],
];

const names = (list: string, name: string) => list.split("|").includes(name);

export function rowMatches([brand, models, , generations]: EngineRow, q: Pick<EngineQuery, "brand" | "model" | "generation">): boolean {
  return brand === q.brand && (models === "*" || names(models, q.model)) && (!generations || names(generations, q.generation));
}

// Too long or too wide to lie across in front of the driver. Where the
// anatomy says so all the same (a Suburban, a Town Car), the place is the
// mistake; the plain four stays until it is right there.
const fits = (f: Form, engine: EngineLayout) => engine !== EngineLayout.FrontTransverse || (f.kind !== "flat" && f.cylinders < (f.kind === "v" ? 8 : 6));

export function engineOf(q: EngineQuery): EngineType {
  const row = ENGINE_ROWS.find((r) => rowMatches(r, q));
  const f = row && fits(row[2], q.engine) ? row[2] : inline(4);
  const front = q.engine === EngineLayout.FrontTransverse || q.engine === EngineLayout.FrontLongitudinal;
  const across = front ? q.engine === EngineLayout.FrontTransverse : f.across ?? f.kind === "inline";
  return { kind: f.kind, cylinders: f.cylinders, bankAngle: f.bankAngle, across, air: f.air ?? false };
}

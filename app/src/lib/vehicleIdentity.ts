// From a VIN to something a person recognises (VehicleIdentity.cpp): "Audi
// A2 (8Z)", the year, the right body for the picture and the brand for maker
// codes. The catalog lookups come from the backend.
import { call } from "../api";
import type { BodyStyle, CatalogMatch, VehicleGenerationInfo } from "../api";
import { BodyType } from "../api";
import { t } from "../i18n";

const V = "caruspex::VehicleIdentity";

export const DEMO_VIN = "YCXDE15C7MC048217";

// app/VehicleDiagram.h BodyStyle.
export const BodyStyles = {
  Hatchback: 0,
  Sedan: 1,
  Estate: 2,
  Suv: 3,
  Van: 4,
  Coupe: 5,
  Pickup: 6,
  Microcar: 7,
} as const;

export interface IdentifiedVehicle {
  known: boolean;
  title: string;
  subtitle: string;
  brand: string;
  // The brand to look codes and control units up with. Also known when the
  // brand itself is open, but all it can be belong to one family.
  codeBrand: string;
  year: number;
  confidence: number;
  body: BodyStyle;
  generation: VehicleGenerationInfo | null;
  socketHint: string;
  // Every model the VIN fits, best first, when it fits several; empty
  // otherwise. Which one it is, only the owner knows.
  choices: VehicleGenerationInfo[];
}

export function bodyStyleFor(type: BodyType): BodyStyle {
  switch (type) {
    case BodyType.Hatchback: return BodyStyles.Hatchback;
    case BodyType.Sedan: return BodyStyles.Sedan;
    case BodyType.Estate: return BodyStyles.Estate;
    case BodyType.Suv: return BodyStyles.Suv;
    case BodyType.Van:
    case BodyType.Truck:
    case BodyType.Mpv: return BodyStyles.Van;
    case BodyType.Coupe:
    case BodyType.Convertible:
    case BodyType.Roadster: return BodyStyles.Coupe;
    case BodyType.Pickup: return BodyStyles.Pickup;
    case BodyType.Microcar: return BodyStyles.Microcar;
  }
  return BodyStyles.Hatchback;
}

function empty(): IdentifiedVehicle {
  return { known: false, title: "", subtitle: "", brand: "", codeBrand: "", year: 0, confidence: 0, body: BodyStyles.Hatchback, generation: null, socketHint: "", choices: [] };
}

// The same for a generation picked by hand.
export async function identifyGeneration(g: VehicleGenerationInfo, year: number): Promise<IdentifiedVehicle> {
  const parts: string[] = [];
  if (year > 0) parts.push(t(V, "Baujahr %1", year));
  parts.push(g.yearsText);
  if (g.powertrainText) parts.push(g.powertrainText);
  parts.push(g.bodyName);
  let socketHint = "";
  try {
    socketHint = (await call("catalog_diagnosis", { generationId: g.id, year: year > 0 ? year : g.yearFrom })).locationText;
  } catch {
    socketHint = "";
  }
  return {
    known: true,
    title: g.displayName,
    subtitle: parts.join(" · "),
    brand: g.brand,
    codeBrand: g.codeBrand,
    year,
    confidence: 100,
    body: bodyStyleFor(g.body),
    generation: g,
    socketHint,
    choices: [],
  };
}

// How the garage remembers a model: the ids move with every new catalog.
export function modelKey(g: VehicleGenerationInfo): string {
  return [g.brand, g.model, g.generation].join("|");
}

// Models that got another name in the catalog since a garage may have noted
// them: old modelKey to new one.
export const RENAMED: Record<string, string> = {
  // Listed twice until 0.31.0.
  "SsangYong|Torres|I": "SsangYong|Torres|J100",
  // Two bodies in one row in 0.32.0.
  "Škoda|Rapid (Russia and China)|NH": "Škoda|Rapid (China)|NH",
  // DW is the code of the Demio, this one is a Ford Fiesta.
  "Mazda|121|DW": "Mazda|121|Fiesta",
  // Listed twice until 0.36.0.
  "BYD|Seal 6 DM-i|I": "BYD|Seal 6|I",
  // Listed twice until 0.40.0: the American rows are the worldwide cars.
  "Nissan|Kicks|I": "Nissan|Kicks|P15",
  "Nissan|Kicks|II": "Nissan|Kicks|P16",
};

// The name a noted model has today.
export function currentKey(saved: string): string {
  return RENAMED[saved] ?? saved;
}

// The catalog entry a garage remembers, null when the catalog has it no more.
export async function generationOf(saved: string): Promise<VehicleGenerationInfo | null> {
  const key = currentKey(saved);
  const [brand = "", model = ""] = key.split("|");
  if (!model) return null;
  const list = await call("catalog_generations", { brand, model });
  return list.find((g) => modelKey(g) === key) ?? null;
}

// What the vehicle page lists for a VIN. `pick` is null when the VIN only
// narrows it down: none of them is shown as if it were the car. Null when the
// VIN says too little for a list.
export function vinHits(match: CatalogMatch): { list: VehicleGenerationInfo[]; pick: VehicleGenerationInfo | null } | null {
  const pick = match.generation ?? null;
  if (pick) return { list: [pick, ...match.alternatives.filter((g) => g.id !== pick.id)], pick };
  return match.narrowed ? { list: match.alternatives, pick } : null;
}

// What the garage calls a car whose VIN names no maker Caruspex knows.
export const unknownTitle = (): string => t(V, "Unbekannter Hersteller");

// `chosen` is the model the owner picked for this VIN before (modelKey), it
// counts as long as the VIN still fits it.
export async function identifyVin(vinText: string, chosen = ""): Promise<IdentifiedVehicle> {
  const vin = vinText.trim().toUpperCase();
  const v = empty();
  if (!vin) return v;

  // The built-in demo car has a made-up maker code; give it a proper name.
  if (vin === DEMO_VIN) {
    return {
      ...v,
      known: true,
      title: t(V, "Caruspex Demo-Auto"),
      subtitle: t(V, "Baujahr 2021 · 1.4 Benziner · Automatik · simuliert"),
      year: 2021,
      confidence: 100,
      body: BodyStyles.Estate,
    };
  }

  try {
    const [info, match] = await Promise.all([call("decode_vin", { vin }), call("match_vin", { vin })]);
    const fits = [...(match?.generation ? [match.generation] : []), ...(match?.alternatives ?? [])];
    const choices = fits.length > 1 ? fits : [];
    const picked = choices.find((g) => modelKey(g) === currentKey(chosen));
    if (picked) return { ...(await identifyGeneration(picked, match?.year ?? 0)), choices };
    if (match?.generation) {
      const out = await identifyGeneration(match.generation, match.year);
      out.confidence = match.confidence;
      out.choices = choices;
      if (match.confidence < 60 || choices.length > 0) out.subtitle += ` · ${t(V, "vermutet")}`;
      return out;
    }
    const brand = match?.brand || info?.brand || "";
    // A code shared by sister brands (VF7: Citroën or DS) names them all; the
    // brand itself stays open.
    const title = brand || (info?.brandCandidates ?? []).join(" / ");
    if (title) {
      const year = match && match.year > 0 ? match.year : (info?.modelYear ?? 0);
      const parts: string[] = [];
      if (year > 0) parts.push(t(V, "Baujahr etwa %1", year));
      if (info?.country) parts.push(info.country);
      // "3008 / 5008": the few models the VIN leaves open.
      if (match?.narrowed) parts.push([...new Set(match.alternatives.map((g) => g.model))].join(" / "));
      parts.push(t(V, "Modell nicht eindeutig"));
      return { ...v, known: true, brand, codeBrand: brand || info?.codeBrand || "", title, year, subtitle: parts.join(" · "), choices };
    }
  } catch {
    // Lookups unavailable: fall through to "unknown".
  }
  return {
    ...v,
    title: unknownTitle(),
    subtitle: t(V, "Die Fahrgestellnummer passt zu keinem bekannten Hersteller."),
  };
}

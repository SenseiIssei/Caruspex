// The kinds of control units and the failure types the demo knows, for the
// unit scan and for the text of a code without a meaning.
import { L } from "./core";

// EcuKind of data/EcuAddresses.h, in the order of the enum.
export const enum Kind {
  Engine, Gearbox, Brakes, Airbag, Steering, Instruments, Gateway, Body, Climate,
  Parking, Lighting, Doors, Seats, Infotainment, Battery, Charger, Hybrid, Other,
}

export function kindName(kind: Kind): string {
  switch (kind) {
    case Kind.Engine: return L("Motor", "Engine");
    case Kind.Gearbox: return L("Getriebe", "Gearbox");
    case Kind.Brakes: return L("Bremsen und ABS", "Brakes and ABS");
    case Kind.Airbag: return L("Airbag", "Airbag");
    case Kind.Steering: return L("Lenkung", "Steering");
    case Kind.Instruments: return L("Kombiinstrument", "Instrument cluster");
    case Kind.Gateway: return L("Gateway", "Gateway");
    case Kind.Body: return L("Zentralelektronik", "Body electronics");
    case Kind.Climate: return L("Klimaanlage", "Climate control");
    case Kind.Parking: return L("Einparkhilfe", "Parking aid");
    case Kind.Lighting: return L("Licht", "Lighting");
    case Kind.Doors: return L("Türen", "Doors");
    case Kind.Seats: return L("Sitze", "Seats");
    case Kind.Infotainment: return L("Radio und Navigation", "Radio and navigation");
    case Kind.Battery: return L("Batterie", "Battery");
    case Kind.Charger: return L("Ladegerät", "Charger");
    case Kind.Hybrid: return L("Hybrid- und Elektroantrieb", "Hybrid and electric drive");
    default: return L("Sonstiges", "Other");
  }
}

export function failureTypeText(type: number): string {
  switch (type) {
    case 0x1a: return L("Widerstand unter der Schwelle", "circuit resistance below threshold");
    case 0x1c: return L("Spannung außerhalb des Bereichs", "circuit voltage out of range");
    default: return "";
  }
}

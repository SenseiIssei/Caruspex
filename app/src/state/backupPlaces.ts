// What a Garage backup may name on this device. The file may come from
// anybody, so only what can be here counts: a file on this device, a port of
// it, and an address in the own network. Everything else is left out, and the
// usual search or the file dialog finds the right one.
import type { ConnectRoute } from "../api";

// As the file dialog gives it: a drive and its path, or a path from the root.
export const isModelHere = (v: unknown): v is string =>
  typeof v === "string" && /^(?:[a-z]:[\\/]|\/(?![\\/?]))/i.test(v) && /\.(glb|gltf)$/i.test(v);

const PRIVATE_IP = /^(?:10|127|192\.168|169\.254|172\.(?:1[6-9]|2\d|3[01]))(?:\.\d{1,3}){2,3}$/;

function isNear(host: string): boolean {
  // A name without a dot and .local are answered in the own network.
  if (/^[a-z0-9-]*[a-z][a-z0-9-]*(?:\.local)?$/i.test(host)) return true;
  return PRIVATE_IP.test(host) && host.split(".").length === 4;
}

export function isWayHere(way: Pick<ConnectRoute, "kind" | "device">): boolean {
  const { kind, device } = way;
  switch (kind) {
    case "serial":
      return /^(?:COM\d{1,3}|\/dev\/[\w.:/-]+)$/i.test(device) && !device.includes("..");
    case "tcp":
      return isNear(device.replace(/:\d{1,5}$/, ""));
    case "enet":
      return isNear(device);
    // One "@", in front of the bit rate: "slcan:COM5@500000".
    case "can":
      return /^[^@]+@\d+$/.test(device);
    default:
      return kind === "ble";
  }
}

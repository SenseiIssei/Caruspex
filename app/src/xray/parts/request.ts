// Asks for the detailed parts of a car (worker.ts).
import { aside, type Aside } from "../aside";
import type { PackedPart } from "./index";
import type { PartsInput } from "./input";

export function requestDetails(input: PartsInput, quality: number): Aside<PackedPart[]> {
  return aside(
    () => new Worker(new URL("./worker.ts", import.meta.url), { type: "module" }),
    { input, quality },
    async () => {
      const { buildDetails } = await import("./index");
      return buildDetails(input, quality);
    },
  );
}

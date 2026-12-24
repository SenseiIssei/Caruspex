// Asks for a body mesh (worker.ts).
import { aside, type Aside } from "../aside";
import type { AnyBody } from "./build";
import type { BodyInput } from "./input";

export function requestBody(input: BodyInput, cell: number): Aside<AnyBody> {
  return aside(
    () => new Worker(new URL("./worker.ts", import.meta.url), { type: "module" }),
    { input, cell },
    async () => (await import("./build")).bodyOf(input, cell),
  );
}

// Asks for a body mesh (worker.ts).
import { aside, type Aside } from "../aside";
import type { BodyInput } from "./input";
import type { PackedBody } from "./panels";

export function requestBody(input: BodyInput, cell: number): Aside<PackedBody> {
  return aside(
    () => new Worker(new URL("./worker.ts", import.meta.url), { type: "module" }),
    { input, cell },
    async () => {
      const { buildBody, packBody } = await import("./panels");
      return packBody(buildBody(input, cell));
    },
  );
}

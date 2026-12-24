// The mesh of a body, of a car (panels.ts) or of a truck or bus (heavy/).
import { buildHeavy, packHeavy, type PackedHeavy } from "./heavy";
import type { BodyInput } from "./input";
import { buildBody, packBody, type PackedBody } from "./panels";

export type AnyBody = PackedBody & Partial<Pick<PackedHeavy, "heavy">>;

export const bodyOf = (input: BodyInput, cell: number): AnyBody => (input.heavy ? packHeavy(buildHeavy(input, cell)) : packBody(buildBody(input, cell)));

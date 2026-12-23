// Computes the body mesh beside the page, so it stays responsive for the
// second this takes. One mesh per worker: it ends afterwards and gives its
// memory back.
import type { BodyInput } from "./input";
import { buildBody, packBody } from "./panels";

const scope = self as unknown as { onmessage: ((e: MessageEvent<{ input: BodyInput; cell: number }>) => void) | null; postMessage(m: unknown, transfer: Transferable[]): void };
scope.onmessage = (e) => {
  const p = packBody(buildBody(e.data.input, e.data.cell));
  scope.postMessage(p, [p.position.buffer, p.look.buffer, p.index.buffer, p.edges.buffer, p.creases.buffer]);
};

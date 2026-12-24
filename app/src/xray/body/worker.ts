// Computes the body mesh beside the page, so it stays responsive for the
// second this takes. One mesh per worker: it ends afterwards and gives its
// memory back.
import { bodyOf } from "./build";
import { buffersOf } from "./heavy";
import type { BodyInput } from "./input";

const scope = self as unknown as { onmessage: ((e: MessageEvent<{ input: BodyInput; cell: number }>) => void) | null; postMessage(m: unknown, transfer: Transferable[]): void };
scope.onmessage = (e) => {
  const p = bodyOf(e.data.input, e.data.cell);
  scope.postMessage(p, buffersOf(p) as ArrayBuffer[]);
};

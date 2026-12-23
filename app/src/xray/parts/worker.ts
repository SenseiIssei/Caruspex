// Builds the detailed parts beside the page; one car per worker (aside.ts).
import { buffersOf, buildDetails } from "./index";
import type { PartsInput } from "./input";

const scope = self as unknown as { onmessage: ((e: MessageEvent<{ input: PartsInput; quality: number }>) => void) | null; postMessage(m: unknown, transfer: Transferable[]): void };
scope.onmessage = (e) => {
  const parts = buildDetails(e.data.input, e.data.quality);
  scope.postMessage(parts, buffersOf(parts) as Transferable[]);
};

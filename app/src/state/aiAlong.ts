// "An AI may read along" (share.rs): whether it is on, and what was read.
// Never saved here either: the backend starts with it off.
import { call, on, type AiState } from "../api";
import { toast } from "../components/Toast";
import { createStore } from "../lib/store";

// known: this device can do it at all; a phone cannot.
export const aiStore = createStore<AiState & { known: boolean; open: boolean }>({ known: false, open: false, on: false, calls: [] });

export function startAi(): () => void {
  let heard = false;
  const stop = on("ai_along", (state) => {
    heard = true;
    aiStore.set({ known: true, ...state });
  });
  // An event that came first is newer than this answer.
  void call("ai_state")
    .then((state) => state && !heard && aiStore.set({ known: true, ...state }))
    .catch(() => undefined);
  return stop;
}

export async function switchAi(to: boolean): Promise<void> {
  try {
    const state = await call("ai_switch", { on: to });
    if (state) aiStore.set({ known: true, ...state });
  } catch (error) {
    toast(String(error), "error");
  }
}

export function showAiCalls(open: boolean): void {
  aiStore.set({ open });
}

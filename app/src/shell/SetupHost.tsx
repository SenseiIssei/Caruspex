// The first-start assistant, loaded when it opens: most starts never show it.
import { lazy, Suspense } from "react";
import { useBackendEvent } from "../lib/hooks";
import { useStore } from "../lib/store";
import { closeSetup, setupStore } from "../state/setup";

const SetupAssistant = lazy(() => import("./SetupAssistant").then((m) => ({ default: m.SetupAssistant })));

export function SetupHost() {
  const open = useStore(setupStore, (s) => s.open);
  // A car is there, so nothing is left to set up: the demo car of a run that
  // starts with one, or an adapter that connects by itself.
  useBackendEvent("connected", ({ route }) => {
    if (!setupStore.get().open) return;
    // The demo car says nothing about an adapter; the next start asks again.
    if (route?.kind === "demo") setupStore.set({ open: false, preset: null });
    else closeSetup();
  });
  return open ? (
    <Suspense>
      <SetupAssistant />
    </Suspense>
  ) : null;
}

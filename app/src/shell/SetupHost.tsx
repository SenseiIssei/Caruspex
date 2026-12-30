// The first-start assistant, loaded when it opens: most starts never show it.
import { Suspense, lazy } from "react";
import { useStore } from "../lib/store";
import { setupStore } from "../state/setup";

const SetupAssistant = lazy(() => import("./SetupAssistant").then((m) => ({ default: m.SetupAssistant })));

export function SetupHost() {
  const open = useStore(setupStore, (s) => s.open);
  return open ? (
    <Suspense fallback={null}>
      <SetupAssistant />
    </Suspense>
  ) : null;
}

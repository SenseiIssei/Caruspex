// The page of all control units in the sidebar. Its view (EcuPage.tsx) loads
// when the page is opened for the first time and stays from then on, also
// while hidden. What a search showed and saved to the Garage before is kept
// by ecu/recorded.ts, which is there from the start.
import { lazy, Suspense, useState } from "react";
import { usePageActive } from "../lib/hooks";
import "./ecu/recorded";
// The style stays in the one sheet of the start, in the order of the sidebar (pages.tsx).
import "./EcuPage.css";

const EcuPage = lazy(() => import("./EcuPage"));

export default function EcuGate() {
  const active = usePageActive();
  const [opened, setOpened] = useState(active);
  if (active && !opened) setOpened(true);
  if (!opened) return null;
  return (
    <Suspense fallback={null}>
      <EcuPage />
    </Suspense>
  );
}

// The X-ray page in the sidebar. Its view (XrayPage.tsx, with the layout and
// the views of the car) loads when the page is opened for the first time and
// stays from then on, also while hidden. What the hidden page recorded before
// is recorded by recorded.ts, which is there from the start.
import { lazy, Suspense, useState } from "react";
import { usePageActive } from "../lib/hooks";
import "./xray/recorded";

const XrayPage = lazy(() => import("./XrayPage"));

export default function XrayGate() {
  const active = usePageActive();
  const [opened, setOpened] = useState(active);
  if (active && !opened) setOpened(true);
  if (!opened) return null;
  return (
    <Suspense fallback={null}>
      <XrayPage />
    </Suspense>
  );
}

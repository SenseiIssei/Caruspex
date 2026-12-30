// The button "Auto komplett prüfen" and its window, which is loaded when it
// is opened for the first time.
import { lazy, Suspense } from "react";
import { Button } from "../components/ui";
import { translator } from "../i18n";
import { useAppEvent } from "../lib/hooks";
import { useStore } from "../lib/store";
import { canCheck, openWholeCheck, wholeCheckStore } from "../state/wholeCheckOpen";

const WholeCheckDialog = lazy(() => import("./WholeCheckDialog"));

export function WholeCheckButton({ small }: { small?: boolean }) {
  return canCheck() ? (
    <Button small={small} variant={small ? "ghost" : undefined} icon="search" className={small ? "report-button" : undefined} onClick={openWholeCheck}>
      {translator("caruspex::WholeCheck")("Auto komplett prüfen")}
    </Button>
  ) : null;
}

export function WholeCheckHost() {
  const open = useStore(wholeCheckStore, (s) => s.open);
  useAppEvent<string>("dev:page", (name) => {
    if (name === "whole-check") openWholeCheck();
  });
  return open ? (
    <Suspense>
      <WholeCheckDialog />
    </Suspense>
  ) : null;
}

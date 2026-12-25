// Resetting the service reminder with the car's own buttons, step by step.
// The instructions send nothing to the car; the card for writing shows in
// Profi mode with the demo car only. Both are loaded when somebody opens the
// page, they are not part of the start.
import { Suspense, lazy } from "react";
import { Card, Note, Page, PageHeader, Spinner } from "../components/ui";
import { t, translator } from "../i18n";
import { useProMode } from "../state/session";
import "./ServicePage.css";

const Guides = lazy(() => import("./service/GuideList"));
const CarWritesCard = lazy(() => import("./service/CarWritesCard"));

const tr = translator("caruspex::ServicePage");

export default function ServicePage() {
  const pro = useProMode();
  return (
    <Page className="service-page">
      <PageHeader
        eyebrow={t("caruspex::ThrottlePage", "WERKSTATT")}
        title={tr("Serviceanzeige zurückstellen")}
        subtitle={tr(
          "So stellst du die Anzeige nach dem Ölwechsel oder der Inspektion selbst zurück, nur mit den Tasten im Auto. Caruspex schreibt dabei nichts ins Auto.",
        )}
      />
      <Note tone="var(--warn)" icon="alert" title={tr("Erst die Arbeit, dann die Rückstellung")}>
        {tr(
          "Stell die Anzeige nur zurück, wenn der Ölwechsel oder die Inspektion wirklich gemacht ist. Sonst erinnert dich das Auto zu spät. Dabei steht das Auto, die Parkbremse ist angezogen und der Motor ist aus.",
        )}
      </Note>
      <Suspense
        fallback={
          <Card className="service-loading">
            <Spinner size={18} />
          </Card>
        }
      >
        <Guides />
      </Suspense>
      {pro ? (
        <Suspense fallback={null}>
          <CarWritesCard />
        </Suspense>
      ) : null}
    </Page>
  );
}

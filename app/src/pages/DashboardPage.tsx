// Start page (DashboardPage.cpp): the connected car as a picture, its health
// as a ring with every finding listed beside it, key values as tiles and the
// live gauges.
import { Suspense, lazy, useState } from "react";
import { call } from "../api";
import type { IconName } from "../components/Icon";
import { Icon } from "../components/Icon";
import { ScoreRing } from "../components/ScoreRing";
import { FindingRow } from "../components/Tiles";
import { Button, Card, Page, cx } from "../components/ui";
import { VehicleDiagram } from "../components/VehicleDiagram";
import { t, translator } from "../i18n";
import { useAppEvent } from "../lib/hooks";
import { emitApp } from "../lib/store";
import { navigate, openReport } from "../shell/nav";
import { readEverything, useReadAll } from "../state/readAll";
import { useAllFaults } from "../state/allFaults";
import { allValues } from "../state/allValues";
import { useProMode, useSession } from "../state/session";
import "../report/ShareDialog.css";
import { sessionFacts } from "../report/share";
import { useHealthRating } from "./dashboard/useHealthRating";
import { ReadAllCard } from "./dashboard/ReadAllCard";
import { WhatToDoCard } from "./dashboard/WhatToDoCard";
import { ModelChoice } from "./dashboard/ModelChoice";
import { LiveTiles } from "./dashboard/LiveTiles";
import { GaugeCard } from "./dashboard/GaugeCard";
import "../components/ReadSteps.css";
import "./DashboardPage.css";

const ShareDialog = lazy(() => import("../report/ShareDialog").then((m) => ({ default: m.ShareDialog })));

const tr = translator("caruspex::DashboardPage");
const tw = translator("caruspex::WhatToDoPage");

export default function DashboardPage() {
  const connected = useSession((s) => s.connected);
  const busy = useSession((s) => s.busy);
  const identity = useSession((s) => s.identity);
  const adapter = useSession((s) => s.adapter);
  const transport = useSession((s) => s.transport);
  const protocol = useSession((s) => s.protocol);
  const faults = useAllFaults();
  const haveRead = useSession((s) => s.haveFaults);
  const status = useSession((s) => s.status);
  const truck = useSession((s) => s.j1939);
  const reading = useReadAll((s) => s.running);
  const pro = useProMode();
  const link = useSession((s) => s.link);
  const linkText = useSession((s) => s.linkText);
  const reconnecting = useSession((s) => s.reconnecting);
  const brand = identity?.codeBrand ?? "";
  // "Teilen": the summary as a QR code.
  const [sharing, setSharing] = useState(false);
  // --page share: the start page with the QR code open.
  useAppEvent<string>("dev:page", (name) => {
    if (name !== "share") return;
    navigate("start");
    setSharing(true);
  });

  // No car and nothing read: every card below the first one would be empty.
  const empty = !connected && !haveRead;

  // The score ring and the findings list (dashboard/useHealthRating.ts).
  const shown = useHealthRating({ connected, haveRead, faults, status, brand });

  // --- Hero ---------------------------------------------------------------------------
  let stateTone = "var(--accent)";
  let stateText = busy || reading ? tw("Das Auto wird gerade gelesen") : truck
    ? tr("Verbunden. Auto prüfen liest Fehler, Bereitschaft und Fahrzeugdaten.")
    : tr("Verbunden. Alles auslesen fragt nach Fahrzeugdaten, Fehlern und jedem Steuergerät.");
  if (haveRead) {
    const stored = faults.filter((f) => f.stored).length;
    if (faults.length === 0) {
      stateTone = "var(--good)";
      stateText = tr("Kein Fehler gespeichert.");
    } else {
      stateTone = stored > 0 ? "var(--bad)" : "var(--warn)";
      stateText = faults.length === 1 ? tr("1 Eintrag im Fehlerspeicher.") : tr("%1 Einträge im Fehlerspeicher.", faults.length);
    }
  }
  let subtitle = identity ? identity.subtitle : pro ? tr("%1 über %2, Protokoll %3", adapter, transport, protocol) : "";
  if (reconnecting) {
    subtitle = tr("Steckt der Adapter noch fest, und ist die Zündung an? Sobald er antwortet, geht es von selbst weiter.");
  } else if (!connected) {
    subtitle =
      link === "error"
        ? tr("Prüfe, ob der Adapter fest steckt und die Zündung an ist. Dann noch einmal verbinden.")
        : tr("Adapter einstecken, Zündung an, verbinden. Danach steht hier, was mit dem Auto los ist und was zu tun ist.");
  }

  const primary = () => {
    if (!connected) {
      navigate("connect");
      // With the adapter of last time there is nothing left to choose.
      emitApp("connect:again");
      return;
    }
    // A truck speaks J1939: its units all come with the faults.
    if (!truck) {
      void readEverything();
      return;
    }
    void call("read_faults");
    void call("read_details");
  };

  return (
    <Page className="dashboard-page">
      <Card className="dash-hero">
        <div className="dash-hero-row">
          <div className="dash-hero-text">
            <div className="eyebrow">{connected ? tr("Dein Fahrzeug") : link === "offline" ? tr("Willkommen") : ""}</div>
            <h1 className="headline">{connected ? identity?.title || tr("Verbundenes Fahrzeug") : link === "offline" ? tr("Noch kein Auto verbunden") : linkText}</h1>
            {subtitle ? <div className="subtle">{subtitle}</div> : null}
            {connected ? <ModelChoice /> : null}
            {connected ? (
              <div className="dash-state fade-in" key={stateText}>
                <span className="dash-state-dot" style={{ background: stateTone }} />
                <span>{stateText}</span>
              </div>
            ) : null}
            <div className={cx("dash-hero-buttons", !connected && "first")}>
              <Button variant="primary" icon={connected ? "sparkles" : "plug"} disabled={reading || link === "connecting"} onClick={primary}>
                {!connected ? tr("Verbinden") : truck ? tr("Auto prüfen") : tr("Alles auslesen")}
              </Button>
              {!connected && !reconnecting ? (
                <Button icon="sparkles" onClick={() => emitApp("connect:demo")}>
                  {tr("Demo-Auto ausprobieren")}
                </Button>
              ) : null}
              {pro && connected ? (
                <Button
                  icon="activity"
                  onClick={() => {
                    navigate("live");
                    emitApp("live:toggle");
                  }}
                >
                  {tr("Live-Werte")}
                </Button>
              ) : null}
              {connected && !truck ? (
                <Button
                  icon="list"
                  title={t("caruspex::ValuesPage", "Jeder Wert deines Autos mit Name, Zahl und Einheit, im Vollbild")}
                  onClick={() => {
                    allValues.set({ full: true });
                    navigate("values");
                  }}
                >
                  {t("caruspex::ValuesPage", "Alle Werte")}
                </Button>
              ) : null}
              {connected ? (
                <>
                  <Button icon="file" title={tr("Alles Gelesene als PDF speichern oder drucken")} onClick={openReport}>
                    {tr("Prüfbericht")}
                  </Button>
                  <Button
                    icon="qr"
                    title={t("caruspex::Usability", "Die Zusammenfassung als QR-Code fürs Handy, ohne Konto und ohne Server")}
                    onClick={() => setSharing(true)}
                  >
                    {t("caruspex::Usability", "Teilen")}
                  </Button>
                </>
              ) : null}
            </div>
          </div>
          <button
            type="button"
            className="dash-hero-car"
            title={t("caruspex::XrayPage", "Röntgenansicht öffnen")}
            onClick={() => navigate("xray")}
          >
            <VehicleDiagram body={connected ? (identity?.body ?? 0) : 0} scanning={busy && connected} />
            <span className="dash-hero-xray">
              <Icon name="cube" size={14} />
              {t("caruspex::XrayPage", "In 3D ansehen")}
            </span>
          </button>
        </div>
      </Card>

      {/* While it reads, the steps come first; then the result does. */}
      {reading ? <ReadAllCard /> : null}
      {empty ? null : (
        <>
          <WhatToDoCard />
          {reading ? null : <ReadAllCard />}
          <div className="dash-middle">
            <Card className="dash-health">
              <div className="dash-health-row">
                <ScoreRing score={shown.score} caption={shown.caption} subcaption={shown.subcaption} busy={busy && connected} size={220} />
                <div className="dash-findings">
                  <h2 className="section-title">{tr("Was Caruspex gefunden hat")}</h2>
                  <div className="subtle">{tw("Das Dringendste steht oben.")}</div>
                  <div className="dash-findings-list">
                    {shown.findings.map((f, i) => (
                      <div key={`${f.title}-${i}`} className="fade-in" style={{ animationDelay: `${i * 60}ms` }}>
                        <FindingRow
                          icon={f.icon as IconName}
                          tint={f.tint}
                          title={f.title}
                          text={f.text}
                          meta={f.meta || undefined}
                          onClick={shown.clickableFaults && f.icon === "alert" ? () => navigate("faults") : undefined}
                        />
                      </div>
                    ))}
                  </div>
                </div>
              </div>
            </Card>
            <LiveTiles />
          </div>
          <GaugeCard connected={connected} />
        </>
      )}
      {sharing ? (
        <Suspense>
          <ShareDialog facts={sessionFacts()} onClose={() => setSharing(false)} />
        </Suspense>
      ) : null}
    </Page>
  );
}

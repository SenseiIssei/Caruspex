// The update dialog: what is new in the found version, then "Jetzt
// aktualisieren" downloads it, checks its signature and installs it
// (update.rs). The download page takes the place of the button where this
// copy cannot replace itself (a .deb install). On an iPhone the button opens
// TestFlight. On Android the checked APK goes to the installer of the system;
// without the permission for that the browser loads it.
import { useEffect, useRef, useState, type ReactNode } from "react";
import { call, on, type UpdateInfo } from "../api";
import { Modal } from "../components/Modal";
import { Button, Note, Progress } from "../components/ui";
import { isIos, isMobileApp } from "../lib/platform";
import { localeDate, localeNumber, translator } from "../i18n";
import { appendLog, useSession } from "../state/session";

const tr = translator("caruspex::UpdateDialog");

type Phase = "ask" | "loading" | "restarting" | "page" | "asked" | "notAllowed" | "failed";

// The change list is Markdown of changelog/<version>.md: bold lines as
// headings, "- " as points, the rest as paragraphs.
function Notes({ text }: { text: string }) {
  const blocks: ReactNode[] = [];
  let points: string[] = [];
  const flush = () => {
    if (points.length > 0) {
      blocks.push(
        <ul key={blocks.length} className="update-points">
          {points.map((p, i) => (
            <li key={i}>{p}</li>
          ))}
        </ul>,
      );
      points = [];
    }
  };
  for (const raw of text.split("\n")) {
    const line = raw.trim();
    if (line.startsWith("- ")) {
      points.push(line.slice(2).replace(/\*\*/g, ""));
      continue;
    }
    flush();
    if (!line) continue;
    const heading = /^\*\*(.+)\*\*$/.exec(line);
    blocks.push(
      heading ? (
        <div key={blocks.length} className="update-heading">
          {heading[1]}
        </div>
      ) : (
        <p key={blocks.length}>{line.replace(/\*\*/g, "")}</p>
      ),
    );
  }
  flush();
  return <div className="update-notes">{blocks}</div>;
}

function megabytes(bytes: number): string {
  return localeNumber(bytes / (1024 * 1024), 1);
}

export function UpdateDialog({ update, autoStart, onClose }: { update: UpdateInfo; autoStart: boolean; onClose: () => void }) {
  const [phase, setPhase] = useState<Phase>("ask");
  const [progress, setProgress] = useState({ received: 0, total: 0 });
  const [error, setError] = useState("");
  const connected = useSession((s) => s.connected);
  // Android installs with the app closed: no download while the car is on the line.
  const handsOver = isMobileApp && update.canInstall;
  const blocked = handsOver && connected;

  useEffect(() => on("update_progress", (p) => setProgress(p)), []);

  const install = async () => {
    setPhase("loading");
    setError("");
    setProgress({ received: 0, total: 0 });
    appendLog(tr("Lade Version %1 ...", update.version));
    try {
      const outcome = await call("install_update");
      setPhase(outcome === "quit" ? "restarting" : outcome);
      if (outcome === "notAllowed") return;
      appendLog(
        outcome === "quit"
          ? tr("Version %1 ist geprüft und wird installiert, Caruspex startet neu.", update.version)
          : outcome === "asked"
            ? tr("Version %1 ist geprüft, Android fragt nach der Installation.", update.version)
            : tr("Die Downloadseite ist im Browser geöffnet."),
      );
    } catch (e) {
      const message = String(e);
      setError(message);
      setPhase("failed");
      appendLog(message);
    }
  };

  // The address leads straight to the update: TestFlight, or the APK.
  const open = () => {
    setError("");
    setPhase("ask");
    call("open_url", { url: update.url }).catch((e) => {
      setError(String(e));
      setPhase("failed");
    });
  };

  // Back from the switch in the Android settings it goes on by itself; still
  // off, the same question stands there again.
  const settingsOpen = useRef(false);
  const allow = () => {
    settingsOpen.current = true;
    call("open_install_settings").catch((e) => {
      settingsOpen.current = false;
      setError(String(e));
      setPhase("failed");
    });
  };
  const installRef = useRef(install);
  installRef.current = install;
  useEffect(() => {
    const back = () => {
      if (document.hidden || !settingsOpen.current) return;
      settingsOpen.current = false;
      void installRef.current();
    };
    document.addEventListener("visibilitychange", back);
    return () => document.removeEventListener("visibilitychange", back);
  }, []);

  // "Updates automatisch installieren": no question, straight to the download.
  useEffect(() => {
    if (autoStart && update.canInstall && !isMobileApp) void install();
    // Only once, for the version found at start.
  }, []);

  const busy = phase === "loading" || phase === "restarting";
  const percent = progress.total > 0 ? (progress.received / progress.total) * 100 : undefined;

  const footer =
    phase === "restarting" || phase === "page" ? (
      <Button onClick={onClose}>{tr("Schließen")}</Button>
    ) : (
      <>
        <Button onClick={onClose} disabled={busy}>
          {tr("Später")}
        </Button>
        {handsOver && (phase === "failed" || phase === "notAllowed") ? <Button onClick={open}>{tr("Mit dem Browser laden")}</Button> : null}
        {phase === "notAllowed" ? (
          <Button variant="primary" icon="settings" onClick={allow}>
            {tr("Zum Schalter")}
          </Button>
        ) : update.canInstall ? (
          <Button variant="primary" icon="download" busy={busy} disabled={busy || blocked} onClick={() => void install()}>
            {phase === "failed" ? tr("Noch einmal versuchen") : phase === "asked" ? tr("Noch einmal öffnen") : tr("Jetzt aktualisieren")}
          </Button>
        ) : (
          <Button variant="primary" icon="download" onClick={open}>
            {isMobileApp ? tr("Jetzt aktualisieren") : tr("Zur Downloadseite")}
          </Button>
        )}
      </>
    );

  return (
    <Modal small icon="sparkles" title={tr("Caruspex %1 ist da", update.version)} onClose={busy ? () => undefined : onClose} footer={footer}>
      <div className="update-dialog">
        {update.date ? <div className="hint">{tr("Veröffentlicht am %1", localeDate(update.date))}</div> : null}
        {update.notes ? <Notes text={update.notes} /> : null}
        {phase === "loading" ? (
          <div className="update-progress">
            <Progress value={percent} indeterminate={percent === undefined} />
            <div className="hint">
              {progress.total > 0
                ? tr("%1 von %2 MB geladen", megabytes(progress.received), megabytes(progress.total))
                : tr("%1 MB geladen", megabytes(progress.received))}
            </div>
          </div>
        ) : null}
        {phase === "restarting" ? (
          <Note tone="var(--good)" icon="check-circle">
            {tr("Die Signatur stimmt. Caruspex schließt sich jetzt, installiert die neue Version und startet neu.")}
          </Note>
        ) : null}
        {phase === "asked" ? (
          <Note tone="var(--good)" icon="check-circle">
            {tr("Die Signatur stimmt. Android fragt jetzt, ob Caruspex aktualisiert werden soll.")}
          </Note>
        ) : null}
        {phase === "notAllowed" ? (
          <Note icon="info">
            {tr(
              "Android lässt Caruspex noch keine Updates installieren. Der Schalter dafür steht auf der nächsten Seite. Caruspex nutzt ihn nur für die eigenen Updates und nur nach einem Tipp auf „Jetzt aktualisieren“.",
            )}
          </Note>
        ) : null}
        {phase === "page" ? (
          <Note icon="info">
            {tr("Diese Installation lässt sich nicht selbst ersetzen. Die Downloadseite ist im Browser geöffnet.")}
          </Note>
        ) : null}
        {phase === "failed" ? (
          <Note tone="var(--bad)" icon="alert">
            {error}
          </Note>
        ) : null}
        {phase === "ask" || phase === "failed" ? (
          <div className="hint">
            {blocked
              ? tr("Bitte zuerst die Verbindung zum Auto trennen. Android schließt Caruspex beim Installieren.")
              : handsOver
              ? tr("Caruspex lädt die neue Version von GitHub und prüft ihre Signatur. Dann fragt Android, ob sie installiert werden soll. Garage und Einstellungen bleiben erhalten.")
              : update.canInstall
              ? tr("Caruspex lädt das Paket von GitHub und installiert es nur, wenn seine Signatur stimmt.")
              : isIos
                ? tr("Der Knopf öffnet Caruspex in TestFlight. Dort lässt sich die neue Version installieren.")
                : isMobileApp
                  ? tr("Der Browser lädt die neue Version. Danach die geladene Datei öffnen und die Installation bestätigen. Garage und Einstellungen bleiben erhalten.")
                  : tr("Diese Installation wird über die Downloadseite aktualisiert.")}
          </div>
        ) : null}
      </div>
    </Modal>
  );
}

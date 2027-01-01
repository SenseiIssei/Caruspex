// Custom title bar for the frameless window (TitleBar.cpp): logo, the
// connection capsule in the middle, quick toggles and the window buttons.
// The empty parts are a drag region; double-click maximises.
import { useEffect, useState, type CSSProperties, type ReactNode } from "react";
import { insideTauri, type UpdateInfo } from "../api";
import { Icon } from "../components/Icon";
import { KklAbilities } from "../components/KklInfo";
import { Spinner } from "../components/ui";
import { t } from "../i18n";
import { isMobileApp } from "../lib/platform";
import { kkl, useOverKkl } from "../state/kLine";
import { useSession } from "../state/session";
import { AiSign } from "./AiAlong";
import { navigate } from "./nav";

const TB = "caruspex::TitleBar";

async function currentWindow() {
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  return getCurrentWindow();
}

// The window buttons only act inside the app window; in a browser preview
// they are part of the picture.
function windowAction(action: "minimize" | "toggleMaximize" | "close"): void {
  if (!insideTauri) return;
  void currentWindow().then((w) => w[action]());
}

export function TitleBar({
  version,
  update,
  onOpenUpdate,
  logOpen,
  onToggleLog,
  onToggleSidebar,
  onSearch,
  onReport,
  demoClock,
}: {
  version: string;
  update: UpdateInfo | null;
  onOpenUpdate: () => void;
  logOpen: boolean;
  onToggleLog: () => void;
  // Not at phone width: the bar at the bottom opens the pages there.
  onToggleSidebar?: () => void;
  onSearch?: () => void;
  onReport: () => void;
  // The clock control of an instance started with --demo-clock.
  demoClock?: ReactNode;
}) {
  const link = useSession((s) => s.link);
  const linkText = useSession((s) => s.linkText);
  const overKkl = useOverKkl();
  const kklUnit = useSession((s) => s.kklUnit);
  const [abilities, setAbilities] = useState(false);
  const [maximised, setMaximised] = useState(false);

  useEffect(() => {
    // A phone has no window to maximise: there the question is an error.
    if (!insideTauri || isMobileApp) return;
    let over = false;
    let stop: (() => void) | undefined;
    const follow = async () => {
      const w = await currentWindow();
      const ask = async () => {
        const now = await w.isMaximized();
        if (!over) setMaximised(now);
      };
      const off = await w.onResized(() => void ask().catch(() => undefined));
      if (over) off();
      else stop = off;
      await ask();
    };
    // Without an answer the button only keeps its name.
    void follow().catch(() => undefined);
    return () => {
      over = true;
      stop?.();
    };
  }, []);

  useEffect(() => {
    document.documentElement.classList.toggle("maximised", maximised);
  }, [maximised]);

  const tone =
    link === "online" ? "var(--good)" : link === "connecting" ? "var(--warn)" : link === "error" ? "var(--bad)" : "var(--text-faint)";
  // At phone width only the state fits, not the protocol behind it.
  const online = t("caruspex::ConnectPage", "Verbunden");
  const text =
    !onToggleSidebar && link === "online"
      ? online
      : overKkl && link === "online"
        ? // The cable reaches one unit at a time, so the capsule says which.
          [online, t("caruspex::Usability", "KKL-Kabel"), kklUnit].filter(Boolean).join(" · ")
        : linkText || t(TB, "Nicht verbunden");

  return (
    <header className="titlebar" data-tauri-drag-region>
      {onToggleSidebar ? (
        <button
          type="button"
          className="tool-button sidebar-toggle"
          title={t(TB, "Seitenleiste ein- oder ausklappen")}
          aria-label={t(TB, "Seitenleiste ein- oder ausklappen")}
          onClick={onToggleSidebar}
        >
          <Icon name="sidebar" size={18} />
        </button>
      ) : null}
      <div className="logo-mark" data-tauri-drag-region>
        <Icon name="car" size={18} stroke={2} />
      </div>
      <span className="brand" data-tauri-drag-region>
        Caruspex
      </span>
      <span className="version" data-tauri-drag-region>
        v{version}
      </span>
      <div className="titlebar-centre" data-tauri-drag-region>
        <button
          className={`capsule capsule-${link}`}
          style={{ "--tone": tone } as CSSProperties}
          title={overKkl ? kkl("Was diese Verbindung kann") : t(TB, "Verbindung öffnen")}
          onClick={() => (overKkl ? setAbilities(true) : navigate("connect"))}
        >
          {link === "connecting" ? (
            <Spinner size={14} />
          ) : (
            <Icon name={link === "online" ? "plug" : "unplug"} size={14} className="capsule-icon" />
          )}
          <span className="capsule-text ltr-safe">{text}</span>
        </button>
      </div>
      {abilities ? <KklAbilities onClose={() => setAbilities(false)} /> : null}
      <AiSign />
      {update ? (
        <button
          className="btn primary update-button"
          title={t(TB, "Zeigt, was neu ist, und aktualisiert Caruspex")}
          aria-label={t(TB, "Version %1 ist da", update.version)}
          onClick={onOpenUpdate}
        >
          {/* At phone width the sentence would take the room of the state. */}
          {onToggleSidebar ? (
            t(TB, "Version %1 ist da", update.version)
          ) : (
            <>
              <Icon name="download" size={15} />
              {update.version}
            </>
          )}
        </button>
      ) : null}
      {onSearch ? (
        <button
          type="button"
          className="tool-button"
          title={`${t("caruspex::PageSearch", "Seite suchen")} (Ctrl+K)`}
          aria-label={t("caruspex::PageSearch", "Seite suchen")}
          onClick={onSearch}
        >
          <Icon name="search" size={18} />
        </button>
      ) : null}
      <button
        type="button"
        className="tool-button"
        title={t("caruspex::Problem", "Problem melden")}
        aria-label={t("caruspex::Problem", "Problem melden")}
        onClick={onReport}
      >
        <Icon name="message" size={18} />
      </button>
      <button
        className={`tool-button${logOpen ? " on" : ""}`}
        title={t(TB, "Protokoll ein- oder ausblenden")}
        aria-label={t(TB, "Protokoll ein- oder ausblenden")}
        aria-pressed={logOpen}
        onClick={onToggleLog}
      >
        <Icon name="terminal" size={18} />
      </button>
      {demoClock}
      <div className="window-buttons">
        <button
          type="button"
          className="window-button"
          title={t(TB, "Minimieren")}
          aria-label={t(TB, "Minimieren")}
          onClick={() => windowAction("minimize")}
        >
          <Icon name="minimise" size={16} />
        </button>
        <button
          type="button"
          className="window-button"
          title={maximised ? t(TB, "Wiederherstellen") : t(TB, "Maximieren")}
          aria-label={maximised ? t(TB, "Wiederherstellen") : t(TB, "Maximieren")}
          onClick={() => windowAction("toggleMaximize")}
        >
          <Icon name={maximised ? "restore" : "maximise"} size={16} />
        </button>
        <button
          type="button"
          className="window-button close"
          title={t(TB, "Schließen")}
          aria-label={t(TB, "Schließen")}
          onClick={() => windowAction("close")}
        >
          <Icon name="x" size={16} />
        </button>
      </div>
    </header>
  );
}

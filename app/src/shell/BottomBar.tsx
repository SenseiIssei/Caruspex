// The bar at the bottom of a phone: the pages used most within reach of the
// thumb, and "More" for the menu with all of them. It is a row of its own
// below the page, so nothing on a page hides behind it.
import { type CSSProperties } from "react";
import { Icon, type IconName } from "../components/Icon";
import { t } from "../i18n";
import { useAllFaults } from "../state/allFaults";
import { useProMode, useSession } from "../state/session";
import { navigate, useCurrentPage } from "./nav";
import type { PageId } from "./pages";

const BB = "caruspex::BottomBar";

// Short names: five of them share the width of a phone.
const ENTRIES: { id: PageId; icon: IconName; label: () => string; pro?: boolean }[] = [
  { id: "start", icon: "home", label: () => t("caruspex::MainWindow", "Start") },
  { id: "faults", icon: "alert", label: () => t(BB, "Fehler") },
  { id: "live", icon: "activity", label: () => t(BB, "Live"), pro: true },
  { id: "drive", icon: "steering", label: () => t(BB, "Fahren") },
];

export function BottomBar({ menuOpen, onToggleMenu, onNavigate }: { menuOpen: boolean; onToggleMenu: () => void; onNavigate: () => void }) {
  const page = useCurrentPage();
  const pro = useProMode();
  const connected = useSession((s) => s.connected);
  const all = useAllFaults().length;
  const faults = connected ? all : 0;
  const due = useSession((s) => s.servicesDue);
  const entries = ENTRIES.filter((e) => pro || !e.pro);
  const elsewhere = !entries.some((e) => e.id === page);

  return (
    <nav className="bottom-bar" aria-label={t(BB, "Hauptseiten")}>
      {entries.map(({ id, icon, label }) => (
        <button
          key={id}
          type="button"
          className={`bottom-entry${page === id && !menuOpen ? " active" : ""}`}
          aria-current={page === id ? "page" : undefined}
          onClick={() => {
            navigate(id);
            onNavigate();
          }}
        >
          <Icon name={icon} size={22} />
          <span className="bottom-text">{label()}</span>
          {id === "faults" && faults > 0 ? (
            <span className="bottom-badge" style={{ "--tone": "var(--bad)" } as CSSProperties}>
              {faults > 99 ? "99+" : faults}
            </span>
          ) : null}
        </button>
      ))}
      <button
        type="button"
        className={`bottom-entry${menuOpen || elsewhere ? " active" : ""}`}
        aria-expanded={menuOpen}
        onClick={onToggleMenu}
      >
        <Icon name="menu" size={22} />
        <span className="bottom-text">{t(BB, "Mehr")}</span>
        {due > 0 ? <span className="bottom-badge dot" style={{ "--tone": "var(--warn)" } as CSSProperties} /> : null}
      </button>
    </nav>
  );
}

// The page search (Ctrl+K, or the magnifier in the title bar): type a few
// letters of a page, arrow keys choose, Enter opens it.
import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";
import { Icon } from "../components/Icon";
import { t } from "../i18n";
import { useBack } from "../lib/back";
import { useKLinePages } from "../state/kLine";
import { useProMode } from "../state/session";
import { findPages } from "./findPages";
import { navigate } from "./nav";
import { PAGES, type PageEntry } from "./pages";
import { searchKey } from "./searchKey";

const PS = "caruspex::PageSearch";

// Every page with the heading it stands under in the sidebar.
function withGroups(): Map<PageEntry, string> {
  const groups = new Map<PageEntry, string>();
  let group = "";
  for (const page of PAGES) {
    if (page.section) group = page.section();
    groups.set(page, page.bottom ? "" : group);
  }
  return groups;
}

export function PageSearch({ onClose }: { onClose: () => void }) {
  const pro = useProMode();
  const kLine = useKLinePages();
  const [text, setText] = useState("");
  const [at, setAt] = useState(0);
  const id = useId();
  const list = useRef<HTMLDivElement>(null);
  const [groups] = useState(withGroups);
  const hits = findPages(
    PAGES.filter((p) => (pro || !p.pro) && (kLine || !p.cable)),
    text,
    (p) => ({ name: p.label(), group: groups.get(p) ?? "" }),
  );
  const chosen = Math.min(at, hits.length - 1);

  useBack(true, onClose);
  // The focus goes back to where it was, unless a page was opened.
  const opened = useRef(false);
  useEffect(() => {
    const before = document.activeElement as HTMLElement | null;
    return () => {
      if (!opened.current && before && document.contains(before)) before.focus({ preventScroll: true });
    };
  }, []);
  useEffect(() => {
    list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  }, [chosen, text]);

  const open = (page: PageEntry | undefined) => {
    if (!page) return;
    opened.current = true;
    onClose();
    navigate(page.id);
  };
  const onKey = (e: KeyboardEvent) => {
    const does = searchKey(e.nativeEvent);
    if (!does) return;
    if (does === "close") onClose();
    else if (does === "open") open(hits[chosen]);
    else if (does === "down") setAt(hits.length ? (chosen + 1) % hits.length : 0);
    else if (does === "up") setAt(hits.length ? (chosen - 1 + hits.length) % hits.length : 0);
    e.preventDefault();
    e.stopPropagation();
  };

  return (
    <div className="modal-backdrop page-search-backdrop" onMouseDown={onClose}>
      <div className="page-search" role="dialog" aria-modal aria-label={t(PS, "Seite suchen")} onMouseDown={(e) => e.stopPropagation()} onKeyDown={onKey}>
        <label className="page-search-field">
          <Icon name="search" size={18} />
          <input
            autoFocus
            role="combobox"
            aria-expanded
            aria-controls={id}
            aria-activedescendant={hits.length ? `${id}-${hits[chosen]!.id}` : undefined}
            aria-label={t(PS, "Seite suchen")}
            placeholder={t(PS, "Seite suchen")}
            value={text}
            onChange={(e) => {
              setText(e.target.value);
              setAt(0);
            }}
          />
        </label>
        <div className="page-search-list" role="listbox" id={id} ref={list} aria-label={t(PS, "Seite suchen")}>
          {hits.map((page, i) => (
            <div
              key={page.id}
              id={`${id}-${page.id}`}
              role="option"
              aria-selected={i === chosen}
              className="page-search-hit"
              onMouseMove={() => i !== chosen && setAt(i)}
              onClick={() => open(page)}
            >
              <Icon name={page.icon} size={18} />
              <span className="grow">{page.label()}</span>
              <span className="page-search-group">{groups.get(page)}</span>
            </div>
          ))}
          {hits.length === 0 ? <div className="page-search-none">{t(PS, "Keine Seite gefunden")}</div> : null}
        </div>
      </div>
    </div>
  );
}

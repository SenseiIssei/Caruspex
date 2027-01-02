// The groups of the sidebar: which entries stand under which heading, and
// which of them are folded, remembered over a restart.
import type { PageEntry } from "./pages";

export interface NavGroup {
  // The page that starts the section in PAGES, or "" for the first entries.
  key: string;
  heading?: () => string;
  entries: PageEntry[];
}

// Beginners see the everyday pages only. A connection over the KKL cable has
// the units of "scan" on "Alle Steuergeräte".
export const pageShown = (pro: boolean, overKkl: boolean) => (p: PageEntry) => (pro || !p.pro) && !(overKkl && p.id === "scan");

// The section belongs to all entries up to the next one, also when the entry
// that carries it is not shown (beginners see the everyday pages only).
export function navGroups(pages: PageEntry[], shown: (p: PageEntry) => boolean): NavGroup[] {
  const groups: NavGroup[] = [{ key: "", entries: [] }];
  for (const entry of pages) {
    if (entry.bottom) continue;
    if (entry.section) groups.push({ key: entry.id, heading: entry.section, entries: [] });
    if (shown(entry)) groups[groups.length - 1]!.entries.push(entry);
  }
  return groups.filter((g) => g.entries.length > 0);
}

// The pages without some of them. The heading of a page that goes moves to the
// next one of its group, so nothing slips into the group above.
export function leaveOut(pages: PageEntry[], out: (p: PageEntry) => boolean): PageEntry[] {
  const kept: PageEntry[] = [];
  let heading: PageEntry["section"];
  for (const page of pages) {
    if (page.section || page.bottom) heading = page.section;
    if (out(page)) continue;
    kept.push(heading && !page.section ? { ...page, section: heading } : page);
    heading = undefined;
  }
  return kept;
}

const KEY = "caruspex.nav.folded";
// Until somebody folds or opens a group: the pages for K-Line cables stay
// folded, most cars never need them.
const AT_FIRST = "scan";

export function readFolded(): string[] {
  try {
    return (localStorage.getItem(KEY) ?? AT_FIRST).split(",").filter(Boolean);
  } catch {
    return [];
  }
}

export function toggleFolded(folded: string[], key: string): string[] {
  const next = folded.includes(key) ? folded.filter((k) => k !== key) : [...folded, key];
  try {
    localStorage.setItem(KEY, next.join(","));
  } catch {
    // Blocked storage: folded for this run only.
  }
  return next;
}

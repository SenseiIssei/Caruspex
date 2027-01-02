// The menu bar of macOS. The one Tauri shows by itself knows no page, and its
// items for closing, minimising and full screen do nothing: they need a window
// with a system frame, and Caruspex draws its own. The pages come from the
// list of the sidebar, in its groups and under its names.
// Loaded on a Mac only (App.tsx).
import type { MenuItemOptions, PredefinedMenuItemOptions, SubmenuOptions } from "@tauri-apps/api/menu";
import { t, translator } from "../i18n";
import { ACCESS } from "../lib/access";
import { reportProblem } from "../state/problem";
import { navigate } from "./nav";
import { navGroups } from "./navGroups";
import { PAGES, type PageEntry } from "./pages";

const mm = translator("caruspex::MacMenu");
const TB = "caruspex::TitleBar";

export interface MacMenuActions {
  search: () => void;
  toggleSidebar: () => void;
  toggleLog: () => void;
}

type Item = MenuItemOptions | PredefinedMenuItemOptions | SubmenuOptions;
type Predefined = PredefinedMenuItemOptions["item"];

const line: PredefinedMenuItemOptions = { item: "Separator" };
const system = (item: Predefined, text: string): PredefinedMenuItemOptions => ({ item, text });

// The menu bar stays usable while a dialog of the page waits for an answer;
// like Ctrl+K, nothing may change behind it then.
const item = (text: string, run: () => void, accelerator?: string): MenuItemOptions => ({
  text,
  accelerator,
  action: () => {
    if (!document.querySelector('[role="dialog"][aria-modal]')) run();
  },
});

async function onWindow(action: "minimize" | "toggleMaximize" | "close" | "fullScreen"): Promise<void> {
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  const window = getCurrentWindow();
  if (action === "fullScreen") await window.setFullscreen(!(await window.isFullscreen()));
  else await window[action]();
}
const windowItem = (text: string, action: Parameters<typeof onWindow>[0], accelerator?: string): MenuItemOptions => ({
  text,
  accelerator,
  action: () => void onWindow(action).catch(() => undefined),
});

export function macMenu(shown: (p: PageEntry) => boolean, actions: MacMenuActions): SubmenuOptions[] {
  const page = (p: PageEntry) => item(p.label(), () => navigate(p.id));
  const pages: Item[] = navGroups(PAGES, shown).flatMap(({ heading, entries }): Item[] =>
    heading ? [{ text: heading(), items: entries.map(page) }] : [...entries.map(page), line],
  );
  return [
    {
      text: "Caruspex",
      items: [
        system({ About: null }, mm("Über Caruspex")),
        line,
        item(`${t("caruspex::MainWindow", "Einstellungen")} …`, () => navigate("settings"), "Cmd+,"),
        line,
        system("Services", mm("Dienste")),
        line,
        system("Hide", mm("Caruspex ausblenden")),
        system("HideOthers", mm("Andere ausblenden")),
        system("ShowAll", mm("Alle einblenden")),
        line,
        system("Quit", mm("Caruspex beenden")),
      ],
    },
    {
      text: mm("Bearbeiten"),
      items: [
        system("Undo", mm("Widerrufen")),
        system("Redo", mm("Wiederholen")),
        line,
        system("Cut", mm("Ausschneiden")),
        system("Copy", mm("Kopieren")),
        system("Paste", mm("Einsetzen")),
        system("SelectAll", mm("Alles auswählen")),
      ],
    },
    {
      text: mm("Darstellung"),
      items: [
        item(t("caruspex::PageSearch", "Seite suchen"), actions.search, "Cmd+K"),
        line,
        item(t(TB, "Seitenleiste ein- oder ausklappen"), actions.toggleSidebar, "Ctrl+Cmd+S"),
        item(t(TB, "Protokoll ein- oder ausblenden"), actions.toggleLog, "Alt+Cmd+L"),
        line,
        windowItem(t("caruspex::Usability", "Vollbild"), "fullScreen", "Ctrl+Cmd+F"),
      ],
    },
    { text: t(ACCESS, "Seiten"), items: [...pages, line, ...PAGES.filter((p) => p.bottom && shown(p)).map(page)] },
    {
      // By these two ids Tauri tells macOS which menus are Window and Help.
      id: "__tauri_window_menu__",
      text: mm("Fenster"),
      items: [
        windowItem(t(TB, "Minimieren"), "minimize", "Cmd+M"),
        windowItem(t(TB, "Maximieren"), "toggleMaximize"),
        line,
        windowItem(t(TB, "Schließen"), "close", "Cmd+W"),
      ],
    },
    { id: "__tauri_help_menu__", text: mm("Hilfe"), items: [item(t("caruspex::Problem", "Problem melden"), () => reportProblem())] },
  ];
}

// One after the other: a menu that is built later must also be set later.
let last: Promise<void> = Promise.resolve();

export function showMacMenu(shown: (p: PageEntry) => boolean, actions: MacMenuActions): void {
  const next = async () => {
    const { Menu } = await import("@tauri-apps/api/menu");
    const menu = await Menu.new({ items: macMenu(shown, actions) });
    const before = await menu.setAsAppMenu();
    // The app keeps the menu it shows; these are only the handles of the page.
    await Promise.all([before?.close(), menu.close()]);
  };
  // Without it the menu of before stays; everything is in the window as well.
  last = last.then(next).catch(() => undefined);
}

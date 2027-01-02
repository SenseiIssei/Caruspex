import { afterEach, expect, test, vi } from "vitest";
import { macMenu } from "./macMenu";
import { pageShown } from "./navGroups";
import { navigate } from "./nav";
import { PAGES } from "./pages";

vi.mock("./nav", async (original) => ({ ...(await original<typeof import("./nav")>()), navigate: vi.fn() }));

type Entry = { text?: string; item?: unknown; items?: Entry[]; accelerator?: string; action?: (id: string) => void };
const actions = { search: vi.fn(), toggleSidebar: vi.fn(), toggleLog: vi.fn() };
const build = (pro: boolean) => macMenu(pageShown(pro, false), actions) as Entry[];
const flat = (entries: Entry[]): Entry[] => entries.flatMap((e) => [e, ...flat(e.items ?? [])]);
const press = (menu: Entry[], key: string) => flat(menu).find((e) => e.accelerator === key)!.action!("");
const dialog = (open: boolean) => vi.stubGlobal("document", { querySelector: () => (open ? {} : null) });

afterEach(() => {
  vi.unstubAllGlobals();
  vi.clearAllMocks();
});

test("every page of the sidebar is in the menu, for beginners only theirs", () => {
  const names = (pro: boolean) => flat(build(pro)[3]!.items!).filter((e) => e.action).map((e) => e.text);
  expect(names(true)).toEqual(PAGES.map((p) => p.label()));
  expect(names(false)).toEqual(PAGES.filter((p) => !p.pro).map((p) => p.label()));
});

test("no shortcut is taken twice", () => {
  const keys = flat(build(true)).flatMap((e) => e.accelerator ?? []);
  expect(new Set(keys).size).toBe(keys.length);
});

test("an entry acts, but not behind a dialog", () => {
  dialog(true);
  press(build(true), "Cmd+,");
  press(build(true), "Cmd+K");
  expect(navigate).not.toHaveBeenCalled();
  expect(actions.search).not.toHaveBeenCalled();
  dialog(false);
  press(build(true), "Cmd+,");
  press(build(true), "Cmd+K");
  expect(navigate).toHaveBeenCalledWith("settings");
  expect(actions.search).toHaveBeenCalledOnce();
});

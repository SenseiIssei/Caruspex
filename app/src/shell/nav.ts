// Which page is showing, and the report preview on top of it.
import { addBackLayer } from "../lib/back";
import { createStore, emitApp, useStore } from "../lib/store";
import type { PageId } from "./pages";

// usedCarReport: the preview shows the document of the used car check.
export const navStore = createStore<{ page: PageId; reportOpen: boolean; garageReportVin: string; usedCarReport: boolean }>({
  page: "start",
  reportOpen: false,
  garageReportVin: "",
  usedCarReport: false,
});

// The pages besides the first one mount just after the first picture (see
// PageHost in App.tsx); this resolves once all that listen are there.
let pagesDone: () => void = () => undefined;
const pagesReady = new Promise<void>((resolve) => (pagesDone = resolve));

export function markPagesMounted(): void {
  pagesDone();
}

export function pagesMounted(): Promise<void> {
  return pagesReady;
}

// The names of --page that are no page ("health-run") are heard by the page
// they belong to, so for those every page is built first.
let everyPage: (() => void) | undefined;
let everyPageDone: () => void = () => undefined;
const everyPageReady = new Promise<void>((resolve) => (everyPageDone = resolve));

export function onEveryPage(build: () => void): void {
  everyPage = build;
}

export function markEveryPageMounted(): void {
  everyPageDone();
}

export async function openDevPage(name: string): Promise<void> {
  await pagesReady;
  everyPage?.();
  await everyPageReady;
  emitApp("dev:page", name);
}

// The pages going back returns to, oldest first. The start page is home:
// from there nothing is left to go back to.
const TRAIL_LENGTH = 20;
const trail: { page: PageId; forget: () => void }[] = [];

function goBack(): void {
  const last = trail.pop();
  if (!last) return;
  last.forget();
  navStore.set({ page: last.page });
  emitApp("navigated", last.page);
}

function remember(from: PageId, to: PageId): void {
  if (to === "start") {
    for (const step of trail.splice(0)) step.forget();
  } else if (trail[trail.length - 1]?.page === to) {
    trail.pop()!.forget();
  } else {
    trail.push({ page: from, forget: addBackLayer(goBack) });
    // The first step leads home and stays.
    if (trail.length > TRAIL_LENGTH) trail.splice(1, 1)[0]!.forget();
  }
}

export function navigate(page: PageId): void {
  const from = navStore.get().page;
  if (from !== page) {
    remember(from, page);
    navStore.set({ page });
  }
  emitApp("navigated", page);
}

export function useCurrentPage(): PageId {
  return useStore(navStore, (s) => s.page);
}

// The inspection report of the connected car (MainWindow::showReport).
export function openReport(): void {
  navStore.set({ reportOpen: true, garageReportVin: "", usedCarReport: false });
}

// The file of one garage car (GaragePage's report button).
export function openGarageReport(vin: string): void {
  navStore.set({ reportOpen: true, garageReportVin: vin, usedCarReport: false });
}

// The document of the last used car check, for the purchase.
export function openUsedCarReport(): void {
  navStore.set({ reportOpen: true, garageReportVin: "", usedCarReport: true });
}

export function closeReport(): void {
  navStore.set({ reportOpen: false });
}

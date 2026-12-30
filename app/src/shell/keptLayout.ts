// A page left for this long gives its layout back. The browser keeps the boxes
// of a kept page even after its content is gone: for the table of the fault
// code lexicon that was about 40 MB for as long as the program ran.
export const KEEP_LAYOUT_MS = 60_000;

// The effect of a page slot: starts the wait when a kept page is hidden, the
// result ends it when the page is shown again first.
export function dropLayoutLater(active: boolean, kept: boolean, drop: () => void): (() => void) | undefined {
  if (active || !kept) return undefined;
  const timer = setTimeout(drop, KEEP_LAYOUT_MS);
  return () => clearTimeout(timer);
}

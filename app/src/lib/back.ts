// Going back: the back gesture of Android and the back button of a mouse.
// What can be closed (a dialog, the menu, the page on screen) registers here;
// the newest closes first. Tauri's Android activity goes back in the history
// of the WebView and leaves the app when there is none, so every open thing
// holds one entry of it. The entry is made by the tap that opens the thing:
// Chromium skips entries a page adds without one.
import { useEffect, useRef } from "react";

interface Layer {
  close: () => void;
}

const layers: Layer[] = [];
// Entries of the history that belong to us, and steps back we asked for
// ourselves whose popstate is still to come.
let depth = 0;
let own = 0;
let queued = false;

function sync(): void {
  queued = false;
  if (own > 0) return;
  while (depth < layers.length) history.pushState({ depth: ++depth }, "");
  if (depth > layers.length) {
    own++;
    history.go(layers.length - depth);
  }
}

// After the current work, so closing one dialog to open the next moves
// nothing.
function schedule(): void {
  if (queued) return;
  queued = true;
  setTimeout(sync, 0);
}

function onPop(e: PopStateEvent): void {
  depth = Number((e.state as { depth?: number } | null)?.depth ?? 0);
  if (own > 0) own--;
  else {
    const open = layers.slice(depth).reverse();
    for (const layer of open) layer.close();
  }
  // A layer that stayed open gets its entry back.
  schedule();
}

if (typeof window !== "undefined") {
  // A reloaded page keeps its history.
  depth = Number((history.state as { depth?: number } | null)?.depth ?? 0);
  window.addEventListener("popstate", onPop);
}

/** Registers something that going back closes; the result takes it out. */
export function addBackLayer(close: () => void): () => void {
  const layer: Layer = { close };
  layers.push(layer);
  schedule();
  return () => {
    const at = layers.indexOf(layer);
    if (at < 0) return;
    layers.splice(at, 1);
    schedule();
  };
}

/** While `open` is set, going back calls `close`. */
export function useBack(open: boolean, close: () => void): void {
  const ref = useRef(close);
  ref.current = close;
  useEffect(() => (open ? addBackLayer(() => ref.current()) : undefined), [open]);
}

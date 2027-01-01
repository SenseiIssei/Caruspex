// Opening the page search in the main window loads its code the first time
// it is opened, by the title bar button, Ctrl+K or Command+K.
import { isValidElement, Suspense, type ReactElement, type ReactNode } from "react";
import { renderToReadableStream } from "react-dom/server";
import { afterAll, beforeAll, expect, it, vi } from "vitest";

type Effect = () => void | (() => void);
type Props = { children?: ReactNode; onClose?: () => void; onSearch?: () => void };
type El = ReactElement<Props>;

// The tests have no browser window, so this keeps the state of the main
// window itself. What it shows inside is rendered by React as usual.
const hooks = vi.hoisted(() => ({
  active: false,
  index: 0,
  slots: [] as { value: unknown }[],
  effects: [] as Effect[],
}));
const search = vi.hoisted(() => ({ loads: 0 }));

vi.mock("react", async (original) => {
  const real = await original<typeof import("react")>();
  const slot = (make: () => unknown) => {
    const i = hooks.index++;
    if (!hooks.slots[i]) hooks.slots[i] = { value: make() };
    return hooks.slots[i]!;
  };
  return {
    ...real,
    useState: ((initial: unknown) => {
      if (!hooks.active) return real.useState(initial);
      const s = slot(() => (typeof initial === "function" ? (initial as () => unknown)() : initial));
      return [
        s.value,
        (next: unknown) => {
          s.value = typeof next === "function" ? (next as (v: unknown) => unknown)(s.value) : next;
        },
      ];
    }) as typeof real.useState,
    useRef: ((initial: unknown) => (hooks.active ? slot(() => ({ current: initial })).value : real.useRef(initial))) as typeof real.useRef,
    useCallback: <T extends Function,>(fn: T, deps: readonly unknown[]): T => (hooks.active ? fn : real.useCallback(fn, deps)),
    // Rendering to text needs a server snapshot; the app's stores give only
    // the current one, as in the real window.
    useSyncExternalStore: ((subscribe, snapshot, server) =>
      hooks.active ? snapshot() : real.useSyncExternalStore(subscribe, snapshot, server ?? snapshot)) as typeof real.useSyncExternalStore,
    useEffect: ((effect: Effect, deps?: readonly unknown[]) => {
      if (!hooks.active) {
        real.useEffect(effect, deps);
        return;
      }
      hooks.effects.push(effect);
    }) as typeof real.useEffect,
  };
});

vi.mock("./PageSearch", async (original) => {
  search.loads += 1;
  return await original<typeof import("./PageSearch")>();
});

let App: typeof import("./App").App;
let TitleBar: typeof import("./TitleBar").TitleBar;
let modalOpen = false;
let cleanup: void | (() => void);
const listeners = new Set<(e: object) => void>();

function render(): El {
  hooks.active = true;
  hooks.index = 0;
  hooks.effects = [];
  try {
    return App({ startPage: "start" });
  } finally {
    hooks.active = false;
  }
}

function children(node: ReactNode): El[] {
  if (Array.isArray(node)) return node.flatMap(children);
  return isValidElement<Props>(node) ? [node] : [];
}

// The search window sits directly in the main window, inside a Suspense
// boundary while its code loads.
function openedSearch(tree: El): El | undefined {
  for (const child of children(tree.props.children)) {
    const inner = child.type === Suspense ? child.props.children : child;
    if (isValidElement<Props>(inner) && typeof inner.props.onClose === "function") return child;
  }
}

async function html(node: ReactNode): Promise<string> {
  const stream = await renderToReadableStream(node, {
    onError(error) {
      throw error;
    },
  });
  await stream.allReady;
  return await new Response(stream).text();
}

beforeAll(async () => {
  // Load the modules without a window, as the other tests do. Then install
  // the partial window that records the keyboard shortcuts; modules that read
  // a browser window while loading would need a complete one.
  App = (await import("./App")).App;
  TitleBar = (await import("./TitleBar")).TitleBar;
  const win = Object.assign(new EventTarget(), {
    addEventListener: (type: string, fn: (e: object) => void) => {
      if (type === "keydown") listeners.add(fn);
    },
    removeEventListener: (type: string, fn: (e: object) => void) => {
      if (type === "keydown") listeners.delete(fn);
    },
  });
  vi.stubGlobal("window", win);
  vi.stubGlobal("history", { state: null, pushState: () => undefined, go: () => undefined });
  vi.stubGlobal("location", { search: "?demo" });
  vi.stubGlobal("document", {
    body: null,
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
    querySelector: () => (modalOpen ? {} : null),
  });
  render();
  // Only the shortcut of the page search listens for Ctrl+K; the other
  // effects start the connection and the rest of the program.
  const shortcut = hooks.effects.filter((effect) => effect.toString().includes("ctrlKey"));
  expect(shortcut).toHaveLength(1);
  cleanup = shortcut[0]!();
}, 60_000);

afterAll(() => {
  if (cleanup) cleanup();
  vi.unstubAllGlobals();
});

function press(modifiers: object) {
  for (const fn of listeners) fn({ key: "k", ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, preventDefault: () => undefined, ...modifiers });
}

async function shownAndClose(): Promise<void> {
  const node = openedSearch(render());
  expect(node).toBeDefined();
  expect(await html(node!)).toContain('class="page-search"');
  const inner = node!.type === Suspense ? node!.props.children : node;
  if (!isValidElement<Props>(inner) || !inner.props.onClose) throw new Error("the page search cannot be closed");
  inner.props.onClose();
  expect(openedSearch(render())).toBeUndefined();
}

it("loads the page search only when it is opened, and shows it again after closing", async () => {
  const first = render();
  expect(openedSearch(first)).toBeUndefined();
  expect(search.loads).toBe(0);

  // Another dialog waits for an answer: the shortcut leaves it alone.
  modalOpen = true;
  press({ ctrlKey: true });
  expect(openedSearch(render())).toBeUndefined();
  expect(search.loads).toBe(0);
  modalOpen = false;

  press({ ctrlKey: true });
  expect(search.loads).toBe(0);
  await shownAndClose();
  expect(search.loads).toBe(1);

  press({ metaKey: true });
  await shownAndClose();

  const bar = children(render().props.children).find((child) => child.type === TitleBar);
  expect(bar?.props.onSearch).toBeDefined();
  bar!.props.onSearch!();
  await shownAndClose();
  expect(search.loads).toBe(1);
});

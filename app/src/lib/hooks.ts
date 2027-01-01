// Hooks for pages: backend events, the visible state of the page, timers.
import { createContext, useContext, useEffect, useRef } from "react";
import { on, type EventName, type Events } from "../api";
import { onApp } from "./store";

// Subscribes to a backend event for the life of the component. The handler
// may change between renders; the newest one is always called.
export function useBackendEvent<E extends EventName>(event: E, handler: (payload: Events[E]) => void): void {
  const ref = useRef(handler);
  ref.current = handler;
  useEffect(() => on(event, (payload) => ref.current(payload)), [event]);
}

// Another car may be on the line: the user connected, it was not a lost link
// that came back by itself. What a page still shows belongs to the car before.
export function useNewConnection(forget: () => void): void {
  useBackendEvent("connected", ({ again }) => {
    if (!again) forget();
  });
  useCarSwitch(forget);
}

// The interface selects another car, and the worker later confirms that it
// left the previous one. Both clear what the pages show of the previous car.
export function useCarSwitch(forget: () => void): void {
  useBackendEvent("car_switched", () => forget());
  useAppEvent("car:left", () => forget());
}

// Same for the events pages send each other (see lib/store.ts).
export function useAppEvent<T>(name: string, handler: (payload: T) => void): void {
  const ref = useRef(handler);
  ref.current = handler;
  useEffect(() => onApp<T>(name, (payload) => ref.current(payload)), [name]);
}

// Every page stays mounted, like the widgets of the Qt stack, so it keeps
// listening while hidden. This tells it whether it is the one on screen, for
// work that only matters while visible (animations, charts).
export const PageActiveContext = createContext(true);

export function usePageActive(): boolean {
  return useContext(PageActiveContext);
}

// setInterval that follows the newest callback; null pauses it.
export function useInterval(callback: () => void, ms: number | null): void {
  const ref = useRef(callback);
  ref.current = callback;
  useEffect(() => {
    if (ms === null) return;
    const id = setInterval(() => ref.current(), ms);
    return () => clearInterval(id);
  }, [ms]);
}

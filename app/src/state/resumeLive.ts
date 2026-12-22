// Live values after a lost Bluetooth or Wi-Fi connection that came back by
// itself: the page that measured goes on with the same choice. Only one page
// can, the backend has one live loop, so this knows whose values ran last.
import { useEffect, useRef } from "react";

let owner = "";
let waiting = "";

// From the events of the connection (state/session.ts), before any page
// has rendered the change.
export function linkClosed(lost: boolean): void {
  waiting = lost ? owner : "";
}

export function linkOpened(again: boolean): void {
  if (!again) waiting = "";
}

export function claimLive(key: string): () => void {
  owner = key;
  return () => {
    if (owner === key) owner = "";
  };
}

export function takeResume(key: string): boolean {
  if (!waiting || waiting !== key) return false;
  waiting = "";
  return true;
}

// `running`: the page has its live values on. Without `resume` it only says
// that the values are its own, and nothing starts by itself.
export function useResumeLive(key: string, running: boolean, connected: boolean, resume?: () => void): void {
  const ref = useRef(resume);
  ref.current = resume;
  useEffect(() => (running ? claimLive(key) : undefined), [key, running]);
  useEffect(() => {
    if (connected && takeResume(key)) ref.current?.();
  }, [key, connected]);
}

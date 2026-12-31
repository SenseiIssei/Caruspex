// What a connection over a KKL cable can do and what it cannot: the note on the
// pages that need something this cable does not deliver, and the window behind
// it and behind the capsule in the title bar.
import { Suspense, lazy, useState, type ReactNode } from "react";
import { kkl, notOverKkl, useOverKkl } from "../state/kLine";
import { Button, EmptyState, Note } from "./ui";

// Loaded when it is opened: the start does not need it.
const Dialog = lazy(() => import("./KklAbilitiesDialog"));

export function KklAbilities({ onClose }: { onClose: () => void }) {
  return (
    <Suspense fallback={null}>
      <Dialog onClose={onClose} />
    </Suspense>
  );
}

// Nothing over any other connection.
export function KklNote({ children }: { children: ReactNode }) {
  const overKkl = useOverKkl();
  const [open, setOpen] = useState(false);
  if (!overKkl) return null;
  return (
    <>
      <Note icon="cable">
        {children}{" "}
        <Button variant="ghost" small onClick={() => setOpen(true)}>
          {kkl("Was diese Verbindung kann")}
        </Button>
      </Note>
      {open ? <KklAbilities onClose={() => setOpen(false)} /> : null}
    </>
  );
}

// In place of a page that lives from such data alone.
export function KklCannot({ text }: { text: string }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <EmptyState card icon="cable" title={notOverKkl()} text={text}>
        <Button onClick={() => setOpen(true)}>{kkl("Was diese Verbindung kann")}</Button>
      </EmptyState>
      {open ? <KklAbilities onClose={() => setOpen(false)} /> : null}
    </>
  );
}

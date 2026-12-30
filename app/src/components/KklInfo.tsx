// What a connection over a KKL cable can do and what it cannot: the window
// behind the capsule in the title bar, and the note on the pages that need
// something this cable does not deliver.
import { useState, type ReactNode } from "react";
import { t } from "../i18n";
import { navigate } from "../shell/nav";
import { kkl, noClearingNote, notOverKkl, useOverKkl } from "../state/kLine";
import { Icon } from "./Icon";
import { Modal } from "./Modal";
import { Button, EmptyState, Note } from "./ui";

function Row({ can, text }: { can: boolean; text: string }) {
  return (
    <div className="row top">
      <Icon name={can ? "check-circle" : "x-circle"} size={18} style={{ color: can ? "var(--good)" : "var(--text-muted)", flex: "none", marginTop: 1 }} />
      <div className="grow">{text}</div>
    </div>
  );
}

export function KklAbilities({ onClose }: { onClose: () => void }) {
  return (
    <Modal
      title={kkl("Was diese Verbindung kann")}
      icon="cable"
      small
      onClose={onClose}
      footer={
        <>
          <Button
            icon="plug"
            onClick={() => {
              onClose();
              navigate("connect");
            }}
          >
            {t("caruspex::TitleBar", "Verbindung öffnen")}
          </Button>
          <Button variant="primary" onClick={onClose}>
            {t("caruspex::TitleBar", "Schließen")}
          </Button>
        </>
      }
    >
      <div className="col">
        <Row can text={kkl("Messwerte und Fehler des Motors")} />
        <Row can text={kkl("Airbag, ABS, Klima und weitere Steuergeräte, eines nach dem anderen")} />
        <Row can={false} text={kkl("Abgastests, Umgebungsdaten beim Fehler und Bauteilüberwachung")} />
        <Row can={false} text={kkl("Fahrgestellnummer und Kilometerstand")} />
        <Row can={false} text={kkl("Spannung direkt an der Buchse, sie kommt vom Motorsteuergerät")} />
        <div className="hint wrap">
          {kkl("Das Kabel spricht immer nur mit einem Steuergerät. Fragt Caruspex ein anderes, pausieren die Werte des Motors und laufen danach weiter.")}
        </div>
        <div className="hint wrap">{noClearingNote()}</div>
      </div>
    </Modal>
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

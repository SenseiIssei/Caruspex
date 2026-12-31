// The window that says what a connection over a KKL cable can and cannot do.
import { t } from "../i18n";
import { navigate } from "../shell/nav";
import { kkl, noClearingNote } from "../state/kLine";
import { Icon } from "./Icon";
import { Modal } from "./Modal";
import { Button } from "./ui";

function Row({ can, text }: { can: boolean; text: string }) {
  return (
    <div className="row top">
      <Icon name={can ? "check-circle" : "x-circle"} size={18} style={{ color: can ? "var(--good)" : "var(--text-muted)", flex: "none", marginTop: 1 }} />
      <div className="grow">{text}</div>
    </div>
  );
}

export default function KklAbilities({ onClose }: { onClose: () => void }) {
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

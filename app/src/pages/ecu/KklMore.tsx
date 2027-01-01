// What the cable can do with one control unit beyond its measuring blocks. It
// is done on the pages made for it, with their own questions and limits; here
// are only the ways there, with the unit chosen.
import type { UdsEcuRow } from "../../api";
import { Button } from "../../components/ui";
import { t } from "../../i18n";
import { emitApp } from "../../lib/store";
import { navigate } from "../../shell/nav";
import { kkl } from "../../state/kLine";

const MW = "caruspex::MainWindow";

// The only unit that has a basic setting here: the throttle body.
const ENGINE = 0x01;

export default function KklMore({ unit }: { unit: UdsEcuRow }) {
  return (
    <div className="col">
      <div className="ws-bar">
        {unit.request === ENGINE ? (
          <Button icon="throttle" onClick={() => navigate("throttle")}>
            {t(MW, "Drosselklappe")}
          </Button>
        ) : null}
        <Button
          icon="sliders"
          onClick={() => {
            emitApp("kkl:unit", unit.request);
            navigate("kkl");
          }}
        >
          {t(MW, "Anpassung und Stellglieder")}
        </Button>
      </div>
      <div className="hint wrap">
        {unit.request === ENGINE
          ? kkl("Grundeinstellung der Drosselklappe, Anpassungskanäle und Stellgliedtest haben eigene Seiten. Bevor sich am Auto etwas bewegt, fragt Caruspex dort nach.")
          : kkl("Anpassungskanäle und Stellgliedtest haben eine eigene Seite, dieses Steuergerät ist dort schon gewählt. Bevor sich am Auto etwas bewegt, fragt Caruspex dort nach.")}
      </div>
    </div>
  );
}

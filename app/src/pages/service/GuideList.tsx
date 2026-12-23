// The instructions for the recognised car, and a search for every other one.
import { useDeferredValue, useMemo, useState } from "react";
import { call } from "../../api";
import { Icon } from "../../components/Icon";
import { Button, Card, Chip, EmptyState, Note, Pill, TextInput } from "../../components/ui";
import { translator } from "../../i18n";
import { navigate } from "../../shell/nav";
import { useSession } from "../../state/session";
import { GUIDES, WORKSHOP_ONLY, type CarOfSource, type MenuGuide, type WorkshopOnly } from "./guides";
import { marketText, nameText, noteText, resetsText, stepText } from "./labels";
import { forCar, searchEntries, yearsText, type Fit } from "./match";

const tr = translator("caruspex::ServicePage");

const BRANDS = [...new Set([...GUIDES, ...WORKSHOP_ONLY].map((g) => g.brand))].sort((a, b) => a.localeCompare(b));

// More than this is not an answer but a list to scroll through.
const MOST = 24;

// Kept left to right inside Arabic text, which would turn "2008-2009" around.
const leftToRight = (text: string) => `\u2066${text}\u2069`;

const carName = (e: CarOfSource) => `${e.brand} ${e.model} (${e.generation})`;

function Sources({ entry }: { entry: CarOfSource }) {
  return (
    <div className="service-sources">
      <span className="hint">
        {entry.years.length > 0 ? tr("Baujahre in der Quelle: %1", leftToRight(yearsText(entry.years))) : tr("Die Quelle nennt kein Baujahr.")}
      </span>
      {entry.sources.map((url, i) => (
        <Button key={url} small variant="ghost" icon="file" title={new URL(url).hostname} onClick={() => void call("open_url", { url })}>
          {entry.sources.length > 1 ? `${tr("Quelle")} ${i + 1}` : tr("Quelle")}
        </Button>
      ))}
    </div>
  );
}

function Hints({ lines }: { lines: readonly string[] }) {
  if (lines.length === 0) return null;
  return (
    <ul className="service-hints">
      {lines.map((line) => (
        <li key={line}>{line}</li>
      ))}
    </ul>
  );
}

function GuideCard({ guide, fit }: { guide: MenuGuide; fit?: Fit }) {
  const { way, market } = guide;
  const hints = (way.notes ?? []).map(noteText);
  if (fit === "near" && guide.years.length > 0) hints.unshift(tr("Die Quelle beschreibt ein anderes Baujahr dieses Autos. Bei deinem kann es anders sein."));
  if (market !== "europe" && market !== "world") {
    hints.push(tr("Die Quelle gilt für diesen Markt: %1. Autos aus anderen Ländern können andere Tasten haben.", marketText(market)));
  }
  return (
    <Card className="service-guide fade-in">
      <div className="service-guide-head">
        <h3 className="service-guide-name selectable">{carName(guide)}</h3>
        <Pill tone="var(--accent)">{resetsText(way.resets)}</Pill>
        <Pill tone="var(--text-muted)">{marketText(market)}</Pill>
      </div>
      {way.look ? <div className="service-look">{nameText(way.look)}</div> : null}
      <ol className="service-steps selectable">
        {way.steps.map((step, i) => (
          <li key={i}>{stepText(step)}</li>
        ))}
      </ol>
      <Hints lines={hints} />
      <Sources entry={guide} />
    </Card>
  );
}

function WorkshopCard({ entry, fit }: { entry: WorkshopOnly; fit?: Fit }) {
  return (
    <Card className="service-guide fade-in">
      <div className="service-guide-head">
        <h3 className="service-guide-name selectable">{carName(entry)}</h3>
        <Pill tone="var(--warn)">{tr("Werkstatt")}</Pill>
      </div>
      <p className="service-only">
        {entry.advisedAgainst
          ? tr("Der Hersteller rät davon ab, die Anzeige selbst zurückzustellen, weil danach falsche Intervalle drohen.")
          : tr("Laut Hersteller stellt hier die Werkstatt die Anzeige zurück. Einen Weg für Besitzer nennt er nicht.")}
      </p>
      <Hints lines={fit === "near" ? [tr("Die Quelle beschreibt ein anderes Baujahr dieses Autos. Bei deinem kann es anders sein.")] : []} />
      <Sources entry={entry} />
    </Card>
  );
}

function ForThisCar() {
  const identity = useSession((s) => s.identity);
  const connected = useSession((s) => s.connected);
  const generation = identity?.generation;
  const found = useMemo(() => {
    if (!generation) return null;
    const car = { brand: generation.brand, model: generation.model, generation: generation.generation, year: identity?.year ?? 0 };
    return forCar(GUIDES, WORKSHOP_ONLY, car);
  }, [generation, identity?.year]);

  if (!identity || !found) {
    return (
      <EmptyState
        card
        icon="car"
        title={tr("Welches Auto ist es?")}
        text={
          connected
            ? tr("Das Auto ist verbunden, aber sein Modell ist nicht bekannt. Such unten nach Marke und Modell.")
            : tr("Verbinde dich mit dem Auto oder such unten nach Marke und Modell.")
        }
      >
        {connected ? null : (
          <Button icon="plug" onClick={() => navigate("connect")}>
            {tr("Verbinden")}
          </Button>
        )}
      </EmptyState>
    );
  }
  return (
    <section className="service-section">
      <h2 className="section-title">{tr("Für dein Auto: %1", identity.title)}</h2>
      {found.guides.length + found.only.length === 0 ? (
        <EmptyState
          card
          icon="book"
          title={tr("Noch keine Anleitung für dieses Auto")}
          text={tr("Es fehlt eine freie Quelle, die alle Schritte zeigt. Schau in der Betriebsanleitung unter Service oder Ölwechsel nach.")}
        />
      ) : (
        <div className="service-list">
          {found.guides.map(({ entry, fit }, i) => (
            <GuideCard key={i} guide={entry} fit={fit} />
          ))}
          {found.only.map(({ entry, fit }, i) => (
            <WorkshopCard key={i} entry={entry} fit={fit} />
          ))}
        </div>
      )}
    </section>
  );
}

function OtherCars() {
  const [query, setQuery] = useState("");
  const text = useDeferredValue(query);
  const guides = useMemo(() => searchEntries(GUIDES, text), [text]);
  const only = useMemo(() => searchEntries(WORKSHOP_ONLY, text), [text]);
  const total = guides.length + only.length;
  return (
    <section className="service-section">
      <h2 className="section-title">{tr("Andere Autos")}</h2>
      <div className="service-search">
        <Icon name="search" size={16} className="muted" />
        <TextInput
          className="grow"
          value={query}
          onChange={setQuery}
          placeholder={tr("Marke, Modell oder Baujahr ...")}
          aria-label={tr("Marke, Modell oder Baujahr ...")}
        />
      </div>
      <div className="service-brands">
        {BRANDS.map((brand) => (
          <Chip key={brand} on={query.trim() === brand} onClick={() => setQuery(query.trim() === brand ? "" : brand)}>
            {brand}
          </Chip>
        ))}
      </div>
      {text.trim() === "" ? null : total === 0 ? (
        <EmptyState card icon="search" title={tr("Nichts gefunden")} text={tr("Eine Anleitung steht hier nur, wenn eine freie Quelle alle Schritte zeigt.")} />
      ) : (
        <>
          <div className="service-list">
            {guides.slice(0, MOST).map((guide, i) => (
              <GuideCard key={i} guide={guide} />
            ))}
            {only.slice(0, Math.max(0, MOST - guides.length)).map((entry, i) => (
              <WorkshopCard key={i} entry={entry} />
            ))}
          </div>
          {total > MOST ? <div className="hint">{tr("Das sind die ersten %1 von %2. Modell oder Baujahr dazu schreiben zeigt weniger.", MOST, total)}</div> : null}
        </>
      )}
    </section>
  );
}

export default function GuideList() {
  return (
    <>
      <ForThisCar />
      <OtherCars />
      <Note icon="info" title={tr("Woher das kommt")}>
        {tr(
          "Aus Betriebsanleitungen und Serviceblättern der Hersteller, in eigenen Worten. Niemand vom Caruspex-Projekt hat die Schritte am Auto geprüft. Tasten und Menüs heißen hier wie in der englischen Quelle, im Auto stehen sie in deiner Sprache.",
        )}
      </Note>
      <div className="service-garage">
        <span className="subtle grow">{tr("Service erledigt? In der Garage eingetragen, erinnert dich auch Caruspex an den nächsten.")}</span>
        <Button icon="garage" onClick={() => navigate("garage")}>
          {tr("Zur Garage")}
        </Button>
      </div>
    </>
  );
}

// The first-start assistant: which adapter, where the socket is in this
// car, ignition on, connect. Opens by itself on the first start of a new
// install, can be skipped at every step, and comes back from the settings
// and the connect page.
import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { call, type VehicleGenerationInfo } from "../api";
import { Icon } from "../components/Icon";
import { Modal } from "../components/Modal";
import { AdapterArt, IgnitionArt, MotoSketch, SocketCloseup, SocketSketch, inDriverFootwell, type AdapterKind } from "../components/SetupArt";
import { Button, Note, cx, useTypedNumber } from "../components/ui";
import { t, translator } from "../i18n";
import { ACCESS } from "../lib/access";
import { isIos, isMobileApp } from "../lib/platform";
import { emitApp, useStore } from "../lib/store";
import { ObdlinkMxNote } from "../pages/connect/parts";
import { startYear } from "../pages/connect/shared";
import { setProMode } from "../state/session";
import { closeSetup, setupStore } from "../state/setup";
import { navigate } from "./nav";
import "./SetupAssistant.css";

const tu = translator("caruspex::Usability");
const tb = translator("caruspex::BmwPage");
const tf = translator("caruspex::FindAdapters");

// What ConnectPage does with the result (app event "connect:setup").
export interface SetupChoice {
  mode: "cable" | "ble" | "wifi" | "enet" | "kkl" | "demo";
  generation: VehicleGenerationInfo | null;
  year: number;
  connect: boolean;
  // Nobody knows the adapter: list all there are instead of connecting.
  search?: boolean;
}

// What the first step offers. On a computer also "I don't know", as the
// first one: the wrong guess ended in an error before the first contact.
type Kind = AdapterKind | "unknown";

const ALL_KINDS: { kind: Kind; title: () => string; text: () => string }[] = [
  {
    kind: "unknown",
    title: () => tu("Ich weiß es nicht"),
    text: () => tu("Caruspex sucht nach USB- und Bluetooth-Adaptern und zeigt, was da ist."),
  },
  {
    kind: "usb",
    title: () => tu("ELM327 mit USB-Kabel"),
    text: () => tu("Stecker mit Kabel zum USB-Anschluss. Am zuverlässigsten."),
  },
  {
    kind: "bluetooth",
    title: () => tu("ELM327 mit Bluetooth"),
    text: () => tu("Kleiner Stecker ohne Kabel, oft mit Knopf oder Lämpchen."),
  },
  {
    kind: "wifi",
    title: () => tu("ELM327 mit WLAN"),
    text: () => tu("Kleiner Stecker, der ein eigenes WLAN öffnet."),
  },
  {
    kind: "enet",
    title: () => tu("ENET-Kabel"),
    text: () => tu("OBD-Stecker auf Netzwerkkabel, für BMW und Mini ab etwa 2008."),
  },
  {
    kind: "kkl",
    title: () => tu("KKL-Kabel"),
    text: () => tu("USB-Kabel ohne ELM327, für ältere VW, Audi, Seat und Skoda."),
  },
  {
    kind: "kdcan",
    title: () => tb("K+DCAN-Kabel"),
    text: () => tb("USB-Kabel mit Schalter, für BMW der E-Reihe bis 2007 auf K-Line gestellt."),
  },
];

// The cable that talks to the control units directly, on its own page.
// K+DCAN works on no phone (noKLineCable).
const OWN_PAGE: Partial<Record<Kind, "bmw">> = { kdcan: "bmw" };

// iOS gives apps no cable adapters. A phone starts with Bluetooth, which most
// adapters for phones have, and looks for it itself.
const KINDS = isIos
  ? ALL_KINDS.filter((k) => k.kind === "bluetooth" || k.kind === "wifi")
  : ALL_KINDS.filter((k) => !isMobileApp || (k.kind !== "unknown" && k.kind !== "kdcan"));
// Cables for a few makes. Whoever has one knows its name; to everybody else
// they are three more words to puzzle over.
const SPECIAL: readonly Kind[] = ["enet", "kkl", "kdcan"];
const FIRST_KIND: Kind = isMobileApp ? "bluetooth" : "unknown";

const MODE_OF: Record<Kind, SetupChoice["mode"]> = {
  unknown: "cable",
  usb: "cable",
  bluetooth: "ble",
  wifi: "wifi",
  enet: "enet",
  kkl: "kkl",
  kdcan: "cable",
};

function currentYear(): number {
  return new Date().getFullYear();
}

function KindArt({ kind }: { kind: Kind }) {
  return kind === "unknown" ? <Icon name="search" size={30} className="setup-unknown-art" /> : <AdapterArt kind={kind} />;
}

export function SetupAssistant() {
  const open = useStore(setupStore, (s) => s.open);
  if (!open) return null;
  return <SetupDialog />;
}

function SetupDialog() {
  const [step, setStep] = useState(0);
  const [kind, setKind] = useState<Kind>(FIRST_KIND);
  const [allKinds, setAllKinds] = useState(false);
  const kinds = allKinds ? KINDS : KINDS.filter((k) => !SPECIAL.includes(k.kind));
  // The car: search, the chosen generation and year, what the catalog says.
  const [query, setQuery] = useState("");
  const [found, setFound] = useState<VehicleGenerationInfo[]>([]);
  const [generation, setGeneration] = useState<VehicleGenerationInfo | null>(null);
  const [year, setYear] = useState(0);
  const lastYear = generation && generation.yearTo > 0 ? generation.yearTo : currentYear();
  const typedYear = useTypedNumber(year, setYear, generation?.yearFrom, lastYear);
  const [location, setLocation] = useState(0);
  const [locationText, setLocationText] = useState("");
  // The exact spot (data/obd_sockets.csv), whether a cover hides it, and
  // whether the vehicle is a motorcycle (plug under the seat).
  const [spot, setSpot] = useState({ spot: 0, cover: false, motorcycle: false });
  const seq = useRef(0);
  const steps = [tu("Adapter"), tu("Buchse"), tu("Zündung"), tu("Verbinden")];

  // --page setup-socket: the second step with a car chosen.
  useEffect(() => {
    const wanted = setupStore.get().preset;
    if (!wanted) return;
    setStep(wanted.step);
    if (wanted.query) search(wanted.query, true);
    // Runs once, for the preset the dialog opened with.
  }, []);

  const search = (text: string, pickFirst = false) => {
    setQuery(text);
    const q = text.trim();
    const mine = ++seq.current;
    if (q.length < 2) {
      setFound([]);
      return;
    }
    call("catalog_search", { query: q, limit: 6 })
      .then((list) => {
        if (mine !== seq.current) return;
        setFound(list ?? []);
        if (pickFirst && list && list[0]) pick(list[0]);
      })
      .catch(() => undefined);
  };

  const pick = (g: VehicleGenerationInfo) => {
    const last = g.yearTo > 0 ? g.yearTo : currentYear();
    setGeneration(g);
    setYear(startYear(g, Math.round((g.yearFrom + last) / 2)));
    setFound([]);
    setQuery(g.displayName);
  };

  // The spot of the socket follows the car and the year.
  useEffect(() => {
    if (!generation) {
      setLocation(0);
      setSpot({ spot: 0, cover: false, motorcycle: false });
      setLocationText(
        tu("Meist unter dem Armaturenbrett auf der Fahrerseite, manchmal hinter einer Abdeckung oder in der Mittelkonsole."),
      );
      return;
    }
    let cancelled = false;
    call("catalog_diagnosis", { generationId: generation.id, year })
      .then((info) => {
        if (cancelled || !info) return;
        setLocation(info.location ?? 0);
        setLocationText(info.locationText);
        setSpot({ spot: info.spot ?? 0, cover: info.spotCover ?? false, motorcycle: info.motorcycle ?? false });
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [generation, year]);

  const finish = (choice: Partial<SetupChoice>) => {
    closeSetup();
    const own = OWN_PAGE[kind];
    if (own && choice.mode !== "demo") {
      // K+DCAN talks to the control units directly, on its own page.
      setProMode(true);
      navigate(own);
      return;
    }
    const full: SetupChoice = { mode: MODE_OF[kind], generation, year, connect: false, search: kind === "unknown", ...choice };
    navigate("connect");
    emitApp("connect:setup", full);
  };

  const onKindKey = (e: KeyboardEvent<HTMLDivElement>) => {
    const keys = ["ArrowRight", "ArrowDown", "ArrowLeft", "ArrowUp"];
    if (!keys.includes(e.key)) return;
    e.preventDefault();
    const at = kinds.findIndex((k) => k.kind === kind);
    const next = (at + (e.key === "ArrowRight" || e.key === "ArrowDown" ? 1 : -1) + kinds.length) % kinds.length;
    setKind(kinds[next]!.kind);
    e.currentTarget.querySelectorAll<HTMLButtonElement>("[role=radio]")[next]?.focus();
  };

  const chosenKind = KINDS.find((k) => k.kind === kind)!;
  const last = steps.length - 1;
  // On the first step too: whoever has no adapter yet need not go through
  // the socket and the ignition to get to it.
  const demo = (
    <Button variant="ghost" icon="sparkles" className="setup-demo" onClick={() => finish({ mode: "demo", connect: true, search: false })}>
      {tu("Lieber erst mit dem Demo-Auto ausprobieren")}
    </Button>
  );

  return (
    <Modal
      title={tu("Einrichtung")}
      icon="sparkles"
      onClose={closeSetup}
      footer={
        <>
          <Button variant="ghost" onClick={closeSetup}>
            {tu("Überspringen")}
          </Button>
          <span className="spacer" />
          {step > 0 ? (
            <Button icon="chevron-left" onClick={() => setStep((s) => s - 1)}>
              {t(ACCESS, "Zurück")}
            </Button>
          ) : null}
          {step < last ? (
            <Button variant="primary" onClick={() => setStep((s) => s + 1)}>
              {t(ACCESS, "Weiter")}
            </Button>
          ) : (
            <Button variant="primary" icon={kind === "unknown" ? "search" : OWN_PAGE[kind] ? "cable" : "plug"} onClick={() => finish({ connect: kind !== "unknown" })}>
              {kind === "unknown" ? tf("Adapter suchen") : kind === "kdcan" ? tb("Zur BMW-Seite") : tu("Jetzt verbinden")}
            </Button>
          )}
        </>
      }
    >
      <ol className="setup-steps" aria-label={tu("Schritte")}>
        {steps.map((name, i) => (
          <li key={name} className={cx("setup-step", i === step && "on", i < step && "done")} aria-current={i === step ? "step" : undefined}>
            <span className="setup-step-dot">{i < step ? <Icon name="check" size={13} /> : i + 1}</span>
            <span className="setup-step-name">{name}</span>
          </li>
        ))}
      </ol>

      <div className="setup-page fade-in" key={step}>
        {step === 0 ? (
          <>
            <h3 className="setup-title">{tu("Welchen Adapter hast du?")}</h3>
            <div className={cx("setup-kinds", kinds.length < KINDS.length && "few")} role="radiogroup" aria-label={tu("Welchen Adapter hast du?")} onKeyDown={onKindKey}>
              {kinds.map((k) => (
                <button
                  key={k.kind}
                  type="button"
                  role="radio"
                  aria-checked={k.kind === kind}
                  tabIndex={k.kind === kind ? 0 : -1}
                  className={cx("setup-kind", k.kind === "unknown" && "unknown", k.kind === kind && "on")}
                  onClick={() => setKind(k.kind)}
                >
                  <KindArt kind={k.kind} />
                  <span className="setup-kind-title">{k.title()}</span>
                  <span className="setup-kind-text">{k.text()}</span>
                </button>
              ))}
            </div>
            <div className="hint">
              {tu("Unsicher? Auf dem Stecker steht meist ELM327 oder OBD-II. Hat er kein Kabel, ist es Bluetooth oder WLAN.")}
            </div>
            {isIos ? <ObdlinkMxNote /> : null}
            {kinds.length < KINDS.length ? (
              <Button variant="ghost" icon="cable" className="setup-demo" onClick={() => setAllKinds(true)}>
                {tu("Besondere Kabel für BMW, Mini und ältere VW")}
              </Button>
            ) : null}
            {demo}
          </>
        ) : null}

        {step === 1 ? (
          <div className="setup-socket">
            <div className="setup-socket-text">
              <h3 className="setup-title">{tu("Wo ist die Buchse?")}</h3>
              <div className="subtle">{tu("Such dein Auto, dann zeigt die Skizze die Stelle. Ohne Auswahl siehst du die üblichen Stellen.")}</div>
              <div className="setup-search">
                <input
                  className="input"
                  value={query}
                  onChange={(e) => search(e.target.value)}
                  placeholder={tu("Zum Beispiel Golf 4, A2, E46 ...")}
                  aria-label={tu("Auto suchen")}
                />
                {found.length > 0 ? (
                  <ul className="setup-found" aria-label={tu("Auto suchen")}>
                    {found.map((g) => (
                      <li key={g.id}>
                        <button type="button" onClick={() => pick(g)}>
                          <span>{g.displayName}</span>
                          <span className="faint">{g.askedName}</span>
                        </button>
                      </li>
                    ))}
                  </ul>
                ) : null}
              </div>
              {generation ? (
                <label className="setup-year">
                  <span className="faint">{tu("Baujahr")}</span>
                  <input
                    type="number"
                    className="input num"
                    min={generation.yearFrom}
                    max={lastYear}
                    {...typedYear}
                  />
                </label>
              ) : null}
              <Note icon="map-pin" tone="var(--accent)" title={generation ? generation.displayName : tu("Die üblichen Stellen")}>
                {locationText}
              </Note>
            </div>
            {spot.motorcycle ? (
              <MotoSketch label={locationText} />
            ) : (
              <div className="setup-sketches">
                <SocketSketch location={location} spot={spot.spot} label={locationText} />
                <SocketCloseup spot={spot.spot} cover={spot.cover} label={locationText} />
                {inDriverFootwell(location, spot.spot) ? (
                  <div className="hint">{tu("Gezeichnet ist ein Auto mit dem Lenkrad links. Sitzt es rechts, ist der Fußraum auf der rechten Seite gemeint.")}</div>
                ) : null}
              </div>
            )}
          </div>
        ) : null}

        {step === 2 ? (
          <div className="setup-ignition">
            <IgnitionArt />
            <div>
              <h3 className="setup-title">{tu("Adapter einstecken, Zündung an")}</h3>
              <ul className="setup-list">
                <li>{tu("Den Adapter fest in die Buchse stecken, bis er nicht mehr wackelt.")}</li>
                <li>{tu("Zündung einschalten, bis die Lampen im Kombiinstrument leuchten. Bei einem Startknopf: drücken, ohne auf die Bremse zu treten.")}</li>
                <li>{tu("Den Motor nicht starten. Für Live-Werte darf er laufen, aber nur im Freien.")}</li>
                <li>{tu("Caruspex nie während der Fahrt bedienen. Die Nutzung geschieht auf eigene Gefahr, mehr dazu in den Einstellungen.")}</li>
              </ul>
            </div>
          </div>
        ) : null}

        {step === 3 ? (
          <div className="setup-done">
            <h3 className="setup-title">{tu("Bereit zum Verbinden")}</h3>
            <div className="setup-summary">
              <KindArt kind={kind} />
              <div>
                <div className="strong">{kind === "unknown" ? tf("Adapter suchen") : chosenKind.title()}</div>
                <div className="subtle">{generation ? `${generation.displayName}, ${year}` : tu("Auto wird beim Verbinden erkannt")}</div>
              </div>
            </div>
            {kind === "kkl" ? (
              <Note icon="info" tone="var(--info)">
                {tu("Caruspex liest damit die Messwerte und Fehler des Motors auf allen Seiten, nur lesend. Abgastests (Readiness) und Freeze Frames liefert dieses Kabel nicht. Die anderen Steuergeräte wie ABS und Airbag stehen im Profimodus auf der Seite Alle Steuergeräte.")}
              </Note>
            ) : kind === "kdcan" ? (
              <Note icon="info" tone="var(--info)">
                {tb(
                  "Den Schalter am Kabel auf K-Line stellen. Das Kabel spricht dann auf der Seite BMW über K-Line direkt mit den Steuergeräten; sie kommt mit dem Profimodus, der wird dafür eingeschaltet. BMW ab 03/2007 und die F- und G-Reihe gehen stattdessen über D-CAN oder ENET.",
                )}
              </Note>
            ) : (
              <div className="subtle">
                {kind === "unknown"
                  ? tu("Caruspex sucht nach USB- und Bluetooth-Adaptern. Ist genau einer da, verbindet es sich gleich. Sonst wählst du ihn aus der Liste.")
                  : tu("Caruspex sucht den Adapter und findet selbst heraus, welches Protokoll das Auto spricht. Beim ersten Mal dauert das ein paar Sekunden.")}
              </div>
            )}
            {demo}
          </div>
        ) : null}
      </div>
    </Modal>
  );
}

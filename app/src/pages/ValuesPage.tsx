// Every value the connected car delivers, as name, number and unit, without
// picking any first. Only the ones on screen are read. One the car does not
// deliver leaves the page and is not asked again: on an old, slow line every
// question in vain takes time from the others.
import { useCallback, useEffect, useMemo, useState } from "react";
import { call } from "../api";
import { Button, EmptyState, Page, PageHeader, cx } from "../components/ui";
import { t, translator } from "../i18n";
import { useBack } from "../lib/back";
import { fillScreen } from "../lib/fullScreen";
import { useBackendEvent, usePageActive } from "../lib/hooks";
import { useInView } from "../lib/inView";
import { useStore } from "../lib/store";
import { navigate } from "../shell/nav";
import { allValues, askFor, isBlank, sectionsOf, withoutEmptyParts, withoutForeign } from "../state/allValues";
import type { BoardTile } from "../state/boards";
import { useReading } from "../state/liveRun";
import { useLive } from "../state/liveView";
import { isDerivedKey } from "../state/derivedValues";
import { live, useSession } from "../state/session";
import { Tile, type Histories } from "./board/Tile";
import { useBoardValues, type BoardValue } from "./board/values";
import "./BoardPage.css";

const tr = translator("caruspex::ValuesPage");
const tb = translator("caruspex::BoardPage");

// Numbers only, so nothing is ever kept in it.
const NO_LINES: Histories = new Map();
const NONE: ReadonlySet<number> = new Set();
// How long a value on screen may stay empty before it leaves.
const BLANK_MS = 8000;
const NO_GROUPS: ReadonlySet<string> = new Set();

const tiles = new WeakMap<BoardValue, BoardTile>();
function tileOf(v: BoardValue): BoardTile {
  let tile = tiles.get(v);
  if (!tile) tiles.set(v, (tile = { value: v.ref, form: "number", size: "small" }));
  return tile;
}

// Whether these values have come in; draws again only when one does.
function useCame(keys: readonly number[]): (key: number) => boolean {
  const came = useLive(keys, (row) => row !== undefined);
  return useMemo(() => {
    const there = new Set(keys.filter((_, i) => came[i]));
    return (key) => there.has(key);
  }, [keys, came]);
}

export default function ValuesPage() {
  const active = usePageActive();
  const connected = useSession((s) => s.connected);
  const truck = useSession((s) => s.j1939);
  const busy = useSession((s) => s.busy);
  const vin = useSession((s) => s.vin);
  const supported = useSession((s) => s.supportedPids);
  const here = active && connected && !truck;

  // --- What there is -------------------------------------------------------------------
  const { values, ready, forCar } = useBoardValues(here);
  const [missing, setMissing] = useState(NONE);
  useBackendEvent("live_missing", ({ keys }) => setMissing((before) => new Set([...before, ...keys])));
  // Came without a value, or are worked out from something that is not there.
  const [blank, setBlank] = useState(NONE);
  useEffect(() => setMissing(NONE), [vin, connected]);
  useEffect(() => setBlank(NONE), [vin, here]);
  const hidden = useMemo(() => new Set([...missing, ...blank]), [missing, blank]);
  // The groups whose values with an English name only were asked for.
  const [opened, setOpened] = useState(NO_GROUPS);
  useEffect(() => setOpened(NO_GROUPS), [vin]);
  const all = useMemo(() => sectionsOf(values.values(), supported, forCar, hidden), [values, supported, forCar, hidden]);
  const standard = useMemo(() => all.flatMap((s) => (s.title ? [] : s.values.map((v) => v.key))), [all]);
  const cameIn = useCame(standard);
  const sections = useMemo(() => withoutForeign(withoutEmptyParts(all, cameIn), opened), [all, cameIn, opened]);
  const shown = useMemo(() => sections.flatMap((s) => s.values), [sections]);

  // The list of the car comes a moment after connecting.
  const waiting = !ready || (supported.length === 0 && busy);

  // --- Reading -------------------------------------------------------------------------
  const [refFor, seen] = useInView(shown.length, `${connected && !waiting}\n${shown.map((v) => v.key).join()}`);
  const onScreen = useMemo(() => shown.filter((_, i) => seen.has(i)), [shown, seen]);
  const cameOnScreen = useCame(useMemo(() => onScreen.map((v) => v.key), [onScreen]));
  const ask = useMemo(() => askFor(onScreen, cameOnScreen), [onScreen, cameOnScreen]);
  const [ended, goOn] = useReading("values", here, ask);

  // A calculated value needs a moment; one that stays empty leaves the page.
  const unsure = here && !waiting && !ended ? onScreen.filter((v) => v.pid === undefined).map((v) => v.key).join() : "";
  useEffect(() => {
    if (!unsure) return;
    const timer = setTimeout(() => {
      const empty = unsure.split(",").map(Number).filter((key) => (isDerivedKey(key) || live.has(key)) && isBlank(live.get(key)));
      if (empty.length > 0) setBlank((before) => new Set([...before, ...empty]));
    }, BLANK_MS);
    return () => clearTimeout(timer);
  }, [unsure]);

  // --- Full screen -----------------------------------------------------------------------
  const full = useStore(allValues, (s) => s.full);
  const setFull = (on: boolean) => allValues.set({ full: on });
  const leave = useCallback(() => setFull(false), []);
  const alone = full && here;
  useBack(alone, leave);
  useEffect(() => (alone ? fillScreen(leave) : undefined), [alone, leave]);
  useEffect(() => {
    if (!active) leave();
  }, [active, leave]);

  const header = (
    <PageHeader
      eyebrow={t("caruspex::LivePage", "Messen")}
      title={tr("Alle Werte")}
      subtitle={tr("Alles, was dein Auto gerade liefert. Gefragt wird nur nach dem, was du siehst.")}
      actions={
        shown.length > 0 ? (
          <Button variant="primary" icon="maximise" onClick={() => setFull(true)}>
            {t("caruspex::Usability", "Vollbild")}
          </Button>
        ) : undefined
      }
    />
  );

  if (!connected || truck) {
    return (
      <Page className="board-page">
        {header}
        <EmptyState
          card
          icon="list"
          title={tr("Alle Werte")}
          text={truck ? tb("Ein Lkw sendet seine Werte von selbst. Sie stehen unter Live-Werte.") : tr("Erst verbinden, dann stehen hier alle Werte deines Autos.")}
        >
          <Button variant="primary" icon={truck ? "activity" : "plug"} onClick={() => navigate(truck ? "live" : "connect")}>
            {truck ? t("caruspex::LivePage", "Live-Werte") : t("caruspex::MainWindow", "Verbinden")}
          </Button>
        </EmptyState>
      </Page>
    );
  }

  const askAgain = () => {
    setBlank(NONE);
    if (hidden.size > 0) setMissing(NONE);
    else void call("read_details");
  };
  let at = 0;
  return (
    <Page className={cx("board-page values-page", alone && "board-full")} wide>
      {alone ? null : header}
      {ended ? (
        <div className="board-ended">
          <span>{tb("Etwas anderes hat den Adapter gebraucht, die Abfrage ruht.")}</span>
          <Button small icon="play" onClick={goOn}>
            {tb("Weiter abfragen")}
          </Button>
        </div>
      ) : null}
      {waiting ? (
        <EmptyState card icon="list" title={tr("Alle Werte")} text={tr("Caruspex fragt das Auto, welche Werte es hat.")} />
      ) : sections.length === 0 ? (
        <EmptyState card icon="list" title={tr("Alle Werte")} text={tr("Dieses Auto hat gerade keinen Wert geliefert. Ist die Zündung an?")}>
          <Button variant="primary" icon="refresh" onClick={askAgain}>
            {tr("Noch einmal fragen")}
          </Button>
        </EmptyState>
      ) : (
        <>
          {sections.map((s) => (
            <section key={s.title}>
              {s.title ? <h2 className="section-title">{s.title}</h2> : null}
              {s.note ? <p className="hint">{s.note}</p> : null}
              <div className="board-grid">
                {s.values.map((v) => (
                  <div key={v.key} ref={refFor(at++)} className="board-tile" role="group">
                    <Tile tile={tileOf(v)} value={v} histories={NO_LINES} waiting={tr("wird gelesen")} />
                  </div>
                ))}
              </div>
              {s.foreign ? (
                <Button small className="board-more" icon="chevron-down" onClick={() => setOpened((before) => new Set([...before, s.title]))}>
                  {tr("Weitere Werte zeigen, mit englischen Namen: %1", s.foreign)}
                </Button>
              ) : null}
            </section>
          ))}
          {hidden.size > 0 ? (
            <div className="board-ended">
              <span>{tr("Ausgeblendet, weil gerade kein Wert da ist: %1", hidden.size)}</span>
              <Button small icon="refresh" onClick={askAgain}>
                {tr("Noch einmal fragen")}
              </Button>
            </div>
          ) : null}
        </>
      )}
      {alone ? <Button className="board-leave" icon="x" title={t("caruspex::Usability", "Vollbild beenden")} onClick={leave} /> : null}
    </Page>
  );
}

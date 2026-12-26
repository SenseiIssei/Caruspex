// The owner's own boards: any live value as a number, a round gauge, a bar or
// a line, in three sizes, kept per car. While a board is on screen its values
// are read, and of those only the tiles in view; leaving the page ends that.
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { confirm } from "../components/Modal";
import { Button, Chip, EmptyState, Page, PageHeader, Segmented, TextInput, cx } from "../components/ui";
import { t, translator } from "../i18n";
import { useBack } from "../lib/back";
import { fillScreen } from "../lib/fullScreen";
import { usePageActive } from "../lib/hooks";
import { navigate } from "../shell/nav";
import { MAX_BOARDS, MAX_NAME, MAX_TILES, firstBoard, useBoards, type Board, type BoardTile, type TileForm, type TileSize } from "../state/boards";
import { startLive, stopLive, useLiveRun } from "../state/liveRun";
import { useSession } from "../state/session";
import { PickValue } from "./board/PickValue";
import { Tile, type Histories } from "./board/Tile";
import { useBoardValues, type BoardValue } from "./board/values";
import "./BoardPage.css";

const tr = translator("caruspex::BoardPage");
// Scrolling past a tile is no reason to ask the car for something else.
const SETTLE_MS = 500;

// Which tiles are in view, once scrolling has settled.
function useInView(count: number, id: string): [(i: number) => (el: HTMLElement | null) => void, ReadonlySet<number>] {
  const [seen, setSeen] = useState<ReadonlySet<number>>(new Set());
  const els = useRef<(HTMLElement | null)[]>([]);
  const refs = useRef<((el: HTMLElement | null) => void)[]>([]);
  const refFor = useCallback((i: number) => (refs.current[i] ??= (el) => void (els.current[i] = el)), []);
  useEffect(() => {
    const now = new Set<number>();
    let first = true;
    let timer = 0;
    const watch = new IntersectionObserver((entries) => {
      for (const e of entries) {
        const i = els.current.indexOf(e.target as HTMLElement);
        if (e.isIntersecting) now.add(i);
        else now.delete(i);
      }
      clearTimeout(timer);
      timer = window.setTimeout(() => setSeen(new Set(now)), first ? 0 : SETTLE_MS);
      first = false;
    });
    for (const el of els.current.slice(0, count)) if (el) watch.observe(el);
    return () => {
      clearTimeout(timer);
      watch.disconnect();
    };
  }, [count, id]);
  return [refFor, seen];
}

export default function BoardPage() {
  const active = usePageActive();
  const connected = useSession((s) => s.connected);
  const truck = useSession((s) => s.j1939);
  const vin = useSession((s) => s.vin);
  const carId = useSession((s) => s.carId || s.vin);
  const supported = useSession((s) => s.supportedPids);

  const [made, save] = useBoards(carId);
  const first = useMemo(() => [firstBoard(supported)], [supported]);
  const boards = made.length > 0 ? made : first;
  const [open, setOpen] = useState(0);
  const at = Math.min(open, boards.length - 1);
  const board = boards[at]!;

  const [editing, setEditing] = useState(false);
  const [chosen, setChosen] = useState(-1);
  const [picking, setPicking] = useState(false);
  const { values, ready } = useBoardValues(picking || board.tiles.some((x) => x.value.startsWith("pack|")));
  const has = useCallback((v: BoardValue) => v.pid === undefined || supported.length === 0 || supported.includes(v.pid), [supported]);

  // The lines of one car on one connection.
  const histories = useMemo<Histories>(() => new Map(), [vin, connected]);
  // Another car or a lost link: nothing half edited stays open.
  useEffect(() => {
    setEditing(false);
    setChosen(-1);
    setPicking(false);
  }, [vin, connected]);

  // --- Reading ------------------------------------------------------------------------
  const layout = board.tiles.map((x) => x.value).join("\n");
  const [refFor, seen] = useInView(board.tiles.length, `${connected}\n${editing}\n${at}\n${layout}`);
  const ask = useMemo(() => {
    const pids = new Set<number>();
    const custom = new Set<number>();
    board.tiles.forEach((x, i) => {
      const v = seen.has(i) ? values.get(x.value) : undefined;
      if (!v || !has(v)) return;
      if (v.pid === undefined) custom.add(v.key);
      else pids.add(v.pid);
    });
    return JSON.stringify([[...pids].sort((a, b) => a - b), [...custom].sort((a, b) => a - b)]);
  }, [board, seen, values, has]);
  const [again, setAgain] = useState(0);
  const reading = active && connected && !truck;
  useEffect(() => {
    if (!reading) return;
    const [pids, custom] = JSON.parse(ask) as [number[], number[]];
    if (pids.length + custom.length > 0) void startLive("board", pids, { custom });
    else void stopLive("board");
  }, [reading, ask, again]);
  useEffect(() => (reading ? () => void stopLive("board") : undefined), [reading]);
  // A scan or a check needed the adapter and ended the measurement.
  const [ended, setEnded] = useState(false);
  const running = useLiveRun("board", () => setEnded(true));
  useEffect(() => {
    if (running || !reading) setEnded(false);
  }, [running, reading]);

  // --- Full screen ----------------------------------------------------------------------
  const [full, setFull] = useState(false);
  const leave = useCallback(() => setFull(false), []);
  useBack(full, leave);
  useEffect(() => (full ? fillScreen(leave) : undefined), [full, leave]);
  useEffect(() => {
    if (!active) setFull(false);
  }, [active]);

  // --- Changing ---------------------------------------------------------------------------
  const change = (next: Partial<Board>) => save(boards.map((b, i) => (i === at ? { ...b, ...next } : b)));
  const changeTile = (next: Partial<BoardTile>) => change({ tiles: board.tiles.map((x, i) => (i === chosen ? { ...x, ...next } : x)) });
  const move = (by: number) => {
    const tiles = [...board.tiles];
    const [tile] = tiles.splice(chosen, 1);
    tiles.splice(chosen + by, 0, tile!);
    change({ tiles });
    setChosen(chosen + by);
  };
  const add = (v: BoardValue) => {
    change({ tiles: [...board.tiles, { value: v.ref, form: "number", size: "small" }] });
    setChosen(board.tiles.length);
    setEditing(true);
    setPicking(false);
  };
  const show = (i: number) => {
    setOpen(i);
    setChosen(-1);
  };
  const nameOf = (b: Board, i: number) => b.name || tr("Tafel %1", i + 1);
  const removeBoard = async () => {
    if (!(await confirm({ title: tr("Tafel löschen"), text: nameOf(board, at), confirm: t("caruspex::LivePage", "Entfernen"), cancel: t("caruspex::ThrottlePage", "Abbrechen"), danger: true }))) return;
    save(boards.filter((_, i) => i !== at));
    show(Math.max(0, at - 1));
    setEditing(false);
  };

  const tile = editing ? board.tiles[chosen] : undefined;
  const scale = tile ? values.get(tile.value)?.range : undefined;
  const forms: { value: TileForm; label: string }[] = [
    { value: "number", label: tr("Zahl") },
    ...(scale ? ([{ value: "round", label: tr("Rund") }, { value: "bar", label: tr("Balken") }] as const) : []),
    { value: "history", label: tr("Verlauf") },
  ];
  const sizes: { value: TileSize; label: string }[] = [
    { value: "small", label: tr("Klein") },
    { value: "wide", label: tr("Breit") },
    { value: "large", label: tr("Groß") },
  ];

  if (!connected || truck) {
    return (
      <Page className="board-page">
        <PageHeader eyebrow={t("caruspex::LivePage", "Messen")} title={tr("Anzeigetafeln")} subtitle={tr("Deine Werte, so angezeigt, wie du sie willst. Gespeichert für dieses Auto.")} />
        <EmptyState
          card
          icon="gauge"
          title={tr("Anzeigetafeln")}
          text={truck ? tr("Ein Lkw sendet seine Werte von selbst. Sie stehen unter Live-Werte.") : tr("Erst verbinden, dann zeigt die Tafel die Werte deines Autos.")}
        >
          <Button variant="primary" icon={truck ? "activity" : "plug"} onClick={() => navigate(truck ? "live" : "connect")}>
            {truck ? t("caruspex::LivePage", "Live-Werte") : t("caruspex::MainWindow", "Verbinden")}
          </Button>
        </EmptyState>
      </Page>
    );
  }

  return (
    <Page className={cx("board-page", full && "board-full")} wide>
      {full ? null : (
        <>
          <PageHeader
            eyebrow={t("caruspex::LivePage", "Messen")}
            title={tr("Anzeigetafeln")}
            subtitle={tr("Deine Werte, so angezeigt, wie du sie willst. Gespeichert für dieses Auto.")}
            actions={
              <>
                <Button
                  icon={editing ? "check" : "sliders"}
                  aria-pressed={editing}
                  onClick={() => {
                    setEditing(!editing);
                    setChosen(-1);
                  }}
                >
                  {editing ? tr("Fertig") : tr("Bearbeiten")}
                </Button>
                <Button variant="primary" icon="maximise" disabled={editing || board.tiles.length === 0} onClick={() => setFull(true)}>
                  {t("caruspex::Usability", "Vollbild")}
                </Button>
              </>
            }
          />
          {boards.length > 1 || editing ? (
            <div className="board-tabs">
              {boards.map((b, i) => (
                <Chip key={i} on={i === at} onClick={() => show(i)}>
                  {nameOf(b, i)}
                </Chip>
              ))}
              {editing && boards.length < MAX_BOARDS ? (
                <Chip
                  onClick={() => {
                    save([...boards, { name: "", tiles: [] }]);
                    show(boards.length);
                  }}
                >
                  + {tr("Neue Tafel")}
                </Chip>
              ) : null}
            </div>
          ) : null}
          {editing ? (
            <div className="board-edit card flat">
              {tile ? (
                <>
                  <strong className="board-edit-name">{values.get(tile.value)?.name ?? tr("Nicht verfügbar")}</strong>
                  <Segmented value={scale || tile.form === "history" ? tile.form : "number"} options={forms} onChange={(form) => changeTile({ form })} />
                  <Segmented value={tile.size} options={sizes} onChange={(size) => changeTile({ size })} />
                  <div className="row board-move">
                    <Button small icon="chevron-left" title={tr("Weiter nach vorn")} disabled={chosen === 0} onClick={() => move(-1)} />
                    <Button small icon="chevron-right" title={tr("Weiter nach hinten")} disabled={chosen === board.tiles.length - 1} onClick={() => move(1)} />
                    <Button
                      small
                      variant="danger"
                      icon="trash"
                      onClick={() => {
                        change({ tiles: board.tiles.filter((_, i) => i !== chosen) });
                        setChosen(-1);
                      }}
                    >
                      {t("caruspex::LivePage", "Entfernen")}
                    </Button>
                  </div>
                </>
              ) : (
                <>
                  <TextInput value={board.name} maxLength={MAX_NAME} placeholder={nameOf(board, at)} aria-label={tr("Name der Tafel")} onChange={(name) => change({ name })} />
                  <span className="hint grow">{tr("Kachel antippen, um sie zu ändern.")}</span>
                  {boards.length > 1 ? (
                    <Button small variant="danger" icon="trash" onClick={() => void removeBoard()}>
                      {tr("Tafel löschen")}
                    </Button>
                  ) : null}
                </>
              )}
            </div>
          ) : null}
          {ended ? (
            <div className="board-ended">
              <span>{tr("Etwas anderes hat den Adapter gebraucht, die Abfrage ruht.")}</span>
              <Button small icon="play" onClick={() => setAgain((n) => n + 1)}>
                {tr("Weiter abfragen")}
              </Button>
            </div>
          ) : null}
        </>
      )}

      <div className="board-grid">
        {board.tiles.map((x, i) => {
          const v = values.get(x.value);
          const missing = !ready ? "" : v && !has(v) ? t("caruspex::LivePage", "Dieses Fahrzeug liefert den Wert nicht.") : undefined;
          const body = <Tile tile={x} value={v} missing={missing} histories={histories} />;
          const className = cx("board-tile", x.size, editing && chosen === i && "chosen");
          return editing ? (
            <button key={`${i}${x.value}`} ref={refFor(i)} type="button" className={className} aria-pressed={chosen === i} onClick={() => setChosen(chosen === i ? -1 : i)}>
              {body}
            </button>
          ) : (
            <div key={`${i}${x.value}`} ref={refFor(i)} className={className} role="group">
              {body}
            </div>
          );
        })}
        {!full && (editing || board.tiles.length === 0) && board.tiles.length < MAX_TILES ? (
          <button type="button" className="board-add" onClick={() => setPicking(true)}>
            + {tr("Wert hinzufügen")}
          </button>
        ) : null}
      </div>
      {full ? <Button className="board-leave" icon="x" title={t("caruspex::Usability", "Vollbild beenden")} onClick={leave} /> : null}
      {picking && ready ? <PickValue values={values} has={has} onPick={add} onClose={() => setPicking(false)} /> : null}
    </Page>
  );
}

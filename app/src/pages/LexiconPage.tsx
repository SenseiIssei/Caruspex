// Offline reference for trouble codes, works without a car (LexiconPage.cpp):
// search by code or keyword, filter by brand family. A click on a row shows
// what the fault page shows for a code: advice, where to look, causes,
// checks and the rough cost.
import { memo, useDeferredValue, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { call } from "../api";
import { kindNote } from "../components/FaultCauses";
import type { BrandFamily, DtcInfo, DtcLexiconEntry, ZoneInfo } from "../api";
import { CarZone } from "../api";
import { Icon } from "../components/Icon";
import { Button, Card, Page, PageHeader, Pill, Select, cx } from "../components/ui";
import { VehicleDiagram } from "../components/VehicleDiagram";
import { t, translator } from "../i18n";
import { usePageActive } from "../lib/hooks";
import { halfWidth } from "../lib/typing";
import { BodyStyles } from "../lib/vehicleIdentity";
import "./LexiconPage.css";

const tr = translator("caruspex::LexiconPage");
const tu = translator("caruspex::Usability");
const FP = "caruspex::FaultsPage";

// Filling thousands of rows at once would stall the window; the first few
// thousand are plenty for a search result.
const MAX_ROWS = 3000;
const ALL = "*";

// What the search looks for: the code alone when it was typed with a failure
// type byte ("P1B0F-00") or, for BMW's numbers, with 0x in front.
export function searchText(query: string): string {
  const q = halfWidth(query).trim().toLocaleLowerCase();
  return q.replace(/^0x(?=[0-9a-f]+$)/, "").replace(/^([pcbu][0-3][0-9a-f]{3})[-: ]?[0-9a-f]{2}$/, "$1");
}

// FaultsPage::severityColour.
export function severityTone(severity: number): string {
  switch (severity) {
    case 0: return "var(--info)";
    case 1: return "var(--good)";
    case 2: return "var(--warn)";
    case 3: return "var(--bad)";
    case 4: return "color-mix(in srgb, var(--bad) 78%, var(--text))";
  }
  return "var(--text-muted)";
}

// So many rows are built at once; the next ones come while scrolling. All
// 3000 were 38000 elements for the twenty that fit on the screen.
export const ROWS_AT_ONCE = 200;

type Entry = DtcLexiconEntry & { systemName: string; severityLabel: string };

// Up to 3000 rows: memoised, so showing or hiding the page (the page renders
// again when it becomes active) and typing elsewhere do not build them anew.
export const LexiconRows = memo(function LexiconRows({
  hits,
  shown,
  selected,
  onSelect,
}: {
  hits: Entry[];
  shown: number;
  selected: Entry | null;
  onSelect: (e: Entry) => void;
}) {
  const body = useRef<HTMLTableSectionElement>(null);
  const [grown, setGrown] = useState({ hits, rows: ROWS_AT_ONCE });
  // Another search starts at the top again.
  const rows = Math.min(shown, grown.hits === hits ? grown.rows : ROWS_AT_ONCE);
  useLayoutEffect(() => {
    body.current?.closest(".lexicon-table")?.scrollTo({ top: 0 });
  }, [hits]);
  // Half a batch before the end, so nobody scrolls into nothing, and the end
  // itself for a jump past that row.
  useEffect(() => {
    if (rows >= shown) return;
    const seen = new IntersectionObserver((all) => {
      if (all.some((e) => e.isIntersecting)) setGrown({ hits, rows: rows + ROWS_AT_ONCE });
    });
    for (const at of [rows - ROWS_AT_ONCE / 2, rows - 1]) {
      const row = body.current?.rows[at];
      if (row) seen.observe(row);
    }
    return () => seen.disconnect();
  }, [hits, rows, shown]);
  return (
    <tbody ref={body}>
      {hits.slice(0, rows).map((e) => (
        <tr
          key={`${e.family}|${e.code}`}
          className={cx(selected?.code === e.code && selected.family === e.family && "selected")}
          onClick={() => onSelect(e)}
          tabIndex={0}
          aria-selected={selected?.code === e.code && selected.family === e.family}
          onKeyDown={(k) => {
            if (k.key === "Enter" || k.key === " ") {
              k.preventDefault();
              onSelect(e);
            }
          }}
        >
          <td className="mono strong ltr" style={{ color: severityTone(e.severity) }}>
            {e.code}
          </td>
          <td className="lexicon-text">{e.text}</td>
          <td className="muted lexicon-nowrap">{e.systemName}</td>
          <td className="lexicon-nowrap" style={{ color: severityTone(e.severity) }}>
            {e.severityLabel}
          </td>
          <td className="faint lexicon-nowrap">{e.familyLabel}</td>
        </tr>
      ))}
    </tbody>
  );
});

// Left for this long, the page gives the table back: the codes and their rows
// are more than 100 MB. The search and the chosen code stay.
const KEEP_MS = 60_000;

export default function LexiconPage() {
  const active = usePageActive();
  // The table of every code is fetched and drawn on the first visit: at
  // start it was a large answer from the backend and ten thousand elements
  // for a page most people never open.
  const [visited, setVisited] = useState(active);
  if (active && !visited) setVisited(true);
  const [entries, setEntries] = useState<Entry[]>([]);
  const [families, setFamilies] = useState<BrandFamily[]>([]);
  const [query, setQuery] = useState("");
  const [family, setFamily] = useState<string>(ALL);
  const [selected, setSelected] = useState<Entry | null>(null);
  const [details, setDetails] = useState<{ info: DtcInfo; zone: ZoneInfo } | null>(null);

  useEffect(() => {
    if (active || !visited) return;
    const timer = setTimeout(() => {
      setVisited(false);
      setEntries([]);
    }, KEEP_MS);
    return () => clearTimeout(timer);
  }, [active, visited]);

  // Built on the first visit and again after it was given back.
  useEffect(() => {
    if (!visited) return;
    let cancelled = false;
    void (async () => {
      try {
        const [list, fams] = await Promise.all([call("dtc_lexicon"), call("brand_families")]);
        if (cancelled) return;
        // Filled in place: a copy of every line would double the largest
        // answer of the backend.
        for (const e of list) {
          e.systemName ??= "";
          e.severityLabel ??= "";
        }
        setEntries(list as Entry[]);
        setFamilies(fams);
      } catch {
        if (!cancelled) setEntries([]);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [visited]);

  // The search box follows every key at once; the table of up to 3000 rows
  // follows the deferred query, in a render that the next key can interrupt.
  const deferredQuery = useDeferredValue(query);
  const hits = useMemo(() => {
    const q = searchText(deferredQuery);
    return entries.filter(
      (e) =>
        (family === ALL || e.family === family) &&
        (!q || e.code.toLowerCase().includes(q) || e.text.toLocaleLowerCase().includes(q) || e.systemName.toLocaleLowerCase().includes(q)),
    );
  }, [entries, deferredQuery, family]);
  const shown = Math.min(hits.length, MAX_ROWS);

  // The generic codes under their label, then every family that has codes.
  const familyOptions = useMemo(() => {
    const generic = families.find((f) => f.key === "");
    return [
      { value: ALL, label: tr("Alle Marken") },
      ...(generic ? [{ value: "", label: generic.label }] : []),
      ...families.filter((f) => f.key !== "" && f.count > 0).map((f) => ({ value: f.key, label: f.label })),
    ];
  }, [families]);

  useEffect(() => {
    if (!selected) {
      setDetails(null);
      return;
    }
    let cancelled = false;
    void Promise.all([call("lookup_dtc", { code: selected.code, brand: selected.family }), call("locate_dtc", { code: selected.code, brand: selected.family })])
      .then(([info, zone]) => {
        if (!cancelled) setDetails({ info, zone });
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [selected]);

  const info = details?.info;
  const zone = details?.zone;
  const tone = selected ? severityTone(selected.severity) : "var(--accent)";
  // A brand code means what its own table says; the generic lookup only
  // knows the group it falls into.
  const ownText = selected && (selected.family !== "" || !info?.known);

  return (
    <Page className="lexicon-page">
      <PageHeader
        eyebrow={tr("Wissen")}
        title={tr("Fehlercode-Lexikon")}
        subtitle={tr(
          "Nachschlagewerk für unterwegs, funktioniert auch ohne Auto. Suche nach Code oder Stichwort, zum Beispiel Drosselklappe oder Lambdasonde. Herstellercodes bedeuten je Marke etwas anderes, deshalb lässt sich nach Marke filtern.",
        )}
      />

      <div className="lexicon-bar">
        <div className="lexicon-search">
          <Icon name="search" size={16} className="faint" />
          <input
            className="input"
            type="search"
            aria-label={tu("Fehlercode suchen")}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={tr("P0301, Lambdasonde, Zylinder 3 ...")}
            spellCheck={false}
          />
        </div>
        <Select className="lexicon-family" aria-label={tu("Marke")} value={family} options={familyOptions} onChange={setFamily} />
        <span className="subtle lexicon-count num">
          {hits.length > shown ? tr("%1 Treffer, die ersten %2 gezeigt", hits.length, shown) : tr("%1 von %2 Codes", hits.length, entries.length)}
        </span>
      </div>

      <div className={cx("lexicon-columns", selected && "with-detail")}>
        <div className="table-wrap lexicon-table">
          <table className="table">
            <thead>
              <tr>
                <th>{tr("Code")}</th>
                <th>{tr("Bedeutung")}</th>
                <th>{tr("Bereich")}</th>
                <th>{tr("Dringlichkeit")}</th>
                <th>{tr("Gilt für")}</th>
              </tr>
            </thead>
            <LexiconRows hits={hits} shown={shown} selected={selected} onSelect={setSelected} />
          </table>
        </div>

        {selected ? (
          <Card className="lexicon-detail fade-in" key={`${selected.family}|${selected.code}`}>
            <div className="row">
              <span className="lexicon-code mono ltr" style={{ color: tone }}>
                {selected.code}
              </span>
              <Pill tone={tone}>{selected.severityLabel}</Pill>
              <span className="spacer" />
              <Button variant="ghost" small icon="x" title={t("caruspex::TitleBar", "Schließen")} onClick={() => setSelected(null)} />
            </div>
            <h2 className="section-title selectable">{ownText ? selected.text : (info?.text ?? selected.text)}</h2>
            <div className="subtle">
              {[selected.systemName, selected.familyLabel, selected.sourceNote].filter(Boolean).join("  ·  ")}
            </div>
            {info ? (
              <div className="lexicon-advice" style={{ ["--tone" as string]: tone }}>
                <div className="strong">{t(FP, "Darf ich weiterfahren?")}</div>
                <div>{info.advice}</div>
              </div>
            ) : null}
            {zone && zone.zone !== CarZone.Unknown ? (
              <>
                <VehicleDiagram className="lexicon-diagram" body={BodyStyles.Hatchback} anatomy focus={zone.zone} affected={[zone.zone]} />
                {zone.part ? <div className="strong">{t("caruspex::FaultCauses", "Betroffenes Teil")}: {zone.part.name}</div> : null}
                <div className="subtle">{t(FP, "Wo nachsehen: %1. %2", zone.name, zone.hint)}</div>
              </>
            ) : null}
            {info && info.causes.length > 0 ? (
              <div className="col lexicon-block">
                <div className="strong">{t(FP, "Häufige Ursachen")}</div>
                {info.causes.map((c, i) => (
                  <div key={c}>{`${i + 1}.  ${c}`}</div>
                ))}
                {info.fromKind ? <div className="hint">{kindNote()}</div> : null}
              </div>
            ) : null}
            {info && info.checks.length > 0 ? (
              <div className="col lexicon-block">
                <div className="strong">{t(FP, "Selbst nachsehen")}</div>
                {info.checks.map((c) => (
                  <div key={c} className="row top">
                    <Icon name="check" size={14} style={{ color: "var(--accent)", marginTop: 3, flex: "none" }} />
                    <span>{c}</span>
                  </div>
                ))}
              </div>
            ) : null}
            {info && info.costClass !== 0 ? (
              <div className="hint">{t(FP, "Kosten in der Werkstatt: %1. %2", info.costLabel, info.costHint)}</div>
            ) : null}
          </Card>
        ) : null}
      </div>
    </Page>
  );
}

// The component tests tab: every mode 06 test of the car with its way to the
// limit over the stored readings.
import { carValue } from "../../state/carAccess";
import type { GarageCar } from "../../api";
import { Sparkline } from "../../components/charts/Mini";
import { FindingRow } from "../../components/Tiles";
import { localeNumber, translator } from "../../i18n";
import { limitTrends, type LimitTrend } from "../../state/limitHistory";
import { shortDateTime } from "./shared";

const tr = translator("caruspex::GaragePage");

// How many of the last results stand in the row.
const SHOWN = 6;

const number = (v: number) => localeNumber(v, Math.abs(v) >= 100 ? 0 : Math.abs(v) >= 10 ? 1 : 3);

function allowed({ min, max }: LimitTrend["test"]): string {
  if (min !== undefined && max !== undefined) return tr("erlaubt %1 bis %2", number(min), number(max));
  if (max !== undefined) return tr("höchstens %1", number(max));
  return min !== undefined ? tr("mindestens %1", number(min)) : "";
}

function TrendRow({ trend }: { trend: LimitTrend }) {
  const { test, results, failed, shrinking } = trend;
  const last = results[results.length - 1]!;
  const lines = [[`${results.slice(-SHOWN).map((r) => number(r.value)).join(" → ")} ${test.unit}`.trimEnd(), allowed(test)].filter(Boolean).join(", ")];
  if (failed) lines.push(tr("Außerhalb der Grenzen. Das Bauteil prüfen lassen."));
  if (shrinking) lines.push(tr("Kommt mit jedem Ergebnis näher an die Grenze. Das Bauteil bald prüfen lassen."));
  const rooms = results.flatMap((r) => (r.room === null ? [] : [Math.max(0, r.room)]));
  const tint = failed ? "var(--bad)" : shrinking ? "var(--warn)" : "var(--good)";
  return (
    <FindingRow
      icon={failed || shrinking ? "alert" : "check-circle"}
      tint={tint}
      title={[test.component, test.name].filter(Boolean).join(": ")}
      text={<span className="wrap">{lines.join("\n")}</span>}
      meta={
        <span className="garage-limit" title={tr("Stand vom %1", shortDateTime(last.when))}>
          <Sparkline values={rooms} width={90} height={24} colour={tint} range={[0, 1]} />
          {last.room !== null ? tr("%1 % Abstand", Math.max(0, Math.floor(last.room * 100))) : null}
        </span>
      }
    />
  );
}

export function LimitsTab({ car }: { car: GarageCar }) {
  const trends = limitTrends(carValue("Limits", car));
  return (
    <div className="garage-tab">
      {trends.length > 0 ? (
        <div className="hint">
          {tr(
            "Das Auto prüft seine Bauteile selbst (Modus 06). Der Abstand sagt, wie weit der letzte Messwert von der näheren Grenze weg ist, die Linie, wie er sich mit den Ergebnissen verändert hat.",
          )}
        </div>
      ) : null}
      <div className="garage-rows">
        {trends.length === 0 ? (
          <FindingRow
            icon="stethoscope"
            tint="var(--info)"
            title={tr("Noch keine Bauteilprüfung gespeichert")}
            text={tr("Der Gesundheitscheck und die Bauteilprüfung legen ihre Messwerte hier ab. Ab dem dritten Ergebnis zeigt Caruspex, ob ein Wert auf seine Grenze zuläuft.")}
          />
        ) : null}
        {trends.map((x) => (
          <TrendRow key={x.test.id} trend={x} />
        ))}
      </div>
    </div>
  );
}

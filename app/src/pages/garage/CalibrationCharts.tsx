// Inline SVG curve and deviation charts for the Garage Calibration tab.
// Supports an optional referenceCurve overlay (rendered in a distinct colour)
// so offline simulations and convergence tests can compare against a known true curve.
import type { CalibrationObservation, CalibrationProposal } from "../../api";
import { translator } from "../../i18n";

const tr = translator("caruspex::CalibrationTab");

export interface CalibrationChartsProps {
  activeTable?: [number, number][] | null;
  proposal?: CalibrationProposal | null;
  observations?: CalibrationObservation[];
  xUnit?: string;
  yUnit?: string;
  trustedRange?: [number, number] | null;
  /** Optional known true curve overlaid in a distinct blue dashed line. */
  referenceCurve?: [number, number][] | null;
}

function evalTable(table: [number, number][], x: number): number {
  if (table.length === 0) return x;
  if (x <= table[0][0]) return table[0][1];
  const last = table.length - 1;
  if (x >= table[last][0]) return table[last][1];
  let lo = 0;
  let hi = last;
  while (lo + 1 < hi) {
    const mid = (lo + hi) >> 1;
    if (table[mid][0] <= x) lo = mid;
    else hi = mid;
  }
  const [x0, y0] = table[lo];
  const [x1, y1] = table[hi];
  const dx = x1 - x0;
  return Math.abs(dx) < 1e-12 ? y0 : y0 + ((y1 - y0) * (x - x0)) / dx;
}

function reliabilityColor(score: number): string {
  if (score >= 75) return "#16a34a";
  if (score >= 45) return "#d97706";
  return "#dc2626";
}

function toPoints(pts: [number, number][], mx: (x: number) => number, my: (y: number) => number): string {
  return pts.map(([x, y]) => `${mx(x).toFixed(1)},${my(y).toFixed(1)}`).join(" ");
}

export function CalibrationCharts({
  activeTable,
  proposal,
  observations = [],
  xUnit = "%",
  yUnit = "%",
  trustedRange,
  referenceCurve,
}: CalibrationChartsProps) {
  const sameUnit = proposal ? proposal.sameUnit : !xUnit || !yUnit || xUnit === yUnit;
  const W = 350;
  const H = 170;
  const padL = 36;
  const padR = 12;
  const padT = 16;
  const padB = 24;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;

  const xMin = proposal?.curvePoints.length ? proposal.curvePoints[0].x : 0;
  const xMaxRaw = proposal?.curvePoints.length ? proposal.curvePoints[proposal.curvePoints.length - 1].x : 100;
  const xMax = xMaxRaw > xMin ? xMaxRaw : xMin + 100;

  let yMin = sameUnit ? xMin : Number.POSITIVE_INFINITY;
  let yMax = sameUnit ? xMax : Number.NEGATIVE_INFINITY;
  if (!sameUnit) {
    for (const p of proposal?.curvePoints ?? []) {
      yMin = Math.min(yMin, p.y);
      yMax = Math.max(yMax, p.y);
    }
    for (const [, y] of activeTable ?? []) {
      yMin = Math.min(yMin, y);
      yMax = Math.max(yMax, y);
    }
    if (!Number.isFinite(yMin) || yMax <= yMin) {
      yMin = 0;
      yMax = 100;
    }
  }

  const mx = (x: number) => padL + ((x - xMin) / (xMax - xMin)) * plotW;
  const my = (y: number) => padT + plotH - ((y - yMin) / Math.max(1e-6, yMax - yMin)) * plotH;

  // Deviation axis: -35%..+10% for same-unit percentage curves per spec.
  const devMin = sameUnit ? -35 : -20;
  const devMax = sameUnit ? 10 : 20;
  const mDev = (d: number) => {
    const c = Math.max(devMin, Math.min(devMax, d));
    return padT + plotH - ((c - devMin) / (devMax - devMin)) * plotH;
  };

  const propColor = proposal ? reliabilityColor(proposal.reliability.score) : "#64748b";
  const anchors = observations.filter((o): o is Extract<CalibrationObservation, { type: "anchor" }> => !o.excluded && o.type === "anchor");
  const tRange = proposal?.trustedRange ?? trustedRange ?? null;

  // Split proposed curve into visited (solid) and unvisited (dashed) polylines.
  const visitedRuns: [number, number][][] = [];
  const unvisitedRuns: [number, number][][] = [];
  if (proposal?.curvePoints.length) {
    let cur: [number, number][] = [];
    let curVisited = proposal.curvePoints[0].visited;
    for (const p of proposal.curvePoints) {
      if (p.visited !== curVisited && cur.length > 0) {
        (curVisited ? visitedRuns : unvisitedRuns).push(cur);
        cur = [cur[cur.length - 1]];
        curVisited = p.visited;
      }
      cur.push([p.x, p.y]);
    }
    if (cur.length > 0) (curVisited ? visitedRuns : unvisitedRuns).push(cur);
  }

  const activeSamples: [number, number][] =
    activeTable && activeTable.length >= 2
      ? Array.from({ length: 51 }, (_, i) => {
          const x = xMin + ((xMax - xMin) * i) / 50;
          return [x, evalTable(activeTable, x)] as [number, number];
        })
      : [];

  const propDevSamples: [number, number][] = (proposal?.curvePoints ?? []).map((p) => [p.x, p.y - p.x]);
  const activeDevSamples: [number, number][] = activeSamples.map(([x, y]) => [x, y - x]);
  const refDevSamples: [number, number][] = (referenceCurve ?? []).map(([x, y]) => [x, y - x]);
  const dotRadius = Math.min(5, Math.max(2.5, 2 + Math.sqrt(Math.max(1, anchors.length)) * 0.6));

  return (
    <div className="garage-cal-charts" style={{ display: "grid", gap: "12px" }}>
      <div>
        <div className="small muted" style={{ marginBottom: 4 }}>
          {tr("Kalibrierkurve (%1 -> %2)", xUnit || "x", yUnit || "y")}
        </div>
        <svg viewBox={`0 0 ${W} ${H}`} style={{ width: "100%", maxWidth: 520, height: "auto", display: "block" }}>
          <rect x={padL} y={padT} width={plotW} height={plotH} fill="var(--surface-2, #f8fafc)" stroke="var(--border, #cbd5e1)" />
          {sameUnit ? (
            <line x1={mx(xMin)} y1={my(yMin)} x2={mx(xMax)} y2={my(yMax)} stroke="#94a3b8" strokeDasharray="3 3" strokeWidth={1} />
          ) : null}
          {tRange ? (
            <>
              <line x1={mx(tRange[0])} y1={padT} x2={mx(tRange[0])} y2={padT + plotH} stroke="#94a3b8" strokeDasharray="2 3" strokeWidth={1} />
              <line x1={mx(tRange[1])} y1={padT} x2={mx(tRange[1])} y2={padT + plotH} stroke="#94a3b8" strokeDasharray="2 3" strokeWidth={1} />
            </>
          ) : null}
          {activeSamples.length >= 2 ? (
            <polyline fill="none" stroke="#475569" strokeWidth={1.75} points={toPoints(activeSamples, mx, my)} />
          ) : null}
          {referenceCurve && referenceCurve.length >= 2 ? (
            <polyline fill="none" stroke="#2563eb" strokeWidth={1.75} strokeDasharray="5 3" points={toPoints(referenceCurve, mx, my)} />
          ) : null}
          {unvisitedRuns.map((run, i) => (
            <polyline key={`u-${i}`} fill="none" stroke={propColor} strokeWidth={2} strokeDasharray="4 3" points={toPoints(run, mx, my)} />
          ))}
          {visitedRuns.map((run, i) => (
            <polyline key={`v-${i}`} fill="none" stroke={propColor} strokeWidth={2.25} points={toPoints(run, mx, my)} />
          ))}
          {anchors.map((a) => (
            <circle key={a.id} cx={mx(a.x)} cy={my(a.yObs)} r={dotRadius} fill={propColor} stroke="#ffffff" strokeWidth={1} />
          ))}
          <text x={padL - 4} y={padT + 8} textAnchor="end" fontSize="9" fill="currentColor">{yMax.toFixed(0)}</text>
          <text x={padL - 4} y={padT + plotH} textAnchor="end" fontSize="9" fill="currentColor">{yMin.toFixed(0)}</text>
          <text x={padL} y={H - 6} textAnchor="start" fontSize="9" fill="currentColor">{xMin.toFixed(0)}</text>
          <text x={padL + plotW} y={H - 6} textAnchor="end" fontSize="9" fill="currentColor">{xMax.toFixed(0)}</text>
        </svg>
      </div>

      {sameUnit ? (
        <div>
          <div className="small muted" style={{ marginBottom: 4 }}>
            {tr("Abweichung (unter 0: Anzeige zeigt mehr an als der korrigierte Wert)")}
          </div>
          <svg viewBox={`0 0 ${W} ${H}`} style={{ width: "100%", maxWidth: 520, height: "auto", display: "block" }}>
            <rect x={padL} y={padT} width={plotW} height={plotH} fill="var(--surface-2, #f8fafc)" stroke="var(--border, #cbd5e1)" />
            <line x1={padL} y1={mDev(0)} x2={padL + plotW} y2={mDev(0)} stroke="#94a3b8" strokeDasharray="3 3" strokeWidth={1} />
            {tRange ? (
              <>
                <line x1={mx(tRange[0])} y1={padT} x2={mx(tRange[0])} y2={padT + plotH} stroke="#94a3b8" strokeDasharray="2 3" strokeWidth={1} />
                <line x1={mx(tRange[1])} y1={padT} x2={mx(tRange[1])} y2={padT + plotH} stroke="#94a3b8" strokeDasharray="2 3" strokeWidth={1} />
              </>
            ) : null}
            {activeDevSamples.length >= 2 ? (
              <polyline fill="none" stroke="#475569" strokeWidth={1.75} points={toPoints(activeDevSamples, mx, mDev)} />
            ) : null}
            {refDevSamples.length >= 2 ? (
              <polyline fill="none" stroke="#2563eb" strokeWidth={1.75} strokeDasharray="5 3" points={toPoints(refDevSamples, mx, mDev)} />
            ) : null}
            {propDevSamples.length >= 2 ? (
              <polyline fill="none" stroke={propColor} strokeWidth={2.25} points={toPoints(propDevSamples, mx, mDev)} />
            ) : null}
            <text x={padL - 4} y={padT + 8} textAnchor="end" fontSize="9" fill="currentColor">+10%</text>
            <text x={padL - 4} y={mDev(0) + 3} textAnchor="end" fontSize="9" fill="currentColor">0%</text>
            <text x={padL - 4} y={padT + plotH} textAnchor="end" fontSize="9" fill="currentColor">-35%</text>
            <text x={padL} y={H - 6} textAnchor="start" fontSize="9" fill="currentColor">{xMin.toFixed(0)}</text>
            <text x={padL + plotW} y={H - 6} textAnchor="end" fontSize="9" fill="currentColor">{xMax.toFixed(0)}</text>
          </svg>
        </div>
      ) : null}

      <div className="small muted" style={{ display: "flex", flexWrap: "wrap", gap: "12px" }}>
        {activeSamples.length >= 2 ? <span>--- {tr("Aktive Tabelle")}</span> : null}
        {proposal ? <span style={{ color: propColor }}>--- {tr("Vorschlag")} ({Math.round(proposal.reliability.score)}/100)</span> : null}
        {referenceCurve && referenceCurve.length >= 2 ? <span style={{ color: "#2563eb" }}>--- {tr("Referenzkurve")}</span> : null}
      </div>
    </div>
  );
}

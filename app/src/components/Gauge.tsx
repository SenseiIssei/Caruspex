// Round gauge with a smoothly trailing needle (GaugeWidget.cpp): a 240
// degree scale from bottom left to bottom right, ticks inside the arc, the
// value arc in the accent colour, amber outside the warn range.
//
// React draws the gauge when its value changes; the needle in between moves
// by setting four attributes directly, so six gauges on the start page do not
// mean three hundred renders a second. All needles share one clock
// (lib/clock.ts), and a step nobody would see is not drawn.
import { memo, useEffect, useLayoutEffect, useMemo, useRef } from "react";
import { onClock } from "../lib/clock";
import { localeNumber } from "../i18n";

const START = 210; // degrees, counter-clockwise from the x axis
const SWEEP = -240;
const TRAIL_MS = 450;
// Of the whole scale: less than a pixel or two on the arc.
const UNSEEN = 0.003;

function point(cx: number, cy: number, r: number, deg: number) {
  const a = (deg * Math.PI) / 180;
  return { x: cx + Math.cos(a) * r, y: cy - Math.sin(a) * r };
}

function arcPath(cx: number, cy: number, r: number, from: number, sweep: number): string {
  const a = point(cx, cy, r, from);
  const b = point(cx, cy, r, from + sweep);
  const large = Math.abs(sweep) > 180 ? 1 : 0;
  const clockwise = sweep < 0 ? 1 : 0;
  return `M ${a.x} ${a.y} A ${r} ${r} 0 ${large} ${clockwise} ${b.x} ${b.y}`;
}

/** What the number trails to. A value past the end of the scale is still told
 *  as it is; only the arc ends there. */
export const gaugeTarget = (value: number | null, lo: number): number => (value !== null && Number.isFinite(value) ? value : lo);

/** The part of the scale the arc covers, 0 to 1. */
export const gaugeFraction = (value: number, lo: number, hi: number): number => Math.max(0, Math.min(1, (value - lo) / (hi - lo)));

// Everything that only depends on the size.
function geometry(size: number) {
  const side = size;
  const thickness = Math.max(5, side * 0.045);
  const radius = side / 2 - thickness * 1.5;
  const cx = side / 2;
  const cy = side / 2 + thickness * 0.5;
  const ticks = Array.from({ length: 41 }, (_, i) => {
    const deg = START + (SWEEP * i) / 40;
    const major = i % 10 === 0;
    const a = point(cx, cy, radius - thickness * (major ? 1.55 : 1.25), deg);
    const b = point(cx, cy, radius - thickness * 0.95, deg);
    return { a, b, major };
  });
  return { side, thickness, radius, cx, cy, ticks, track: arcPath(cx, cy, radius, START, SWEEP) };
}

export const Gauge = memo(function Gauge({
  title,
  unit,
  min,
  max,
  value,
  decimals = 0,
  warnFrom,
  warnTo,
  size = 180,
}: {
  title: string;
  unit: string;
  min: number;
  max: number;
  // null while nothing is measured: grey, a short line.
  value: number | null;
  decimals?: number;
  warnFrom?: number;
  warnTo?: number;
  size?: number;
}) {
  const lo = min;
  const hi = max > min ? max : min + 1;
  const active = value !== null && Number.isFinite(value);
  const target = gaugeTarget(value, lo);
  const shownRef = useRef(target);
  const geo = useMemo(() => geometry(size), [size]);
  const { side, thickness, radius, cx, cy } = geo;

  const groupRef = useRef<SVGGElement>(null);
  const arcRef = useRef<SVGPathElement>(null);
  const textRef = useRef<SVGTextElement>(null);

  // Puts the needle at v: the value arc and the number.
  const paint = (v: number) => {
    const fraction = gaugeFraction(v, lo, hi);
    const group = groupRef.current;
    const show = active && fraction > 0.001;
    if (group) group.style.display = show ? "" : "none";
    if (show) {
      arcRef.current?.setAttribute("d", arcPath(cx, cy, radius, START, SWEEP * fraction));
    }
    if (textRef.current) textRef.current.textContent = active ? localeNumber(v, decimals) : "";
  };
  const paintRef = useRef(paint);
  paintRef.current = paint;

  // Every render draws the needle where it stands, before the screen shows it.
  useLayoutEffect(() => paint(shownRef.current));

  // The needle trails the value, ease out cubic.
  useEffect(() => {
    const from = shownRef.current;
    if (Math.abs(target - from) <= (hi - lo) * UNSEEN) {
      shownRef.current = target;
      paintRef.current(target);
      return;
    }
    const start = performance.now();
    return onClock((now) => {
      const t = Math.min(1, (now - start) / TRAIL_MS);
      const v = from + (target - from) * (1 - (1 - t) ** 3);
      if (t === 1 || Math.abs(v - shownRef.current) >= (hi - lo) * UNSEEN) {
        shownRef.current = v;
        paintRef.current(v);
      }
      return t < 1;
    });
  }, [target, lo, hi]);

  const titleSpace = 26;
  const hasWarn = warnFrom !== undefined && warnTo !== undefined && (warnFrom !== 0 || warnTo !== 0);
  const warning = active && hasWarn && (target < (warnFrom ?? -Infinity) || target > (warnTo ?? Infinity));

  return (
    <div className="gauge" style={{ width: size }} role="img" aria-label={`${title}: ${active ? `${localeNumber(value, decimals)} ${unit}` : "--"}`}>
      <svg width={size} height={side} viewBox={`0 0 ${side} ${side}`} aria-hidden>
        {geo.ticks.map((t, i) => (
          <line
            key={i}
            x1={t.a.x}
            y1={t.a.y}
            x2={t.b.x}
            y2={t.b.y}
            stroke="var(--border-bright)"
            strokeOpacity={t.major ? 0.9 : 0.5}
            strokeWidth={t.major ? 1.4 : 1}
          />
        ))}
        <path d={geo.track} fill="none" stroke="var(--track)" strokeWidth={thickness} strokeLinecap="round" />
        <g ref={groupRef}>
          <path ref={arcRef} fill="none" stroke={warning ? "var(--warn)" : "var(--accent)"} strokeWidth={thickness} strokeLinecap="round" />
        </g>
        <text
          ref={textRef}
          x={cx}
          y={cy + side * 0.04}
          textAnchor="middle"
          className="gauge-value"
          style={{ fontSize: Math.max(16, side * 0.17), fill: active ? "var(--text)" : "var(--text-faint)" }}
        />
        {active ? null : <rect x={cx - side * 0.07} y={cy - side * 0.03} width={side * 0.14} height={3} rx={1.5} fill="var(--border-bright)" />}
        <text x={cx} y={cy + side * 0.15} textAnchor="middle" className="gauge-unit" style={{ fontSize: Math.max(11, side * 0.07) }}>
          {unit}
        </text>
      </svg>
      <div className="gauge-title" style={{ minHeight: titleSpace }}>
        {title}
      </div>
    </div>
  );
});

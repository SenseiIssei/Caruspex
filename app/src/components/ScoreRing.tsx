// The big health ring: an arc that fills up to the score, the number counting
// up in the middle. While something is read the arc turns into a spinner; at
// rest nothing moves.
import { useEffect, useRef, useState } from "react";
import { Value } from "./ui";
import { healthColor, toCss, useThemeVersion } from "../lib/theme";

export function ScoreRing({
  score,
  caption,
  subcaption,
  busy,
  size = 240,
}: {
  // 0..100, or a negative number for "not known yet".
  score: number;
  caption: string;
  subcaption?: string;
  busy?: boolean;
  size?: number;
}) {
  useThemeVersion();
  const [shown, setShown] = useState(score >= 0 ? 0 : 0);
  const shownRef = useRef(0);

  // Count up from the previous value, 1.4 s, ease out cubic.
  useEffect(() => {
    if (score < 0) {
      shownRef.current = 0;
      setShown(0);
      return;
    }
    const from = shownRef.current;
    const start = performance.now();
    let frame = 0;
    const step = (now: number) => {
      const t = Math.min(1, (now - start) / 1400);
      const eased = 1 - (1 - t) ** 3;
      const v = from + (score - from) * eased;
      shownRef.current = v;
      setShown(v);
      if (t < 1) frame = requestAnimationFrame(step);
    };
    frame = requestAnimationFrame(step);
    return () => cancelAnimationFrame(frame);
  }, [score]);

  const known = score >= 0;
  const fraction = known ? Math.max(0, Math.min(1, shown / 100)) : 0;
  const tone = known ? healthColor(fraction) : null;
  const toneCss = tone ? toCss(tone) : "var(--accent)";

  const c = size / 2;
  const thickness = Math.max(7, size * 0.04);
  const radius = size / 2 - 14 - thickness / 2;
  const circumference = 2 * Math.PI * radius;
  return (
    <div
      className={busy ? "score-ring busy" : "score-ring"}
      style={{ width: size, height: size }}
      role="img"
      aria-label={[known ? `${Math.round(score)} / 100` : "--", caption, subcaption].filter(Boolean).join(", ")}
    >
      <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} aria-hidden>
        <circle cx={c} cy={c} r={radius} fill="none" stroke="var(--track)" strokeWidth={thickness} />
        {busy ? (
          <g className="score-spin" style={{ transformOrigin: `${c}px ${c}px` }}>
            <circle
              cx={c}
              cy={c}
              r={radius}
              fill="none"
              stroke="var(--accent)"
              strokeWidth={thickness}
              strokeLinecap="round"
              strokeDasharray={`${circumference * 0.25} ${circumference}`}
            />
          </g>
        ) : known && fraction > 0 ? (
          <circle
            cx={c}
            cy={c}
            r={radius}
            fill="none"
            stroke={toneCss}
            strokeWidth={thickness}
            strokeLinecap="round"
            strokeDasharray={`${circumference * fraction} ${circumference}`}
            transform={`rotate(-90 ${c} ${c})`}
          />
        ) : null}
      </svg>
      <div className="score-text">
        <div className="score-number" style={{ fontSize: Math.max(30, size * 0.22) }}>
          {known ? Math.round(shown) : <Value />}
        </div>
        <div className="score-caption" style={{ fontSize: Math.max(13, size * 0.058) }}>
          {caption}
        </div>
        {subcaption ? (
          <div className="score-subcaption" style={{ fontSize: Math.max(11, size * 0.045) }}>
            {subcaption}
          </div>
        ) : null}
      </div>
    </div>
  );
}

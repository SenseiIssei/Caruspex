// Curves and outlines the body is drawn with: straight strokes through a
// few points with softened corners, and closed outlines with round corners
// that know the distance to their edge.

export type Point = [number, number];
export type Curve = (t: number) => number;

// A stroke through points (sorted by their first value) whose corners are
// rounded over about the width `soft`: straight stretches stay straight, no
// overshoot, and the bend runs out evenly, so reflections flow over it.
// A third value on a point sets the softness there.
export function stroke(points: ([number, number] | [number, number, number])[], soft: number): Curve {
  const n = points.length;
  const xs = points.map((p) => p[0]);
  const ys = points.map((p) => p[1]);
  const line = (x: number) => {
    let i = 0;
    while (i < n - 2 && x > xs[i + 1]!) i++;
    const d = xs[i + 1]! - xs[i]!;
    return d < 1e-9 ? ys[i + 1]! : ys[i]! + ((ys[i + 1]! - ys[i]!) * (x - xs[i]!)) / d;
  };
  const width = (x: number) => {
    let i = 0;
    while (i < n - 2 && x > xs[i + 1]!) i++;
    const a = points[i]![2] ?? soft;
    const b = points[i + 1]![2] ?? soft;
    const t = Math.min(1, Math.max(0, (x - xs[i]!) / Math.max(1e-9, xs[i + 1]! - xs[i]!)));
    return a + (b - a) * t;
  };
  const lo = xs[0]! - soft * 2;
  const hi = xs[n - 1]! + soft * 2;
  const N = 400;
  const step = (hi - lo) / N;
  const v = new Float64Array(N + 1);
  const K = 12;
  for (let i = 0; i <= N; i++) {
    const x = lo + i * step;
    const w = width(x);
    let sum = 0;
    let total = 0;
    for (let k = -K; k <= K; k++) {
      const q = k / (K + 1);
      const weight = (1 - q * q) ** 2;
      sum += weight * line(x + q * w);
      total += weight;
    }
    v[i] = sum / total;
  }
  const m = new Float64Array(N + 1);
  for (let i = 0; i <= N; i++) m[i] = (v[Math.min(N, i + 1)]! - v[Math.max(0, i - 1)]!) / (Math.min(N, i + 1) - Math.max(0, i - 1));
  return (x) => {
    const s = (x - lo) / step;
    if (s <= 0) return v[0]! + m[0]! * s;
    if (s >= N) return v[N]! + m[N]! * (s - N);
    const i = Math.floor(s);
    const t = s - i;
    const t2 = t * t;
    const t3 = t2 * t;
    return (2 * t3 - 3 * t2 + 1) * v[i]! + (t3 - 2 * t2 + t) * m[i]! + (3 * t2 - 2 * t3) * v[i + 1]! + (t3 - t2) * m[i + 1]!;
  };
}

// The larger (smaller) of two values with a rounded corner between them.
export function smax(a: number, b: number, k: number): number {
  const h = k - Math.abs(a - b);
  const m = a > b ? a : b;
  return h > 0 ? m + (h * h * h) / (6 * k * k) : m;
}
export const smin = (a: number, b: number, k: number) => -smax(-a, -b, k);

export const step01 = (a: number, b: number, x: number) => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

// A closed outline: points with the radius of their corner (a third value,
// or the default), turned into a dense polygon.
export function outline(points: ([number, number] | [number, number, number])[], radius: number): Point[] {
  const out: Point[] = [];
  const n = points.length;
  for (let i = 0; i < n; i++) {
    const p = points[(i + n - 1) % n]!;
    const q = points[i]!;
    const r = points[(i + 1) % n]!;
    const a: Point = [p[0] - q[0], p[1] - q[1]];
    const b: Point = [r[0] - q[0], r[1] - q[1]];
    const la = Math.hypot(...a) || 1;
    const lb = Math.hypot(...b) || 1;
    const cos = (a[0] * b[0] + a[1] * b[1]) / (la * lb);
    const half = Math.acos(Math.min(1, Math.max(-1, cos))) / 2;
    const want = q[2] ?? radius;
    const t = Math.min(want / Math.max(1e-6, Math.tan(half)), la * 0.49, lb * 0.49);
    if (t < 1e-5 || half > 1.565) {
      out.push([q[0], q[1]]);
      continue;
    }
    const s: Point = [q[0] + (a[0] / la) * t, q[1] + (a[1] / la) * t];
    const e: Point = [q[0] + (b[0] / lb) * t, q[1] + (b[1] / lb) * t];
    // An arc drawn as a rational curve through the corner.
    const w = Math.sin(half);
    const turn = Math.PI - 2 * half;
    const k = Math.max(2, Math.ceil(turn / 0.22));
    for (let j = 0; j <= k; j++) {
      const u = j / k;
      const c0 = (1 - u) * (1 - u);
      const c1 = 2 * w * u * (1 - u);
      const c2 = u * u;
      const d = c0 + c1 + c2;
      out.push([(c0 * s[0] + c1 * q[0] + c2 * e[0]) / d, (c0 * s[1] + c1 * q[1] + c2 * e[1]) / d]);
    }
  }
  return out;
}

// The distance to a closed outline, negative inside. Far from it only a
// rough one, which is all a cut needs.
export function distanceTo(poly: Point[]): (x: number, y: number) => number {
  const n = poly.length;
  const px = Float64Array.from(poly, (p) => p[0]);
  const py = Float64Array.from(poly, (p) => p[1]);
  const x0 = Math.min(...px);
  const x1 = Math.max(...px);
  const y0 = Math.min(...py);
  const y1 = Math.max(...py);
  return (x, y) => {
    const bx = Math.max(x0 - x, x - x1);
    const by = Math.max(y0 - y, y - y1);
    if (bx > 0.06 || by > 0.06) return Math.max(bx, by);
    let best = 1e9;
    let inside = false;
    for (let i = 0, j = n - 1; i < n; j = i++) {
      const ex = px[j]! - px[i]!;
      const ey = py[j]! - py[i]!;
      const wx = x - px[i]!;
      const wy = y - py[i]!;
      const l = ex * ex + ey * ey;
      const t = l > 0 ? Math.min(1, Math.max(0, (wx * ex + wy * ey) / l)) : 0;
      const dx = wx - ex * t;
      const dy = wy - ey * t;
      const d = dx * dx + dy * dy;
      if (d < best) best = d;
      if (py[i]! > y !== py[j]! > y && x < (ex * wy) / ey + px[i]!) inside = !inside;
    }
    return inside ? -Math.sqrt(best) : Math.sqrt(best);
  };
}

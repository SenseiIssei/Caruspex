// Where the labels of the X-ray view go: not on the car but beside it, in a
// column left and right (above and below on a narrow screen), each with a
// fine line to its part. Pure numbers, so it can be tested without a page.

export interface LabelBox {
  id: string;
  // Where it points, and its size, in pixels.
  ax: number;
  ay: number;
  w: number;
  h: number;
  // The dock it had in the last picture: it changes sides only when its part
  // is clearly on the other one, so labels do not flicker while turning.
  dock?: Dock;
}

export type Dock = "left" | "right" | "top" | "bottom";

export interface Rect {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
}

export interface LabelSpot {
  id: string;
  dock: Dock;
  // The top left corner.
  x: number;
  y: number;
}

const GAP = 6;
const AWAY = 26;
const NARROW = 620;

// The outline of the car: its convex hull, anticlockwise, and its box.
export interface Silhouette extends Rect {
  points: [number, number][];
}

export function silhouette(points: [number, number][]): Silhouette {
  const box = { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
  for (const [x, y] of points) {
    box.x0 = Math.min(box.x0, x);
    box.x1 = Math.max(box.x1, x);
    box.y0 = Math.min(box.y0, y);
    box.y1 = Math.max(box.y1, y);
  }
  const sorted = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const half = (list: [number, number][]) => {
    const out: [number, number][] = [];
    for (const p of list) {
      while (out.length > 1) {
        const [ax, ay] = out[out.length - 2]!;
        const [bx, by] = out[out.length - 1]!;
        if ((bx - ax) * (p[1] - ay) - (by - ay) * (p[0] - ax) > 0) break;
        out.pop();
      }
      out.push(p);
    }
    out.pop();
    return out;
  };
  return { ...box, points: [...half(sorted), ...half(sorted.reverse())] };
}

// How far the outline reaches to a side between two heights; null where it
// does not reach at all.
function reach(car: Silhouette, y0: number, y1: number, right: boolean): number | null {
  let far: number | null = null;
  const take = (x: number) => {
    far = far === null ? x : right ? Math.max(far, x) : Math.min(far, x);
  };
  const n = car.points.length;
  for (let i = 0; i < n; i++) {
    const [ax, ay] = car.points[i]!;
    const [bx, by] = car.points[(i + 1) % n]!;
    if (ay >= y0 && ay <= y1) take(ax);
    for (const y of [y0, y1]) if ((ay < y && by > y) || (ay > y && by < y)) take(ax + ((bx - ax) * (y - ay)) / (by - ay));
  }
  return far;
}

// car: the car's outline on the screen; room: the free part of the view.
export function placeAround(labels: LabelBox[], car: Silhouette, room: Rect): LabelSpot[] {
  if (labels.length === 0) return [];
  return room.x1 - room.x0 < NARROW ? rows(labels, car, room) : columns(labels, car, room);
}

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

function split(labels: LabelBox[], a: Dock, b: Dock, value: (l: LabelBox) => number, middle: number, slack: number): [LabelBox[], LabelBox[]] {
  const first: LabelBox[] = [];
  const second: LabelBox[] = [];
  for (const l of labels) {
    const at = value(l) - middle;
    const dock = l.dock === a ? (at > slack ? b : a) : l.dock === b ? (at < -slack ? a : b) : at < 0 ? a : b;
    (dock === a ? first : second).push(l);
  }
  // Neither side takes all of a long list.
  const most = Math.max(3, Math.ceil(labels.length * 0.65));
  const order = (x: LabelBox, y: LabelBox) => value(x) - value(y) || (x.id < y.id ? -1 : 1);
  first.sort(order);
  second.sort(order);
  while (first.length > most) second.unshift(first.pop()!);
  while (second.length > most) first.push(second.shift()!);
  return [first, second];
}

function columns(labels: LabelBox[], car: Silhouette, room: Rect): LabelSpot[] {
  const [left, right] = split(labels, "left", "right", (l) => l.ax, (car.x0 + car.x1) / 2, (car.x1 - car.x0) * 0.06);
  const out: LabelSpot[] = [];
  for (const [list, dock] of [[left, "left"], [right, "right"]] as const) {
    if (list.length === 0) continue;
    list.sort((a, b) => a.ay - b.ay || (a.id < b.id ? -1 : 1));
    const right = dock === "right";
    const wide = Math.max(...list.map((l) => l.w));
    // The heights at which the car leaves no room for them beside it.
    const edge = right ? room.x1 - wide - 8 : room.x0 + wide + 8;
    let from = Infinity;
    let to = -Infinity;
    for (let y = room.y0; y < room.y1; y += 6) {
      const x = reach(car, y, y + 6, right);
      if (x !== null && (right ? x > edge : x < edge)) {
        from = Math.min(from, y);
        to = Math.max(to, y + 6);
      }
    }
    const items = list.map((l) => ({ want: l.ay - l.h / 2, size: l.h }));
    const ys = from > to ? spread(items, room.y0, room.y1) : around(items, room.y0, from - 4, to + 4, room.y1);
    list.forEach((l, i) => {
      // As near as the car lets them at this height, at most at the edge.
      const near = reach(car, ys[i]! - 10, ys[i]! + l.h + 10, right) ?? (right ? car.x1 : car.x0);
      const x = right ? Math.max(near + AWAY, car.x1 - 40) : Math.min(near - AWAY, car.x0 + 40) - l.w;
      out.push({ id: l.id, dock, x: clamp(x, room.x0, Math.max(room.x0, room.x1 - l.w)), y: ys[i]! });
    });
  }
  return out;
}

// Above and below a stretch that is taken, each to the side it is nearer to
// as far as there is room; if there is none left, over it all the same.
function around(items: { want: number; size: number }[], y0: number, from: number, to: number, y1: number): number[] {
  const need = (list: { size: number }[]) => list.reduce((sum, it) => sum + it.size + GAP, -GAP);
  const middle = (from + to) / 2;
  let cut = items.filter((it) => it.want + it.size / 2 < middle).length;
  while (cut > 0 && need(items.slice(0, cut)) > from - y0) cut--;
  while (cut < items.length && need(items.slice(cut)) > y1 - to && need(items.slice(0, cut + 1)) <= from - y0) cut++;
  if (need(items.slice(cut)) > y1 - to) return spread(items, y0, y1);
  return [...spread(items.slice(0, cut), y0, from), ...spread(items.slice(cut), to, y1)];
}

// Keeps the order, moves apart what would overlap, and stays inside.
export function spread(items: { want: number; size: number }[], from: number, to: number): number[] {
  const out: number[] = [];
  let y = from;
  for (const it of items) {
    y = Math.max(y, it.want);
    out.push(y);
    y += it.size + GAP;
  }
  let end = to;
  for (let i = items.length - 1; i >= 0; i--) {
    if (out[i]! + items[i]!.size > end) out[i] = end - items[i]!.size;
    end = out[i]! - GAP;
  }
  // More than fits: they run on from the top.
  if (out.length > 0 && out[0]! < from) {
    y = from;
    items.forEach((it, i) => {
      out[i] = y;
      y += it.size + GAP;
    });
  }
  return out;
}

function rows(labels: LabelBox[], car: Rect, room: Rect): LabelSpot[] {
  const [top, bottom] = split(labels, "top", "bottom", (l) => l.ay, (car.y0 + car.y1) / 2, (car.y1 - car.y0) * 0.08);
  const out: LabelSpot[] = [];
  for (const [list, dock] of [[top, "top"], [bottom, "bottom"]] as const) {
    list.sort((a, b) => a.ax - b.ax || (a.id < b.id ? -1 : 1));
    // Lines of labels, as many beside each other as fit.
    const lines: LabelBox[][] = [];
    const wide: number[] = [];
    for (const l of list) {
      const i = lines.length - 1;
      if (i >= 0 && wide[i]! + GAP + l.w <= room.x1 - room.x0) {
        lines[i]!.push(l);
        wide[i]! += GAP + l.w;
      } else {
        lines.push([l]);
        wide.push(l.w);
      }
    }
    const tall = Math.max(0, ...list.map((l) => l.h)) + GAP;
    const total = tall * lines.length;
    const y0 = dock === "top" ? Math.max(room.y0, car.y0 - 16 - total) : Math.min(room.y1 - total, car.y1 + 16);
    lines.forEach((line, i) => {
      const xs = spread(line.map((l) => ({ want: l.ax - l.w / 2, size: l.w })), room.x0, room.x1);
      line.forEach((l, k) => out.push({ id: l.id, dock, x: xs[k]!, y: y0 + i * tall }));
    });
  }
  return out;
}

// The line from a label to its part: out of the label, then straight there.
export function leader(spot: { dock: Dock; x: number; y: number }, w: number, h: number, ax: number, ay: number): string {
  const n = (v: number) => v.toFixed(1);
  if (spot.dock === "left" || spot.dock === "right") {
    const y = spot.y + h / 2;
    const x = spot.dock === "left" ? spot.x + w : spot.x;
    const knee = x + (spot.dock === "left" ? 14 : -14);
    return `M${n(x)} ${n(y)}H${n(knee)}L${n(ax)} ${n(ay)}`;
  }
  const x = clamp(ax, spot.x + 8, spot.x + w - 8);
  const y = spot.dock === "top" ? spot.y + h : spot.y;
  return `M${n(x)} ${n(y)}L${n(ax)} ${n(ay)}`;
}

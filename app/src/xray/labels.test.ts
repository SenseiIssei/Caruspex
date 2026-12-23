import { describe, expect, it } from "vitest";
import { leader, placeAround, silhouette, spread, type LabelBox, type Rect } from "./labels";

const block = (x0: number, y0: number, x1: number, y1: number) => silhouette([[x0, y0], [x1, y0], [x1, y1], [x0, y1], [(x0 + x1) / 2, y0]]);
const car = block(300, 200, 900, 520);
const room: Rect = { x0: 14, y0: 60, x1: 1186, y1: 640 };
const box = (id: string, ax: number, ay: number): LabelBox => ({ id, ax, ay, w: 150, h: 24 });
const overlap = (a: Rect, b: Rect) => a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1;

describe("the labels beside the car", () => {
  const many = Array.from({ length: 12 }, (_, i) => box(`l${i}`, 320 + ((i * 197) % 560), 230 + ((i * 71) % 260)));

  it("never lie on the car or on each other", () => {
    const spots = placeAround(many, car, room);
    expect(spots).toHaveLength(many.length);
    const rects = spots.map((s) => ({ x0: s.x, y0: s.y, x1: s.x + 150, y1: s.y + 24 }));
    rects.forEach((r, i) => {
      expect(overlap(r, car)).toBe(false);
      expect(r.x0).toBeGreaterThanOrEqual(room.x0);
      expect(r.x1).toBeLessThanOrEqual(room.x1);
      expect(r.y0).toBeGreaterThanOrEqual(room.y0);
      expect(r.y1).toBeLessThanOrEqual(room.y1);
      for (let k = 0; k < i; k++) expect(overlap(r, rects[k]!)).toBe(false);
    });
  });

  it("stand above and below it on a phone", () => {
    const small: Rect = { x0: 10, y0: 60, x1: 365, y1: 520 };
    const phone = block(20, 220, 355, 360);
    const spots = placeAround(many.slice(0, 5).map((l) => ({ ...l, ax: l.ax / 3, ay: 220 + (l.ay % 140) })), phone, small);
    for (const s of spots) {
      expect(["top", "bottom"]).toContain(s.dock);
      expect(overlap({ x0: s.x, y0: s.y, x1: s.x + 150, y1: s.y + 24 }, phone)).toBe(false);
    }
  });

  it("use the free corners where the car reaches to the edge", () => {
    // Seen from an angle: high on the left, low on the right.
    const slanted = silhouette([[60, 150], [500, 100], [1160, 380], [1150, 600], [700, 610], [70, 300]]);
    const spots = placeAround(many.slice(0, 7), slanted, room);
    const right = spots.filter((s) => s.dock === "right");
    expect(right.length).toBeGreaterThan(1);
    // The edge of the car at the right end of the view starts at about 315.
    for (const s of right) expect(s.y + 24 < 325 || s.y > 600).toBe(true);
  });

  it("keep their side until the part is clearly on the other one", () => {
    const near = { ...box("a", 610, 300), dock: "left" as const };
    expect(placeAround([near], car, room)[0]!.dock).toBe("left");
    expect(placeAround([{ ...near, ax: 700 }], car, room)[0]!.dock).toBe("right");
  });

  it("keep the order of their parts and move only as far as needed", () => {
    expect(spread([{ want: 100, size: 20 }, { want: 105, size: 20 }, { want: 300, size: 20 }], 0, 400)).toEqual([100, 126, 300]);
    expect(spread([{ want: 390, size: 20 }, { want: 395, size: 20 }], 0, 400)).toEqual([354, 380]);
  });

  it("are tied to their part by a line", () => {
    expect(leader({ dock: "left", x: 10, y: 20 }, 100, 20, 400, 200)).toBe("M110.0 30.0H124.0L400.0 200.0");
  });
});

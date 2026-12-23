import { describe, expect, it } from "vitest";
import { F, Kit, belt, circle, gear } from "./kit";

// The volume a closed piece encloses; positive when its faces look outwards.
function volume(build: (k: Kit) => void): number {
  const k = new Kit(1);
  build(k);
  const g = k.build();
  const p = g.getAttribute("position").array;
  const i = g.index!.array;
  let v = 0;
  for (let t = 0; t < i.length; t += 3) {
    const [a, b, c] = [i[t]! * 3, i[t + 1]! * 3, i[t + 2]! * 3];
    v += (p[a]! * (p[b + 1]! * p[c + 2]! - p[b + 2]! * p[c + 1]!) - p[a + 1]! * (p[b]! * p[c + 2]! - p[b + 2]! * p[c]!) + p[a + 2]! * (p[b]! * p[c + 1]! - p[b + 1]! * p[c]!)) / 6;
  }
  return v;
}

// The share of triangles whose stored normals agree with their winding.
function agreeing(build: (k: Kit) => void): number {
  const k = new Kit(1);
  build(k);
  const g = k.build();
  const p = g.getAttribute("position");
  const n = g.getAttribute("normal");
  const i = g.index!.array;
  let good = 0;
  let all = 0;
  for (let t = 0; t < i.length; t += 3) {
    const v = [i[t]!, i[t + 1]!, i[t + 2]!];
    const [ax, ay, az] = [p.getX(v[1]!) - p.getX(v[0]!), p.getY(v[1]!) - p.getY(v[0]!), p.getZ(v[1]!) - p.getZ(v[0]!)];
    const [bx, by, bz] = [p.getX(v[2]!) - p.getX(v[0]!), p.getY(v[2]!) - p.getY(v[0]!), p.getZ(v[2]!) - p.getZ(v[0]!)];
    const c = [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx];
    if (Math.hypot(...c) < 1e-12) continue;
    all++;
    if (c[0]! * n.getX(v[0]!) + c[1]! * n.getY(v[0]!) + c[2]! * n.getZ(v[0]!) > 0) good++;
  }
  return good / all;
}

const pieces: [string, (k: Kit) => void, number][] = [
  ["box", (k) => k.box(0.2, 0.1, 0.3, 0.01), 0.006],
  ["sharp box", (k) => k.box(0.2, 0.1, 0.3, 0), 0.006],
  ["cylinder x", (k) => k.cyl(0.1, 0.2, "x"), Math.PI * 0.002],
  ["cylinder y", (k) => k.cyl(0.1, 0.2, "y"), Math.PI * 0.002],
  ["cylinder z", (k) => k.cyl(0.1, 0.2, "z"), Math.PI * 0.002],
  ["ring", (k) => k.ring(0.1, 0.05, 0.2, "z"), Math.PI * 0.0015],
  ["plate z", (k) => k.plate(circle(0.1), 0.02, "z"), Math.PI * 0.0002],
  ["plate x", (k) => k.plate(circle(0.1), 0.02, "x"), Math.PI * 0.0002],
  ["plate y", (k) => k.plate(circle(0.1), 0.02, "y"), Math.PI * 0.0002],
  ["tube", (k) => k.tube([[0, 0, 0], [0.2, 0, 0], [0.2, 0.2, 0]], 0.02), Math.PI * 0.0004 * 0.37],
  ["mirrored box", (k) => k.with([0, 0, 0], () => k.box(0.2, 0.1, 0.3, 0.01), [0, 0, 0], [1, 1, -1]), 0.006],
  ["torus", (k) => k.torus(0.1, 0.02, "x"), 2 * Math.PI * Math.PI * 0.1 * 0.0004],
];

describe("kit", () => {
  for (const [name, build, want] of pieces) {
    it(`${name}: closed, facing outwards, the right size`, () => {
      const v = volume(build);
      expect(v).toBeGreaterThan(want * 0.88);
      expect(v).toBeLessThan(want * 1.04);
      expect(agreeing(build)).toBeGreaterThan(0.99);
    });
  }

  it("keeps the surface of every piece", () => {
    const k = new Kit(1);
    k.finish(F.Copper).box(0.1, 0.1, 0.1);
    k.with([1, 0, 0], () => k.finish(F.Rubber).cyl(0.1, 0.1));
    k.box(0.1, 0.1, 0.1);
    const a = k.build().getAttribute("aFinish");
    const seen = new Set(Array.from({ length: a.count }, (_, i) => a.getX(i)));
    expect([...seen].sort()).toEqual([F.Rubber, F.Copper].sort());
    expect(a.getX(a.count - 1)).toBe(F.Copper);
  });

  it("draws gears and belts as closed outlines", () => {
    expect(gear(0.1, 0.01, 20)).toHaveLength(100);
    const loop = belt([[0, 0, 0.05], [0.3, 0, 0.03]]);
    for (const [x, y] of loop) expect(Math.min(Math.abs(Math.hypot(x, y) - 0.05), Math.abs(Math.hypot(x - 0.3, y) - 0.03))).toBeLessThan(1e-9);
  });
});

import { describe, expect, it, vi } from "vitest";
import { layoutOf } from "../../../../bench/car";
import catalog from "../../../api/mock/data/catalog.json";
import type { CarLayout } from "../../layout";
import { bodyOf } from "../build";
import { bodyInput } from "../input";
import type { BodyPanel, Finish } from "../panels";
import { openEdges, type Mesh } from "../closed";
import { buffersOf, buildHeavy, packHeavy, type HeavyModel } from ".";

// Every form as it is meshed, before it is cut; kept only while a test asks,
// they are large.
const kept = vi.hoisted((): { forms: Mesh[] | null } => ({ forms: null }));
vi.mock("./skin", async (original) => {
  const real = await original<typeof import("./skin")>();
  return {
    ...real,
    skinOf: (...args: Parameters<typeof real.skinOf>) => {
      const skin = real.skinOf(...args);
      kept.forms?.push({ tri: [...skin.tri], pos: [...skin.pos] });
      return skin;
    },
  };
});

const data = catalog as unknown as { generations: (string | number)[][]; measured: Record<string, unknown> };

// A truck of a size the catalog does not have.
function sized(car: string, size: [number, number, number]): CarLayout {
  const id = car.split("|").slice(0, 3).join("|");
  const before = data.measured[id];
  data.measured[id] = [...size, 0, 0, 0, "", ""];
  try {
    return layoutOf({ car });
  } finally {
    if (before) data.measured[id] = before;
    else delete data.measured[id];
  }
}

const KINDS: [string, () => CarLayout][] = [
  ["tractor", () => layoutOf({ car: "MAN|TGX|II" })],
  ["rigid truck", () => layoutOf({ car: "MAN|TGS|II" })],
  ["small truck", () => sized("MAN|TGX|II|rigid", [8200, 2300, 2900])],
  ["light truck", () => layoutOf({ car: "Fuso|Canter|FE5/FE6" })],
  ["tiny truck", () => layoutOf({ car: "Multicar|M21|I" })],
  ["low bonneted truck", () => layoutOf({ car: "IFA|H 3 A|I" })],
  ["small bus", () => layoutOf({ car: "Hino|Liesse|I" })],
  ["bonneted tractor", () => layoutOf({ car: "Freightliner|Cascadia|II" })],
  ["bonneted rigid truck", () => layoutOf({ car: "Freightliner|Cascadia|II|rigid" })],
  ["city bus", () => layoutOf({ car: "MAN|TGX|II|citybus" })],
  ["coach", () => layoutOf({ car: "MAN|TGX|II|coach" })],
];

const triangles = (m: HeavyModel) => [...m.panels, ...m.left, ...m.right].reduce((n, p) => n + p.index.length / 3, 0) + Object.values(m.fit).reduce((n, k) => n + k.triangles, 0);

function check(name: string, layout: CarLayout, panels: BodyPanel[]): void {
  const { hull } = layout;
  let outwards = 0;
  let all = 0;
  for (const { position: q, normal, index } of panels) {
    expect(index.length % 3).toBe(0);
    expect(q.length).toBe(normal.length);
    for (let i = 0; i < q.length; i += 3) {
      const [x, y, z] = [q[i]!, q[i + 1]!, q[i + 2]!];
      if (!(x > hull.rear - 0.05 && x < hull.front + 0.05 && y > 0.05 && y < hull.height + 0.03 && z > -0.02 && z < hull.width / 2 + 0.04)) {
        throw new Error(`${name}: a panel at ${x.toFixed(3)} ${y.toFixed(3)} ${z.toFixed(3)} outside its size`);
      }
    }
    for (let i = 0; i < index.length; i += 3) {
      const [a, b, c] = [index[i]! * 3, index[i + 1]! * 3, index[i + 2]! * 3];
      const u = [q[b]! - q[a]!, q[b + 1]! - q[a + 1]!, q[b + 2]! - q[a + 2]!] as const;
      const v = [q[c]! - q[a]!, q[c + 1]! - q[a + 1]!, q[c + 2]! - q[a + 2]!] as const;
      const n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]] as const;
      all++;
      // Across a sharp edge a triangle stands square to the normal of its corner: neither way.
      if (n[0] * normal[a]! + n[1] * normal[a + 1]! + n[2] * normal[a + 2]! >= -0.05 * Math.hypot(...n)) outwards++;
    }
  }
  expect(outwards / all, `${name}: panels facing outwards`).toBeGreaterThan(0.985);
}

describe("the body of a heavy vehicle", () => {
  it.each(KINDS)("%s: inside its size, facing outwards, with everything it needs", (name, make) => {
    const layout = make();
    const input = bodyInput(layout);
    const forms: Mesh[] = (kept.forms = []);
    const model = buildHeavy(input);
    kept.forms = null;
    // The cab, bonnet or bus; the sheets beside a tractor are open.
    expect(openEdges(forms[0]!), "holes").toBe(0);
    check(name, layout, [...model.panels, ...model.left, ...model.right]);
    const finishes = new Set(model.panels.map((p) => p.finish));
    const bus = name.endsWith("bus") || name === "coach";
    for (const f of ["paint", "glass", "trim", "lamp", "opening", ...(bus ? ["taillamp"] : [])] as Finish[]) expect(finishes.has(f), f).toBe(true);
    // Only a bus has a side with doors and one without.
    expect(model.left.length > 0 && model.right.length > 0).toBe(bus);
    const fine = triangles(model);
    expect(fine).toBeGreaterThan(40000);
    expect(fine).toBeLessThan(180000);
    expect(triangles(buildHeavy(input, 0.022))).toBeLessThan(fine * 0.75);
  }, 60000);

  it.each(KINDS)("%s: its fittings are near it", (_name, make) => {
    const layout = make();
    const { hull } = layout;
    const { fittings } = packHeavy(buildHeavy(bodyInput(layout), 0.022)).heavy;
    for (const [key, { position: q, index }] of Object.entries(fittings)) {
      const points = q.length / 3;
      for (const i of index) if (i >= points) throw new Error(`${key}: a triangle without its point`);
      for (let i = 0; i < q.length; i += 3) {
        const [x, y, z] = [q[i]!, q[i + 1]!, q[i + 2]!];
        // Mirrors stand out at the sides, those of a coach in front as well.
        if (!(x > hull.rear - 0.35 && x < hull.front + 0.45 && y > 0.05 && y < hull.height + 0.06 && Math.abs(z) < hull.width / 2 + 0.4)) {
          throw new Error(`${key}: a fitting at ${x.toFixed(3)} ${y.toFixed(3)} ${z.toFixed(3)}`);
        }
      }
    }
  }, 60000);

  // A pillar is narrower than the first mesh.
  it("keeps every pillar of a bus", () => {
    for (const kind of ["citybus", "coach"]) {
      const layout = layoutOf({ car: `MAN|TGX|II|${kind}` });
      const input = bodyInput(layout);
      const { hull } = layout;
      const { panels } = buildHeavy(input);
      const glass = panels.filter((p) => p.finish === "glass");
      for (const u of input.profile.pillars) {
        const x = hull.xAt(u);
        for (const { position: q, index } of glass) {
          for (let i = 0; i < index.length; i += 3) {
            const [a, b, c] = [index[i]! * 3, index[i + 1]! * 3, index[i + 2]! * 3];
            const side = Math.min(q[a + 2]!, q[b + 2]!, q[c + 2]!) > hull.width / 2 - 0.2;
            const xs = [q[a]!, q[b]!, q[c]!];
            if (side && Math.min(...xs) < x - 0.005 && Math.max(...xs) > x + 0.005) throw new Error(`${kind}: glass across the pillar at ${x.toFixed(2)}`);
          }
        }
      }
    }
  }, 60000);

  it("goes to the page as buffers of its own", () => {
    const packed = bodyOf(bodyInput(layoutOf({ car: "MAN|TGX|II|citybus" })), 0.03);
    const all = buffersOf(packed);
    expect(new Set(all).size).toBe(all.length);
    for (const p of [packed, packed.heavy!.left!, packed.heavy!.right!]) {
      const points = p.position.length / 3;
      expect(p.look.length).toBe(points * 4);
      expect(p.index.reduce((m, i) => Math.max(m, i), 0)).toBeLessThan(points);
      expect(p.edges.length % 6).toBe(0);
    }
  });

  it("works for the trucks of the catalog as every kind", () => {
    const trucks = data.generations.filter((g) => g[5] === 12).map((g) => g.slice(0, 3).join("|"));
    expect(trucks.length).toBeGreaterThan(10);
    // One of every size: trucks of the same length and wheelbase in whole meters
    // and nearly the same width and height share theirs.
    const seen = new Set<string>();
    for (const car of trucks) {
      for (const kind of ["", "|tractor", "|rigid"]) {
        const layout = layoutOf({ car: car + kind });
        // Drawn as a pickup.
        if (!layout.heavy) continue;
        const input = bodyInput(layout);
        const { kind: drawn, cab } = layout.heavy;
        const { L, W, H, frontAxle, rearAxles } = layout.heavy.plan!;
        // The scale of a light truck changes nothing about its form.
        const { above = 1 } = input.heavy!.scale ?? {};
        const key = [drawn, cab, rearAxles.length, Math.round(L), Math.round(frontAxle - rearAxles[0]!), Math.round(W * 4), Math.round(H * 2), Math.round(above * 3)].join();
        if (seen.has(key)) continue;
        seen.add(key);
        const { panels, left, right } = buildHeavy(input, 0.03);
        check(car + kind, layout, [...panels, ...left, ...right]);
      }
    }
  }, 60000);
});

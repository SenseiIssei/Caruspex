import { describe, expect, it } from "vitest";
import { layoutOf } from "../../../bench/car";
import { bodyDetails } from "./details";
import { openEdges } from "./closed";
import { bodyInput, hullOf } from "./input";
import { bodySkin, buildBody, packBody, P } from "./panels";
import { carSurface } from "./surface";
import { partDetail } from "../parts";
import type { ShapeOverride } from "../shape";
import catalog from "../../api/mock/data/catalog.json";

// One car of each kind of body, and cars whose numbers are unusual.
const KINDS: [string, (keyof typeof P)[]][] = [
  ["Volkswagen|Golf|VII", ["Bonnet", "DoorFront", "DoorRear", "Gate", "Screen", "RearGlass", "SideGlass", "HeadLamp", "TailLamp", "TailLampInner", "Grille", "Intake", "BumperFront", "BumperRear", "Roof"]],
  ["Volkswagen|Golf|I", ["Bonnet", "Gate", "Screen", "HeadLamp", "TailLamp", "Grille"]],
  ["BMW|3er|G20", ["Bonnet", "DoorFront", "DoorRear", "Gate", "Screen", "RearGlass", "HeadLamp", "Grille"]],
  ["Porsche|911|992", ["Bonnet", "DoorFront", "Screen", "RearGlass", "HeadLamp"]],
  ["Volkswagen|Tiguan|II", ["Bonnet", "DoorRear", "Gate", "RearGlass", "TailLamp"]],
  ["Volkswagen|Transporter|T6", ["Bonnet", "DoorFront", "Gate", "Screen", "TailLamp"]],
  ["Mercedes-Benz|Sprinter|W906", ["Screen", "Roof", "HeadLamp"]],
  ["Mazda|MX-5|ND", ["Bonnet", "DoorFront", "Screen", "HeadLamp", "TailLamp"]],
  ["Volkswagen|Amarok|I", ["Bonnet", "DoorFront", "Screen", "RearGlass", "HeadLamp"]],
  ["Smart|Fortwo|451", ["Bonnet", "Screen", "HeadLamp"]],
  ["Land Rover|Defender|Classic", ["Bonnet", "Screen", "HeadLamp", "Grille"]],
];

describe("the body out of its panels", () => {
  it.each(KINDS)("%s has its panels, inside its size and facing outwards", (car, labels) => {
    const layout = layoutOf({ car });
    const body = buildBody(bodyInput(layout), 0.03);
    const { hull } = layout;
    const found = new Set(body.panels.map((p) => p.label));
    for (const l of labels) expect(found.has(P[l]), l).toBe(true);
    let outwards = 0;
    let all = 0;
    for (const p of body.panels) {
      expect(p.index.length % 3).toBe(0);
      expect(p.position.length).toBe(p.normal.length);
      for (let i = 0; i < p.position.length; i += 3) {
        const [x, y, z] = [p.position[i]!, p.position[i + 1]!, p.position[i + 2]!];
        if (!(x > hull.rear - 0.03 && x < hull.front + 0.03 && y > 0.02 && y < hull.height + 0.03 && z > -0.02 && z < hull.width / 2 + 0.04)) {
          throw new Error(`${car}: ${p.label} at ${x.toFixed(3)} ${y.toFixed(3)} ${z.toFixed(3)} outside its size`);
        }
      }
      // The side a triangle shows is the side its normals point to.
      for (let i = 0; i < p.index.length; i += 3) {
        const [a, b, c] = [p.index[i]! * 3, p.index[i + 1]! * 3, p.index[i + 2]! * 3];
        const q = p.position;
        const u = [q[b]! - q[a]!, q[b + 1]! - q[a + 1]!, q[b + 2]! - q[a + 2]!] as const;
        const v = [q[c]! - q[a]!, q[c + 1]! - q[a + 1]!, q[c + 2]! - q[a + 2]!] as const;
        const n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]] as const;
        all++;
        if (n[0] * p.normal[a]! + n[1] * p.normal[a + 1]! + n[2] * p.normal[a + 2]! >= 0) outwards++;
      }
    }
    expect(outwards / all).toBeGreaterThan(0.985);
  }, 60000);

  // Under the windows of a flat car the surface is steepest; the mesher once
  // skipped cells there and left small holes.
  const FLAT: ShapeOverride = { frontShare: 0.42, cowl: 0.92, windscreen: 24, rearWindow: 17, belt: 0.67, beltRise: 0.02, nose: 0.42, tail: 0.78, deck: 0.24, tumblehome: 0.21, wheel: 0.66, section: 4.3 };
  it.each([["Volkswagen|Golf|VII"], ["BMW|3er|F30"], ["Chevrolet|Corvette|C5", FLAT]] as [string, ShapeOverride?][])("%s has no holes", (car, shape) => {
    const input = bodyInput(layoutOf({ car, shape }));
    expect(openEdges(bodySkin(hullOf(input), carSurface(input), 0.014))).toBe(0);
  }, 30000);

  it("packs everything into one mesh with a finish for every point", () => {
    const body = buildBody(bodyInput(layoutOf({ car: "Volkswagen|Golf|VII" })), 0.03);
    const packed = packBody(body);
    const points = packed.position.length / 3;
    expect(packed.look.length).toBe(points * 4);
    expect(Math.max(...packed.index)).toBeLessThan(points);
    expect(packed.edges.length % 6).toBe(0);
    expect(packed.creases.length).toBeGreaterThan(0);
  });

  it("works for cars all over the catalog", () => {
    const all = (catalog as unknown as { generations: [string, string, string, number, number, number][] }).generations.filter((g) => g[5] !== 11 && g[5] !== 8);
    const step = Math.floor(all.length / 24);
    for (let i = 3; i < all.length; i += step) {
      const g = all[i]!;
      const car = `${g[0]}|${g[1]}|${g[2]}`;
      const layout = layoutOf({ car });
      if (layout.heavy) continue;
      const packed = packBody(buildBody(bodyInput(layout), 0.06));
      expect(packed.index.length, car).toBeGreaterThan(3000);
      expect(packed.position.every(Number.isFinite), car).toBe(true);
      const { clear, solid, head, tail } = bodyDetails(layout, 0.5);
      for (const geometry of [clear, solid, head, tail]) {
        const at = geometry.getAttribute("position");
        if (!at) continue;
        for (let k = 0; k < at.count; k++) if (!Number.isFinite(at.getX(k) + at.getY(k) + at.getZ(k))) throw new Error(`${car}: a detail without a place`);
      }
    }
  }, 60000);
});

describe("the parts under the skin", () => {
  // Engines in line stood through low bonnets, tanks and tail pipes through
  // the sides: the detailed parts against the function of the skin.
  const cars = ["Volkswagen|Golf|IV", "Honda|Civic|V", "Mazda|MX-5|ND", "BMW|3er|E46", "Renault|Twingo|I", "Peugeot|205|I", "Ford|Fiesta|Mk3", "Toyota|RAV4|XA30", "Suzuki|Grand Vitara|FT"];
  it.each(cars)("%s keeps its engine, tank and rear strands inside", (car) => {
    const layout = layoutOf({ car });
    const { f } = carSurface(bodyInput(layout));
    const out: string[] = [];
    for (const part of layout.parts.filter((q) => /^(engine|cylinder-head|coil|intake|fuel-tank|frame)/.test(q.id))) {
      const geo = partDetail(part, layout, 0.3)!;
      const p = geo.getAttribute("position");
      let far = 0;
      for (let k = 0; k < p.count; k += 3) far = Math.max(far, f(p.getX(k) + part.center[0], p.getY(k) + part.center[1], Math.abs(p.getZ(k) + part.center[2])));
      geo.dispose();
      if (far > 0.02) out.push(`${part.id} ${Math.round(far * 1000)} mm`);
    }
    // The strands to the tail lights end in the body, not at the spare wheel.
    for (const tube of layout.tubes.filter((t) => t.id === "harness-rear")) for (const [x, y, z] of tube.points) if (f(x, y, Math.abs(z)) > 0.02) out.push(tube.id);
    expect(out).toEqual([]);
  });
});

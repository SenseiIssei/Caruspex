// Cooling, fuel, traction battery, electrics.
// Own work from general knowledge of how such parts are built; no drawing,
// scan or model of a maker went into it.
import { clampInside, crossways, headsOf, type CarLayout, type Part, type Tube, type Vec3, type Wheel } from "../layout";
import { add, aim, along, band, beside, cut, grown, hoseClamp, lengthOf, oval, partOf, rib, skin, smooth, spread, springClamp, sweep, tubeOf } from "./driveline";
import { circle, F, type Finish, type Kit, type P2 } from "./kit";

const clamp = (x: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, x));
const mid = (a: Vec3, b: Vec3): Vec3 => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2];
const inside = (layout: CarLayout, r: number) => (p: Vec3): Vec3 => clampInside(layout.hull, p, r + 0.012);

// Rows of an outline across an axis, each [place on the axis, growth].
function layers(k: Kit, o: P2[], axis: "x" | "y" | "z", steps: P2[], caps: [boolean, boolean] = [true, true]): void {
  skin(k, steps.map(([a, g]) => grown(o, g).map((p): Vec3 => (axis === "y" ? [p[0], a, p[1]] : axis === "x" ? [a, p[1], p[0]] : [p[0], p[1], a]))), caps);
}
const rounded = (x: number, y: number, r: number, n = 40): P2[] => {
  const [a, b] = [Math.max(1e-3, x / 2 - r), Math.max(1e-3, y / 2 - r)];
  return band([[a, b, r], [-a, b, r], [-a, -b, r], [a, -b, r]], n);
};

// A small block standing on something: its top edges broken, no underside.
// A sixth of the triangles of Kit.box, for what comes in hundreds.
function slab(k: Kit, x: number, y: number, z: number, c = Math.min(x, y, z) * 0.18): void {
  const pos: number[] = [];
  const nor: number[] = [];
  const idx: number[] = [];
  const [a, b, h] = [x / 2, z / 2, y / 2];
  const quad = (p: Vec3[], n: Vec3) => {
    const i = pos.length / 3;
    for (const q of p) {
      pos.push(...q);
      nor.push(...n);
    }
    idx.push(i, i + 1, i + 2, i, i + 2, i + 3);
  };
  quad([[-a + c, h, b - c], [a - c, h, b - c], [a - c, h, -b + c], [-a + c, h, -b + c]], [0, 1, 0]);
  const m = Math.SQRT1_2;
  for (const s of [1, -1]) {
    quad([[-s * a, -h, s * b], [s * a, -h, s * b], [s * a, h - c, s * b], [-s * a, h - c, s * b]], [0, 0, s]);
    quad([[-s * a, h - c, s * b], [s * a, h - c, s * b], [s * (a - c), h, s * (b - c)], [-s * (a - c), h, s * (b - c)]], [0, m, s * m]);
    quad([[s * a, -h, s * b], [s * a, -h, -s * b], [s * a, h - c, -s * b], [s * a, h - c, s * b]], [s, 0, 0]);
    quad([[s * a, h - c, s * b], [s * a, h - c, -s * b], [s * (a - c), h, -s * (b - c)], [s * (a - c), h, s * (b - c)]], [s * m, m, 0]);
  }
  k.mesh(pos, nor, idx);
}

// --- Cooling ----------------------------------------------------------------------------

// Which way the radiator looks: along the car, or to the side in a bus.
const sideways = (part: Part) => part.size[2] < part.size[0];
const tankWidth = (W: number) => clamp(W * 0.055, 0.018, 0.055);

// The unions of the hoses on the back of the radiator, in the car.
function radiatorPorts(layout: CarLayout): { upper: Vec3; lower: Vec3; back: Vec3; r: number } | null {
  const rad = partOf(layout, "radiator");
  if (!rad) return null;
  const turned = sideways(rad);
  const [T, H, W] = turned ? [rad.size[2], rad.size[1], rad.size[0]] : rad.size;
  const z = W / 2 - tankWidth(W) / 2;
  const t = rad.tilt ?? 0;
  const place = (p: Vec3): Vec3 => {
    const q: Vec3 = turned ? [-p[2], p[1], p[0]] : [p[0] * Math.cos(t) - p[1] * Math.sin(t), p[0] * Math.sin(t) + p[1] * Math.cos(t), p[2]];
    return add(rad.center, q);
  };
  const o = place([0, 0, 0]);
  return { upper: place([-T / 2 - 0.004, H * 0.34, z]), lower: place([-T / 2 - 0.004, -H * 0.34, -z]), back: add(place([-1, 0, 0]), o, -1), r: tubeOf(layout, "hose-upper")?.radius ?? 0.02 };
}

// A face of flat tubes with the folded fins between them, looking along
// sign x: thin walls on a dark ground.
function core(k: Kit, x: number, H: number, W: number, rows: number, folds: number, sign: 1 | -1, metal: Finish): void {
  const pitch = H / rows;
  const deep = 0.005;
  k.finish(F.Iron).with([x - sign * deep, 0, 0], () => k.box(0.001, H, W, 0));
  k.finish(metal);
  for (let i = 0; i <= rows; i++) k.with([x - sign * deep * 0.4, -H / 2 + i * pitch, 0], () => k.box(deep * 1.2, Math.min(0.0032, pitch * 0.22), W, 0));
  const pos: number[] = [];
  const nor: number[] = [];
  const idx: number[] = [];
  const quad = (a: Vec3, b: Vec3, c: Vec3, d: Vec3, n: Vec3) => {
    const s = pos.length / 3;
    pos.push(...a, ...b, ...c, ...d);
    nor.push(...n, ...n, ...n, ...n);
    const e1 = add(b, a, -1);
    const e2 = add(d, a, -1);
    const f = (e1[1] * e2[2] - e1[2] * e2[1]) * n[0] + (e1[2] * e2[0] - e1[0] * e2[2]) * n[1] + (e1[0] * e2[1] - e1[1] * e2[0]) * n[2];
    idx.push(...(f > 0 ? [s, s + 1, s + 2, s, s + 2, s + 3] : [s, s + 2, s + 1, s, s + 3, s + 2]));
  };
  const step = W / folds;
  const w = Math.min(0.0016, step * 0.2);
  const back = x - sign * deep;
  const l = Math.hypot(pitch, step);
  for (let r = 0; r < rows; r++) {
    const [y0, y1] = [-H / 2 + r * pitch, -H / 2 + (r + 1) * pitch];
    for (let i = 0; i < folds; i++) {
      const [za, zb] = [-W / 2 + (i + (i % 2)) * step, -W / 2 + (i + 1 - (i % 2)) * step];
      quad([x, y0, za - w], [x, y1, zb - w], [x, y1, zb + w], [x, y0, za + w], [sign, 0, 0]);
      const up = (za - zb) / l;
      const m = pitch / l;
      quad([x, y0, za + w], [x, y1, zb + w], [back, y1, zb + w], [back, y0, za + w], [0, up, m]);
      quad([x, y0, za - w], [x, y1, zb - w], [back, y1, zb - w], [back, y0, za - w], [0, -up, -m]);
    }
  }
  k.mesh(pos, nor, idx);
}

function radiator(k: Kit, part: Part, layout: CarLayout): void {
  const turned = sideways(part);
  const [T, H, W] = turned ? [part.size[2], part.size[1], part.size[0]] : part.size;
  const moto = layout.vehicle === "moto";
  const tw = tankWidth(W);
  const s = clamp(T / 0.04, 0.8, 1.6);
  const span = W - tw * 2;
  const h = H - 0.012 * s;
  const hose = tubeOf(layout, "hose-upper")?.radius ?? 0;
  k.with([0, 0, 0], () => {
    const rows = Math.round(clamp(h / 0.0145, 6, 24) * Math.max(0.6, k.quality));
    const folds = Math.round(clamp(span / 0.0078, 20, 112) * Math.max(0.5, k.quality) / 2) * 2;
    const front = moto ? T * 0.3 : T * 0.06;
    core(k, -T * 0.34, h, span, rows, folds, -1, F.Alu);
    k.finish(F.Alu).with([(front - T * 0.34) / 2, 0, 0], () => k.box(front + T * 0.34 - 0.011, h, span, 0));
    if (moto) core(k, front, h, span, rows, folds, 1, F.Alu);
    // Side plates above and below, the header strips, the plastic tanks
    // crimped on to them.
    for (const y of [1, -1]) k.with([-T * 0.14, y * (h / 2 + 0.002 * s), 0], () => k.finish(F.Alu).box(T * 0.44, 0.005 * s, span + 0.006, 0.001));
    for (const z of [1, -1]) k.with([-T * 0.12, 0, z * (W / 2 - tw / 2)], () => {
      k.finish(F.Alu).with([0, 0, -z * (tw / 2 - 0.001)], () => k.box(T * 0.62, h + 0.004 * s, 0.006 * s, 0.001));
      const teeth = Math.round((h / 0.02) * Math.max(0.6, k.quality));
      for (const x of [1, -1]) k.with([x * T * 0.315, 0, -z * (tw / 2 - 0.004 * s)], () => k.row(teeth, [0, h / teeth, 0], () => k.finish(F.Alu).box(0.0016, (h / teeth) * 0.6, 0.01 * s, 0)));
      k.finish(F.Black);
      layers(k, rounded(T * 0.56, h, T * 0.2, 28), "z", [[-z * tw * 0.42, 0], [z * tw * 0.1, -0.001], [z * tw * 0.34, -T * 0.05], [z * tw * 0.47, -T * 0.14]]);
      const ribs = Math.max(3, Math.round(h / 0.035));
      k.row(ribs, [0, h / (ribs + 0.5), 0], () => k.finish(F.Black).with([0, 0, z * tw * 0.04], () => k.box(T * 0.6, 0.003 * s, tw * 0.8, 0.0008)));
      // Brackets with rubber feet.
      for (const y of [1, -1]) k.with([0, y * (h / 2 + 0.002), 0], () => {
        k.finish(F.Black).cyl(0.0065 * s, 0.014 * s, "y");
        k.with([0, y * 0.004 * s, 0], () => k.finish(F.Rubber).ring(0.0115 * s, 0.006 * s, 0.009 * s, "y"));
      });
    });
    // The unions for the hoses, a filler cap or drain.
    if (hose) for (const [y, z] of [[H * 0.34, W / 2 - tw / 2], [-H * 0.34, -(W / 2 - tw / 2)]] as const) k.with([-T * 0.3, y, z], () => {
      const r = Math.min(hose * 0.9, tw * 0.9);
      k.finish(F.Black).turn([[0.004, r * 1.25], [-T * 0.12, r * 1.12], [-T * 0.12, r], [-T * 0.2 - 0.024 * s, r], [-T * 0.2 - 0.027 * s, r * 1.07], [-T * 0.2 - 0.034 * s, r * 0.95], [-T * 0.2 - 0.034 * s, 0]].reverse() as P2[], "x");
    });
    k.with([-T * 0.42, -H * 0.36, W / 2 - tw / 2], () => k.finish(F.Black).cyl(0.007 * s, 0.012 * s, "x"));
    if (moto) {
      k.with([-T * 0.1, H / 2 + 0.004, W / 2 - tw / 2], () => {
        k.finish(F.Alu).cyl(0.011, 0.014, "y");
        k.with([0, 0.011, 0], () => k.finish(F.Steel).cyl(0.0155, 0.009, "y"));
      });
      return;
    }
    // The condenser of the air conditioning in front: its own finer face,
    // round header pipes, the drier beside it.
    const cw = span * 0.985;
    const ch = h * 0.94;
    const cx = T * 0.41;
    core(k, cx, ch, cw, Math.round(rows * 1.12), folds, 1, F.Alu);
    k.finish(F.Alu).with([cx - 0.0065, 0, 0], () => k.box(0.004, ch, cw, 0));
    for (const z of [1, -1]) k.with([cx - 0.003 * s, 0, z * (cw / 2 + 0.004 * s)], () => {
      k.finish(F.Alu).cyl(0.0068 * s, ch + 0.004, "y");
      for (const y of [1, -1]) k.with([0, y * (ch / 2 + 0.001), 0], () => k.finish(F.Alu).cyl(0.0082 * s, 0.006 * s, "y"));
    });
    k.with([cx - 0.002 * s, -ch * 0.06, -(cw / 2 + 0.023 * s)], () => {
      k.finish(F.Alu).turn([[-ch * 0.34, 0], [-ch * 0.34, 0.0085 * s], [-ch * 0.325, 0.0115 * s], [ch * 0.325, 0.0115 * s], [ch * 0.34, 0.0085 * s], [ch * 0.34, 0]], "y");
      for (const y of [-0.24, 0.24]) k.with([0, y * ch, 0.01 * s], () => k.finish(F.Alu).box(0.008 * s, 0.012 * s, 0.018 * s, 0.001));
    });
    for (const [y, z] of [[ch * 0.4, 1], [ch * 0.27, 1]] as const) k.with([cx - 0.002, y, z * (cw / 2 + 0.013 * s)], () => {
      k.finish(F.Alu).box(0.014 * s, 0.018 * s, 0.014 * s, 0.002);
      k.with([0.007 * s, 0, 0], () => k.finish(F.Steel).bolt(0.0032 * s, "x"));
    });
    // An accent in the colour of the group: the strip that carries both.
    k.with([T * 0.2, h / 2 + 0.004 * s, 0], () => k.finish(F.Own).box(T * 0.46, 0.006 * s, span * 0.94, 0.0015));
  }, turned ? [0, -Math.PI / 2, 0] : [0, 0, 0]);
}

// The fan in its shroud on the back of the radiator, blowing along -x.
function fan(k: Kit, part: Part, layout: CarLayout): void {
  const rad = partOf(layout, "radiator");
  const [T, D] = part.size;
  const R = D / 2;
  const turned = part.axis === "z";
  const gap = rad ? Math.abs(turned ? rad.center[2] - part.center[2] : rad.center[0] - part.center[0]) - (turned ? rad.size[2] : rad.size[0]) / 2 : T;
  const H = Math.max(D * 1.05, (rad?.size[1] ?? D) * 0.95);
  const W = clamp(D * 1.75, D * 1.06, (rad ? (turned ? rad.size[0] : rad.size[2]) : D) * 0.86);
  const s = clamp(D / 0.3, 0.6, 2);
  const inner = R * 0.965;
  k.with([0, 0, 0], () => {
    const plate = rounded(W, H, 0.03 * s, 48);
    const x = Math.min(T * 0.42, gap - 0.012);
    k.finish(F.Black);
    // The skirt to the radiator, the wall with its round opening, the duct.
    layers(k, plate, "x", [[gap - 0.001, 0.0], [x, -0.004 * s]], [false, false]);
    layers(k, plate, "x", [[x, -0.0065 * s], [gap - 0.001, -0.0025]], [false, false]);
    k.finish(F.Black).with([x, 0, 0], () => k.plate(grown(plate, -0.004 * s), 0.0035, "x", 0.0006, [circle(inner, 56)]));
    k.finish(F.Black).turn([[-T / 2, inner], [-T / 2, inner + 0.007 * s], [-T / 2 + 0.004, inner + 0.007 * s], [-T / 2 + 0.005, inner + 0.0035 * s], [x, inner + 0.004 * s], [x, inner], [-T / 2, inner]], "x", k.seg(R, 1.3));
    for (const [y, z] of [[1, 1], [1, -1], [-1, 1], [-1, -1]] as const) {
      k.with([gap - 0.006, y * (H / 2 - 0.02 * s), z * (W / 2 + 0.004 * s)], () => {
        k.finish(F.Black).box(0.01, 0.026 * s, 0.018 * s, 0.002);
        k.with([-0.005, 0, z * 0.003 * s], () => k.finish(F.Steel).bolt(0.0036 * s, "x"), [0, Math.PI, 0]);
      });
      // Stiffening ribs from the corners to the duct.
      const a = Math.atan2(y * H, z * W);
      k.finish(F.Black);
      rib(k, [[x - 0.001, Math.sin(a) * inner * 1.04, Math.cos(a) * inner * 1.04], [x - 0.001, y * (H / 2 - 0.02 * s), z * (W / 2 - 0.024 * s)]], [[-1, 0, 0], [-1, 0, 0]], 0.009 * s, 0.004 * s);
    }
    // Two flaps in the wall that open at speed.
    if (W > D * 1.35) for (const z of [1, -1]) k.with([x - 0.003, 0, z * (R + (W / 2 - R) * 0.5)], () => k.row(3, [0, H * 0.24, 0], () => k.finish(F.Rubber).box(0.003, H * 0.19, (W / 2 - R) * 0.55, 0.001)));
    // The motor on its struts behind the blades.
    const hub = R * 0.33;
    const back = -T / 2 + 0.003;
    k.round(7, "x", () => {
      k.finish(F.Black);
      const pts = Array.from({ length: 6 }, (_, i): Vec3 => {
        const t = i / 5;
        const a = t * 0.34;
        const q = hub * 0.8 + (inner + 0.002 - hub * 0.8) * t;
        return [back + 0.003, Math.cos(a) * q, Math.sin(a) * q];
      });
      rib(k, pts, pts.map((): Vec3 => [-1, 0, 0]), 0.005 * s, 0.0055 * s);
    }, 0.2);
    k.finish(F.Black).turn([[back + 0.012 * s, 0], [back + 0.012 * s, hub * 0.98], [back + 0.001, hub * 0.98], [back - 0.001, hub * 0.9], [back - 0.001, 0]].reverse() as P2[], "x");
    k.finish(F.Steel).turn([[back - 0.009 * s, 0], [back - 0.009 * s, hub * 0.62], [back - 0.006 * s, hub * 0.72], [back, hub * 0.72], [back, 0]], "x");
    k.round(3, "x", () => k.with([back - 0.001, hub * 0.84, 0], () => k.finish(F.Steel).bolt(0.0034 * s, "x"), [0, Math.PI, 0]));
    k.with([back - 0.003, -hub * 0.5, hub * 0.75], () => k.finish(F.Black).box(0.012 * s, 0.018 * s, 0.024 * s, 0.002));
    // Hub and blades: sickles that twist from the hub to the ring.
    const tip = inner - 0.004 * s;
    const mid = T * 0.12;
    k.finish(F.Own).turn([[mid - T * 0.24, 0], [mid - T * 0.24, hub], [mid + T * 0.14, hub], [mid + T * 0.22, hub * 0.9], [mid + T * 0.24, hub * 0.7], [mid + T * 0.24, 0]], "x");
    k.round(5, "x", () => k.with([mid + T * 0.24, hub * 0.5, 0], () => k.finish(F.Black).cyl(hub * 0.1, 0.002, "x")));
    k.finish(F.Black).turn([[mid - T * 0.17, tip - 0.003 * s], [mid - T * 0.17, tip], [mid + T * 0.17, tip], [mid + T * 0.2, tip - 0.003 * s], [mid - T * 0.17, tip - 0.003 * s]], "x", k.seg(R, 1.3));
    const blades = layout.heavy ? 9 : 7;
    const steps = 8;
    k.round(blades, "x", () => {
      k.finish(F.Black);
      const rows: Vec3[][] = [];
      for (let i = 0; i <= steps; i++) {
        const t = i / steps;
        const q = hub * 0.96 + (tip - 0.001 - hub * 0.96) * t;
        const chord = R * (0.36 + 0.16 * t);
        const pitch = 0.78 - 0.42 * t;
        const lean = 0.5 * t * t - 0.12 * Math.sin(t * Math.PI);
        const n = 7;
        const line = (side: number) => Array.from({ length: n }, (_, j): Vec3 => {
          const c = j / (n - 1) - 0.5;
          const thick = side * 0.0032 * s * Math.sqrt(Math.max(0.03, 1 - 4 * c * c)) * (1.15 - 0.4 * t);
          const camber = (0.25 - c * c) * chord * 0.28;
          const u = c * chord * Math.cos(pitch) + (camber + thick) * Math.sin(pitch) * 0.5;
          const xx = clamp(c * chord * Math.sin(pitch), -T * 0.24, T * 0.24) - camber * 0.6 + thick;
          const a = lean + u / q;
          return [mid + xx, Math.cos(a) * q, Math.sin(a) * q];
        });
        rows.push([...line(1), ...line(-1).reverse()]);
      }
      skin(k, rows);
    });
  }, turned ? [0, rad && rad.center[2] > part.center[2] ? -Math.PI / 2 : Math.PI / 2, 0] : [0, rad && rad.center[0] < part.center[0] ? Math.PI : 0, 0]);
}

function expansionTank(k: Kit, part: Part): void {
  const [X, Y, Z] = part.size;
  const s = clamp(Y / 0.12, 0.7, 1.6);
  const o = rounded(X * 0.94, Z * 0.94, Math.min(X, Z) * 0.24, 44);
  const lo = -Y * 0.46;
  const seam = Y * 0.02;
  const hi = Y * 0.32;
  // The coolant shows through the lower half.
  k.finish(F.Own);
  layers(k, o, "y", [[lo, -0.018 * s], [lo + 0.0015 * s, -0.0115 * s], [lo + 0.0055 * s, -0.006 * s], [lo + 0.011 * s, -0.0028 * s], [lo + 0.018 * s, -0.0015 * s], [seam - Y * 0.13, -0.001]], [true, false]);
  k.finish(F.Light);
  layers(k, o, "y", [[seam - Y * 0.13, -0.001], [seam, 0]], [true, false]);
  k.with([0, seam, 0], () => k.finish(F.Light).plate(grown(o, 0.004 * s), 0.005 * s, "y", 0.001));
  k.finish(F.Light);
  layers(k, o, "y", [[seam, 0], [hi - 0.02 * s, -0.002 * s], [hi - 0.012 * s, -0.0035 * s], [hi - 0.0055 * s, -0.007 * s], [hi - 0.0015 * s, -0.0125 * s], [hi, -0.02 * s]], [false, true]);
  // Ribs of the chambers pressed into the walls, the level marks.
  for (const z of [1, -1]) for (const x of [-0.26, 0.0, 0.26]) k.with([x * X, seam + Y * 0.13, z * (Z * 0.47 - 0.0015)], () => k.finish(F.Light).box(0.004 * s, Y * 0.24, 0.004 * s, 0.001));
  for (const [y, w] of [[seam - Y * 0.13, 0.03], [seam - Y * 0.27, 0.03]] as const) for (const z of [1, -1]) k.with([X * 0.2, y, z * (Z * 0.47 - 0.0008)], () => k.finish(F.Black).box(w * s, 0.0022 * s, 0.002, 0));
  // Neck and cap with its grips.
  k.with([-X * 0.16, hi - 0.004, 0], () => {
    const r = Math.min(0.026 * s, Z * 0.27);
    k.finish(F.Light).cyl(r * 0.92, 0.02 * s, "y");
    k.with([0, 0.013 * s, 0], () => {
      k.finish(F.Black).turn([[-0.008 * s, 0], [-0.008 * s, r], [0.008 * s, r], [0.012 * s, r * 0.9], [0.012 * s, r * 0.6], [0.0145 * s, r * 0.52], [0.0145 * s, 0]], "y");
      k.round(14, "y", () => k.with([r, 0, 0], () => k.finish(F.Black).box(0.003 * s, 0.014 * s, 0.0042 * s, 0.0008)));
    });
  });
  // Hose unions: vent on top at the side, return below, the level sensor.
  k.with([X * 0.28, hi - 0.006 * s, Z * 0.1], () => {
    k.finish(F.Light).cyl(0.008 * s, 0.014 * s, "y");
    k.finish(F.Black).tube([[0, 0.004, 0], [0, 0.018 * s, 0], [0.016 * s, 0.026 * s, 0], [0.034 * s, 0.026 * s, 0]], 0.005 * s, 0.008);
  });
  k.with([X * 0.24, lo + 0.002, -Z * 0.08], () => {
    k.finish(F.Light).turn([[-0.024 * s, 0], [-0.024 * s, 0.0085 * s], [-0.02 * s, 0.0098 * s], [-0.017 * s, 0.0088 * s], [0.004 * s, 0.011 * s], [0.004 * s, 0]], "y");
  });
  k.with([-X * 0.2, lo, Z * 0.1], () => {
    k.finish(F.Black).cyl(0.012 * s, 0.014 * s, "y");
    k.with([0.008 * s, -0.008 * s, 0], () => k.finish(F.Black).box(0.03 * s, 0.011 * s, 0.015 * s, 0.002));
  });
  // Ears with rubber grommets.
  for (const x of [1, -1]) k.with([x * (X * 0.47 + 0.004 * s), seam, x * Z * 0.24], () => {
    k.finish(F.Light).plate(band([[-x * 0.012 * s, 0, 0.011 * s], [x * 0.003 * s, 0, 0.0095 * s]], 28), 0.007 * s, "y", 0.001);
    k.with([x * 0.003 * s, 0, 0], () => {
      k.finish(F.Rubber).ring(0.0085 * s, 0.004 * s, 0.013 * s, "y");
      k.with([0, 0.0065 * s, 0], () => k.finish(F.Steel).bolt(0.0036 * s));
    });
  });
}

// A moulded hose with a spring clamp and a paint mark at both ends.
function hose(k: Kit, path: Vec3[], r: number): void {
  const L = lengthOf(path);
  k.finish(F.Rubber);
  sweep(k, path, (t) => {
    const d = Math.min(t, 1 - t) * L;
    return d < 0.045 ? r * (1.1 - 0.1 * clamp((d - 0.032) / 0.013, 0, 1)) : r;
  });
  for (const d of [0.018, -0.018]) {
    const q = along(path, d);
    aim(k, q.p, q.d, () => springClamp(k, r * 1.1));
  }
  const m = along(path, Math.min(0.062, L * 0.4));
  aim(k, m.p, m.d, () => k.finish(F.Own).ring(r + 0.0006, r - 0.001, 0.006, "x", 0));
}

// The place where the plain line of the layout leaves the block: the cast
// neck of the engine stands there and looks along that line.
function neckOf(layout: CarLayout, tube: Tube): { p: Vec3; d: Vec3 } | null {
  const engine = partOf(layout, "engine");
  if (!engine || tube.points.length < 2) return null;
  const end = tube.points[tube.points.length - 1]!;
  const prev = tube.points[tube.points.length - 2]!;
  const step = add(prev, end, -1);
  const l = Math.hypot(...step) || 1;
  let t = 0;
  for (; t < 1; t += 0.01) {
    const p = add(add(end, step, t), engine.center, -1);
    if (p.some((q, i) => Math.abs(q) > (engine.size[i]! / 2) * (i === 1 ? 1 : 0.97))) break;
  }
  return { p: add(end, step, t), d: [step[0] / l, step[1] / l, step[2] / l] };
}

// Where the coolant enters the housing of an electric motor.
function motorNeck(motor: Part, upper: boolean): { p: Vec3; d: Vec3 } {
  const h = motor.size[0] / 2;
  const s = Math.min(1.5, motor.size[1] / 0.28);
  const x = upper ? h * 0.18 : -h * 0.62;
  const d: Vec3 = motor.axis === "x" ? [0, 0.814, 0.581] : [-0.581, 0.814, 0];
  const r = (motor.size[1] / 2) * 0.86 + 0.022 * s;
  return { p: add(add(motor.center, motor.axis === "x" ? [x, 0, 0] : [0, 0, x]), d, r), d };
}

function coolantHose(k: Kit, tube: Tube, layout: CarLayout): void {
  const upper = tube.id === "hose-upper";
  const ports = radiatorPorts(layout);
  const engine = partOf(layout, "engine");
  const r = tube.radius;
  if (!ports) return hose(k, smooth(tube.points, r * 3, k.quality), r);
  const start = upper ? ports.upper : ports.lower;
  const out = add(start, ports.back, r * 2.6);
  const safe = inside(layout, r);
  const motor = layout.parts.find((p) => p.id.startsWith("motor-"));
  const near = neckOf(layout, tube);
  if (engine && near) {
    const lead = add(near.p, near.d, 0.012);
    const tip = add(near.p, near.d, 0.075);
    const far = Math.abs(start[0] - near.p[0]) > 1.2 && layout.vehicle !== "moto" && !layout.heavy;
    if (far) {
      // An engine at the back: the pipes run under the floor.
      const y = layout.hull.profile.clearance + 0.045;
      // Round to its free end: both on the left, the exhaust is on the right.
      const round = near.d[0] < -0.5 && start[0] > near.p[0];
      const z = round ? (upper ? 0.5 : 0.44) : (upper ? 1 : -1) * Math.min(0.53, sideOf(layout, layout.wheels[0]) - 0.2);
      const x0 = start[0] - 0.12;
      const back = near.p[0] + (start[0] > near.p[0] && !round ? 0.16 : -0.16);
      const path = smooth(([start, out, [x0, y + 0.1, start[2]], [layout.frontAxle - 0.42, y, z], [back + 0.1, y, z], [back, near.p[1] - 0.02, z * 0.55], tip, lead] as Vec3[]).map((p, i) => (i < 2 || i > 5 ? p : safe(p))), 0.09, k.quality);
      hose(k, cut(path, 0, 0.42), r);
      const L = lengthOf(path);
      k.finish(F.Alu);
      sweep(k, cut(path, 0.39, L - 0.34), r * 0.86);
      hose(k, cut(path, L - 0.37, L), r);
      for (let d = 0.7; d < L - 0.5; d += 0.55) clip(k, path, d, r * 0.88);
      return;
    }
    const between: Vec3[] = [];
    if (layout.heavy && !sideways(partOf(layout, "radiator")!)) between.push(upper ? [out[0], out[1] + 0.03, out[2]] : [out[0] - 0.02, out[1], out[2] * 0.95]);
    const p = smooth([start, out, ...between.map(safe), add(tip, near.d, 0.02), lead], upper ? r * 4.5 : r * 4, k.quality);
    return hose(k, p, r);
  }
  if (motor) {
    // An electric car: over the battery to the motor.
    const n = motorNeck(motor, upper);
    const tip = add(n.p, n.d, 0.055);
    const pack = partOf(layout, "hv-battery");
    const long = Math.abs(start[0] - n.p[0]) > 1;
    const y = pack && !layout.heavy ? pack.center[1] + pack.size[1] / 2 + 0.05 : Math.min(start[1], n.p[1]) - 0.12;
    const z = upper ? 0.07 : -0.07;
    const rr = Math.min(r, 0.0165 * Math.min(1.5, motor.size[1] / 0.28));
    const toward = Math.sign(start[0] - n.p[0]) || 1;
    const mid: Vec3[] = long ? [[start[0] - 0.14 * toward, start[1] - 0.03, start[2] * 0.7], [start[0] - 0.42 * toward, y, z], [n.p[0] + toward * 0.36, y, z], [n.p[0] + toward * 0.2, tip[1] + 0.03, n.p[2] * 0.7]] : [[(out[0] + tip[0]) / 2, tip[1] + 0.03, (out[2] + tip[2]) / 2]];
    const path = smooth([start, out, ...mid.map(safe), tip, add(n.p, n.d, 0.006)], 0.08, k.quality);
    const L = lengthOf(path);
    if (!long || L < 1) return hose(k, path, rr);
    hose(k, cut(path, 0, 0.5), rr);
    k.finish(F.Alu);
    sweep(k, cut(path, 0.47, L - 0.42), rr * 0.86);
    hose(k, cut(path, L - 0.45, L), rr);
    for (let d = 0.75; d < L - 0.5; d += 0.5) clip(k, path, d, rr * 0.88);
    return;
  }
  hose(k, smooth([start, out, ...tube.points.slice(1)], r * 3, k.quality), r);
}

// --- Fuel ----------------------------------------------------------------------------------

function fuelTank(k: Kit, part: Part, layout: CarLayout): void {
  if (layout.vehicle === "moto") return motoTank(k, part);
  if (part.shape === "cylinder") return truckTank(k, part);
  const [X, Y, Z] = part.size;
  const s = clamp(Y / 0.22, 0.7, 2);
  const across = Z > X * 1.2;
  const prop = !!tubeOf(layout, "prop-shaft") && !!partOf(layout, "rear-diff") && !layout.heavy;
  // A blown plastic tank as a saddle over tunnel and exhaust: outlines along
  // its long side whose floor is lifted in the middle.
  const L = across ? Z : X;
  const B = across ? X : Z;
  const saddle = across && Z > 0.6 && !layout.heavy;
  const n = 48;
  const rows: Vec3[][] = [];
  const steps = Math.round(44 * Math.max(0.6, k.quality));
  const roof = (z: number) => Y / 2 - 0.012 * s - 0.01 * s * Math.cos((z / L) * Math.PI * 2);
  const floor = (z: number) => {
    if (!saddle) return -Y / 2 + 0.004;
    const t = clamp((Math.abs(z + 0.035) - 0.115) / 0.07, 0, 1);
    const e = t * t * (3 - 2 * t);
    return -Y / 2 + 0.004 + (prop ? Y * 0.74 : Y * 0.38) * (1 - e);
  };
  for (let i = 0; i <= steps; i++) {
    // Closer rows at the round ends.
    const u = -Math.cos((i / steps) * Math.PI);
    const z = ((0.45 * u + 0.55 * ((2 * i) / steps - 1)) * L) / 2;
    const e = clamp((Math.abs(z) - (L / 2 - 0.05 * s)) / (0.05 * s), 0, 1);
    const shrink = 1 - 0.42 * (1 - Math.sqrt(Math.max(0, 1 - e * e)));
    const [y0, y1] = [floor(z), roof(z)];
    const half = ((y1 - y0) / 2) * shrink;
    const c = (y0 + y1) / 2;
    rows.push(oval((B / 2 - 0.004) * (1 - 0.14 * (1 - Math.sqrt(Math.max(0, 1 - e * e)))), half, 5, n).map((p): Vec3 => (across ? [p[0], c + p[1], z] : [z, c + p[1], p[0]])));
  }
  k.finish(F.Black);
  skin(k, rows);
  // The seam of the mould round it, stiffening beads on the roof.
  for (const q of [1, -1]) {
    const line: Vec3[] = [];
    for (let i = 1; i < 16; i++) {
      const z = (i / 16 - 0.5) * L * 0.9;
      const y = (roof(z) + floor(z)) / 2;
      line.push(across ? [q * (B / 2 - 0.004), y, z] : [z, y, q * (B / 2 - 0.004)]);
    }
    k.finish(F.Black);
    rib(k, line, line.map((): Vec3 => (across ? [q, 0, 0] : [0, 0, q])), 0.0045 * s, 0.004 * s);
  }
  const onRoof = (x: number, z: number): Vec3 => (across ? [x, roof(z), z] : [z, roof(z), x]);
  for (const z of [-0.4, -0.31, 0.31, 0.4]) {
    k.finish(F.Black);
    rib(k, [-0.34, 0, 0.34].map((x) => onRoof(x * B, z * L)), [[0, 1, 0], [0, 1, 0], [0, 1, 0]], 0.006 * s, 0.022 * s);
  }
  // The flange of the pump and level sender under its lock ring, with the
  // unions of the lines and the plug.
  const sender = onRoof(0, L * (saddle ? 0.2 : 0.12));
  k.with(sender, () => {
    k.finish(F.Black).cyl(0.066 * s, 0.012 * s, "y");
    k.with([0, 0.007 * s, 0], () => {
      k.finish(F.Steel).ring(0.063 * s, 0.047 * s, 0.006 * s, "y");
      k.round(8, "y", () => k.with([0.0565 * s, 0.0045 * s, 0], () => k.finish(F.Steel).box(0.009 * s, 0.006 * s, 0.018 * s, 0.001)));
      k.finish(F.Black).cyl(0.047 * s, 0.009 * s, "y");
      for (const z of [0.018, -0.006]) k.with([0.006 * s, 0.004 * s, z * s], () => {
        k.finish(F.Black).tube([[0, 0, 0], [0, 0.017 * s, 0], [0.024 * s, 0.017 * s, 0]], 0.0052 * s, 0.006);
        k.finish(F.Light).with([0.022 * s, 0.017 * s, 0], () => k.box(0.018 * s, 0.013 * s, 0.013 * s, 0.002));
      });
      k.with([-0.02 * s, 0.011 * s, 0.002 * s], () => k.finish(F.Black).box(0.024 * s, 0.018 * s, 0.03 * s, 0.003));
    });
  });
  k.with(onRoof(-B * 0.22, -L * 0.18), () => {
    k.finish(F.Black).cyl(0.026 * s, 0.022 * s, "y");
    k.with([0, 0.013 * s, 0], () => k.finish(F.Light).cyl(0.019 * s, 0.01 * s, "y"));
  });
  // Two straps under it, bolted up at both sides.
  for (const z of [-0.3, 0.3]) {
    const at = z * L;
    const [y0, y1] = [floor(at) - 0.0015, roof(at) * 0.75];
    const b = B / 2 - 0.001;
    const strap: P2[] = [[-b, y1], [-b, y0 + 0.032 * s], [-b + 0.03 * s, y0], [b - 0.03 * s, y0], [b, y0 + 0.032 * s], [b, y1]];
    const pts = smooth(strap.map(([x, y]): Vec3 => (across ? [x, y, at] : [at, y, x])), 0.03 * s, k.quality);
    const out = pts.map((p): Vec3 => {
      const x = across ? p[0] : p[2];
      const l = Math.hypot(Math.abs(x) > b * 0.8 ? x / b : 0, p[1] < y0 + 0.03 * s ? 1 : 0) || 1;
      const ox = Math.abs(x) > b * 0.8 ? x / b / l : 0;
      const oy = p[1] < y0 + 0.03 * s ? -1 / l : 0;
      return across ? [ox, oy, 0] : [0, oy, ox];
    });
    k.finish(F.Steel);
    rib(k, pts, out, 0.0022, 0.034 * s);
    for (const q of [1, -1]) k.with(across ? [q * (b + 0.006 * s), y1, at] : [at, y1, q * (b + 0.006 * s)], () => {
      k.finish(F.Steel).box(across ? 0.026 * s : 0.036 * s, 0.004, across ? 0.036 * s : 0.026 * s, 0.001);
      k.with([0, 0.002, 0], () => k.finish(F.Steel).bolt(0.0052 * s));
    });
  }
  // The heat shield over the exhaust in the tunnel, the neck for the filler.
  if (saddle) {
    const line = Array.from({ length: 15 }, (_, i): Vec3 => {
      const z = -0.035 + (i / 14 - 0.5) * 0.34;
      return [0, floor(z) - 0.003, z];
    });
    k.finish(F.Alu);
    rib(k, line, line.map((): Vec3 => [0, -1, 0]), 0.0012, X * 0.8);
    const w = fillerFoot(layout, part);
    if (w) k.with(add(w, part.center, -1), () => k.finish(F.Black).cyl(0.034, 0.05, "x"));
  }
  k.with(onRoof(B * 0.3, L * 0.02), () => k.finish(F.Own).box(across ? 0.05 * s : 0.09 * s, 0.002, across ? 0.09 * s : 0.05 * s, 0.0008));
}

// Where the filler neck meets the tank, in the car.
function fillerFoot(layout: CarLayout, tank: Part): Vec3 | null {
  if (!tubeOf(layout, "filler-neck")) return null;
  const wide = tank.size[2] > tank.size[0];
  return [tank.center[0] - tank.size[0] / 2 + 0.006, tank.center[1] + tank.size[1] * 0.2, wide ? -Math.min(0.3, tank.size[2] * 0.34) : tank.center[2]];
}

// The aluminium tank of a truck along the frame, with straps, caps and a
// step on the outside.
function truckTank(k: Kit, part: Part): void {
  const [L, D] = part.size;
  const h = L / 2;
  const o = rounded(D * 0.96, D * 0.96, D * 0.2, 56);
  const side = Math.sign(part.center[2]) || 1;
  k.finish(F.Alu);
  const steps: P2[] = [[-h, -0.05], [-h + 0.006, -0.03], [-h + 0.02, -0.012], [-h + 0.021, 0], [-h + 0.034, 0], [-h + 0.035, -0.006]];
  const bays = Math.max(2, Math.round(L / 0.4));
  for (let i = 1; i < bays; i++) {
    const x = -h + (L * i) / bays;
    steps.push([x - 0.012, -0.006], [x - 0.006, -0.001], [x + 0.006, -0.001], [x + 0.012, -0.006]);
  }
  steps.push([h - 0.035, -0.006], [h - 0.034, 0], [h - 0.021, 0], [h - 0.02, -0.012], [h - 0.006, -0.03], [h, -0.05]);
  layers(k, o, "x", steps);
  for (const x of [1, -1]) k.with([x * h, 0, 0], () => k.finish(F.Alu).plate(rounded(D * 0.6, D * 0.6, D * 0.14, 40), 0.012, "x", 0.004));
  // Straps on rubber, tightened at the top.
  for (const t of [-0.3, 0.3]) {
    k.finish(F.Rubber);
    layers(k, o, "x", [[t * L - 0.034, -0.004], [t * L - 0.034, 0.0015], [t * L + 0.034, 0.0015], [t * L + 0.034, -0.004]]);
    k.finish(F.Steel);
    layers(k, o, "x", [[t * L - 0.026, 0], [t * L - 0.026, 0.005], [t * L + 0.026, 0.005], [t * L + 0.026, 0]]);
    // The bracket to the frame on the inner side.
    k.with([t * L, 0, -side * (D * 0.48 + 0.012)], () => {
      k.finish(F.Iron).box(0.07, D * 0.98, 0.024, 0.004);
      for (const y of [0.4, 0.28]) k.with([0, y * D, side * 0.0], () => k.finish(F.Steel).bolt(0.011, "z"), [side > 0 ? Math.PI : 0, 0, 0]);
    });
    k.with([t * L, D * 0.48 + 0.016, side * D * 0.24], () => {
      k.finish(F.Steel).box(0.05, 0.024, 0.03, 0.003);
      k.with([0, 0, side * 0.015], () => k.finish(F.Steel).tube([[0, 0, 0], [0, 0, side * 0.05]], 0.006, 0));
      k.with([0, 0, side * 0.045], () => k.finish(F.Steel).bolt(0.01, "z"), [side > 0 ? 0 : Math.PI, 0, 0]);
    });
  }
  // Filler with its cap, sender and lines.
  k.with([L * 0.13, D * 0.45, side * D * 0.24], () => k.with([0, 0, 0], () => {
    k.finish(F.Alu).cyl(0.05, 0.05, "y");
    k.with([0, 0.036, 0], () => {
      k.finish(F.Black).turn([[-0.012, 0], [-0.012, 0.058], [0.012, 0.058], [0.018, 0.052], [0.018, 0]], "y");
      k.finish(F.Black).with([0, 0.022, 0], () => k.box(0.09, 0.016, 0.022, 0.005));
      k.round(16, "y", () => k.with([0.058, 0, 0], () => k.finish(F.Black).box(0.005, 0.02, 0.008, 0.001)));
    });
  }, [side * 0.35, 0, 0]));
  k.with([-L * 0.08, D * 0.475, -side * D * 0.08], () => {
    k.finish(F.Steel).cyl(0.045, 0.014, "y");
    k.round(5, "y", () => k.with([0.035, 0.007, 0], () => k.finish(F.Steel).bolt(0.005)));
    k.with([0, 0.02, 0], () => k.finish(F.Black).cyl(0.018, 0.028, "y"));
    for (const z of [0.022, -0.022]) k.finish(F.Black).tube([[0.012, 0, z], [0.012, 0.04, z], [0.012, 0.04, z - side * 0.09], [0.012, -D * 0.1, z - side * (D * 0.44)]], 0.008, 0.03);
  });
  k.with([h * 0.55, -D * 0.47, 0], () => k.finish(F.Steel).bolt(0.013), [Math.PI, 0, 0]);
  k.with([0, D * 0.02, side * (D * 0.48)], () => k.finish(F.Own).box(L * 0.2, D * 0.045, 0.003, 0.001));
}

function motoTank(k: Kit, part: Part): void {
  const [X, Y, Z] = part.size;
  const steps = Math.round(26 * Math.max(0.6, k.quality));
  if (part.shape === "box") {
    k.finish(F.Black);
    layers(k, rounded(X * 0.96, Z * 0.96, Math.min(X, Z) * 0.24, 40), "y", [[-Y / 2, -0.02], [-Y / 2 + 0.012, -0.004], [0, 0], [0.0, 0.006], [0.005, 0.006], [0.005, 0], [Y / 2 - 0.014, -0.004], [Y / 2 - 0.004, -0.02]]);
    k.with([X * 0.2, Y / 2 - 0.002, 0], () => k.finish(F.Steel).cyl(0.028, 0.012, "y"));
    return;
  }
  // The painted tank: broad at the front, narrow between the knees, open
  // below for the frame.
  const rows: Vec3[][] = [];
  for (let i = 0; i <= steps; i++) {
    const t = i / steps;
    const x = X * (0.5 - t);
    const end = Math.sin(Math.min(1, t * 5.5) * (Math.PI / 2)) * Math.sin(Math.min(1, (1 - t) * 3.4) * (Math.PI / 2));
    const w = (Z / 2) * (0.2 + 0.8 * end) * (t < 0.42 ? 1 : 1 - 0.42 * Math.sin(((t - 0.42) / 0.58) * (Math.PI / 2)) ** 1.4);
    const top = Y * (0.5 - 0.62 * Math.max(0, t - 0.3) ** 1.5) * (0.55 + 0.45 * end);
    const low = -Y * (0.42 - 0.12 * t) * (0.45 + 0.55 * end);
    const c = (top + low) / 2;
    const n = 48;
    rows.push(Array.from({ length: n }, (_, j): Vec3 => {
      const a = ((j + 0.5) / n) * Math.PI * 2;
      const [cs, sn] = [Math.cos(a), Math.sin(a)];
      // Knee hollows on the flanks behind the middle.
      const knee = t > 0.4 && t < 0.97 ? 0.13 * Math.sin(((t - 0.4) / 0.57) * Math.PI) * Math.exp(-((sn + 0.25) ** 2) * 9) : 0;
      const groove = sn < -0.55 ? 0.34 * Math.exp(-(cs * cs) * 12) : 0;
      return [x, c + ((top - low) / 2) * Math.sign(sn) * Math.abs(sn) ** 0.8 * (1 - groove), w * Math.sign(cs) * Math.abs(cs) ** 0.72 * (1 - knee)];
    }));
  }
  k.finish(F.Own);
  skin(k, rows);
  // Rubber pads for the knees, the filler, fuel tap and mounts.
  k.with([X * 0.12, Y * 0.48, 0], () => {
    k.finish(F.Steel).turn([[-0.02, 0], [-0.02, 0.042], [0.0, 0.04], [0.005, 0.036], [0.0055, 0.031], [0.0055, 0]], "y");
    k.finish(F.Black).with([0, 0.0065, 0], () => k.cyl(0.03, 0.004, "y"));
    k.with([0.006, 0.0095, 0], () => k.finish(F.Chrome).cyl(0.011, 0.004, "y"));
    k.round(6, "y", () => k.with([0.0365, 0.0035, 0], () => k.finish(F.Steel).bolt(0.0028)));
  });
  k.with([-X * 0.12, -Y * 0.36, Z * 0.12], () => {
    k.finish(F.Black).cyl(0.032, 0.02, "y");
    k.finish(F.Black).tube([[0, -0.006, 0], [0, -0.024, 0], [-0.03, -0.026, 0]], 0.005, 0.008);
  });
  for (const z of [1, -1]) k.with([X * 0.33, -Y * 0.27, z * Z * 0.15], () => k.finish(F.Rubber).cyl(0.014, 0.03, "z"));
  k.with([-X * 0.47, -Y * 0.12, 0], () => k.finish(F.Black).box(0.036, 0.012, 0.05, 0.004));
}

function adblueTank(k: Kit, part: Part): void {
  const [X, Y, Z] = part.size;
  const o = rounded(X * 0.95, Z * 0.95, 0.06, 44);
  k.finish(F.Black);
  layers(k, o, "y", [[-Y / 2, -0.035], [-Y / 2 + 0.012, -0.01], [-Y * 0.3, -0.002], [-Y * 0.02, -0.002], [-Y * 0.02, 0.007], [Y * 0.0, 0.007], [Y * 0.0, -0.002], [Y * 0.36, -0.004], [Y * 0.41, -0.016], [Y * 0.42, -0.04]]);
  for (const z of [1, -1]) for (const x of [-0.27, 0, 0.27]) k.with([x * X, -Y * 0.24, z * Z * 0.474], () => k.finish(F.Black).box(0.024, Y * 0.36, 0.01, 0.004));
  const side = Math.sign(part.center[2]) || 1;
  k.with([X * 0.2, Y * 0.42, side * Z * 0.24], () => {
    k.finish(F.Black).cyl(0.032, 0.03, "y");
    k.with([0, 0.022, 0], () => {
      k.finish(F.Own).turn([[-0.01, 0], [-0.01, 0.04], [0.009, 0.04], [0.013, 0.035], [0.013, 0]], "y");
      k.round(14, "y", () => k.with([0.04, 0, 0], () => k.finish(F.Own).box(0.004, 0.016, 0.006, 0.001)));
    });
  });
  k.with([-X * 0.14, Y * 0.42, 0], () => {
    k.finish(F.Black).cyl(0.06, 0.016, "y");
    k.finish(F.Steel).with([0, 0.008, 0], () => k.ring(0.058, 0.046, 0.006, "y"));
    k.with([0, 0.022, 0], () => k.finish(F.Black).box(0.05, 0.03, 0.04, 0.005));
    for (const z of [0.024, -0.024]) k.finish(F.Black).tube([[0.02, 0.006, z], [0.02, 0.034, z], [0.07, 0.034, z]], 0.006, 0.01);
  });
  for (const x of [-0.24, 0.24]) {
    k.finish(F.Steel);
    layers(k, rounded(Z * 0.95, Y * 0.92, 0.05, 40).map((p): P2 => [p[0], p[1] - Y * 0.035]), "x", [[x * X - 0.018, -0.002], [x * X - 0.018, 0.0035], [x * X + 0.018, 0.0035], [x * X + 0.018, -0.002]]);
  }
}

function fillerNeck(k: Kit, tube: Tube, layout: CarLayout): void {
  const tank = partOf(layout, "fuel-tank");
  const foot = tank ? fillerFoot(layout, tank) : null;
  const end = tube.points[tube.points.length - 1]!;
  const r = tube.radius;
  const safe = inside(layout, r);
  const wheel = layout.wheels.find((w) => !w.front && w.center[2] < 0 && !w.tucked);
  let pts = tube.points;
  if (foot && wheel) {
    // Up inside the wheel arch, over the tyre, out to the cap.
    const z = wheel.center[2] + wheel.width / 2 + r + 0.03;
    const top = Math.max(wheel.radius * 2 + r + 0.05, end[1] - 0.09);
    pts = [foot, [foot[0] - 0.05, foot[1] + 0.02, foot[2] * 0.6 + z * 0.4], [Math.max(end[0] + 0.1, foot[0] - 0.12), Math.min(end[1], top) - 0.03, z], [end[0] + 0.02, end[1] - 0.012, (end[2] + z) / 2], end].map((p, i) => (i === 0 ? p : safe(p as Vec3))) as Vec3[];
  }
  const path = smooth(pts, 0.1, k.quality);
  const L = lengthOf(path);
  k.finish(F.Black);
  sweep(k, cut(path, 0, L - 0.012), (t) => r * (t > 0.9 ? 1 + (t - 0.9) * 2 : 1));
  // A soft piece at the tank.
  const soft = cut(path, 0.012, Math.min(0.1, L * 0.3));
  k.finish(F.Rubber);
  sweep(k, soft, r * 1.14);
  for (const d of [0.012, lengthOf(soft) - 0.012]) {
    const q = along(soft, d);
    aim(k, q.p, q.d, () => hoseClamp(k, r * 1.14));
  }
  // The thin breather beside it, back into the neck below the cap.
  const line = beside(cut(path, 0.03, L * 0.93), r + 0.0095, 0);
  k.finish(F.Black);
  sweep(k, line, 0.0062);
  const [a, b] = [along(path, L * 0.955).p, line[line.length - 1]!];
  k.tube([b, a], 0.0062, 0);
  for (const t of [0.4, 0.68]) {
    const q = along(path, L * t);
    aim(k, q.p, q.d, () => {
      k.finish(F.Black).ring(r + 0.003, r - 0.001, 0.014);
      k.with([0, r + 0.008, 0], () => k.box(0.014, 0.018, 0.02, 0.003));
    });
  }
  // The bowl in the side wall and the cap.
  const out: Vec3 = [0, 0, Math.sign(end[2]) || -1];
  aim(k, end, out, () => {
    k.finish(F.Black).turn([[-0.035, r * 1.2], [-0.012, r * 1.35], [0.004, r * 2.05], [0.007, r * 2.05], [0.005, r * 1.95], [-0.008, r * 1.3], [-0.008, 0]], "x");
    k.finish(F.Black).turn([[-0.01, 0], [-0.01, r * 1.18], [0.004, r * 1.18], [0.006, r * 1.1], [0.006, 0]], "x");
    k.with([0.012, 0, 0], () => k.finish(F.Own).box(0.014, r * 0.5, r * 1.9, 0.004));
    k.round(12, "x", () => k.with([-0.002, r * 1.18, 0], () => k.finish(F.Black).box(0.01, 0.0025, 0.005, 0)));
  });
}

function fuelLine(k: Kit, tube: Tube, layout: CarLayout): void {
  const r = Math.min(0.0055, tube.radius * 0.55) * (layout.heavy ? 1.25 : 1);
  const rail = partOf(layout, "fuel-rail");
  const tank = partOf(layout, "fuel-tank");
  const safe = inside(layout, 0.01);
  let pts = tube.points;
  if (rail && tank && !layout.heavy && layout.vehicle !== "moto") {
    const ai = rail.axis === "x" ? 0 : rail.axis === "z" ? 2 : 1;
    const z0 = tank.size[2] > tank.size[0] ? tank.size[2] * 0.2 : tank.center[2];
    const e: Vec3 = [...rail.center];
    const engine = partOf(layout, "engine")!;
    // Up beside the engine, into the end of the rail.
    const ahead = Math.sign(rail.center[0] - tank.center[0]) || 1;
    const y = layout.hull.profile.clearance + 0.05;
    const lane = clamp(tubeOf(layout, "prop-shaft") ? 0.24 : 0.19, 0.12, 0.3);
    const top: Vec3 = [tank.center[0], tank.center[1] + tank.size[1] / 2 + 0.014, z0];
    const front = tank.center[0] + ahead * (tank.size[0] / 2 + 0.035);
    if (ai === 0) {
      e[0] += -ahead * (rail.size[0] / 2 + 0.004);
      const beside = engine.center[2] + engine.size[2] / 2 + 0.05;
      pts = [top, [front, top[1], z0], [front, y, lane], [e[0] - ahead * 0.16, y, lane], [e[0] - ahead * 0.09, e[1] - 0.12, beside], [e[0] - ahead * 0.05, e[1], e[2]], e];
    } else {
      e[2] += rail.size[0] / 2 + 0.004;
      const x = engine.center[0] - ahead * (engine.size[0] / 2 + 0.16);
      pts = [top, [front, top[1], z0], [front, y, lane], [x, y, lane], [x, e[1] - 0.06, lane], [e[0], e[1], e[2] + 0.06], e];
    }
    pts = pts.map((p, i) => (i === 0 || i === pts.length - 1 ? p : safe(p)));
  } else if (tank && layout.heavy) {
    pts = [[tank.center[0], tank.center[1] - 0.02, tank.center[2] - Math.sign(tank.center[2]) * tank.size[2] * 0.45], ...pts.slice(1)];
  }
  const path = smooth(pts, 0.05, k.quality);
  const gap = r * 1.7;
  const L = lengthOf(path);
  [gap, -gap].forEach((w, i) => {
    k.finish(i ? F.Black : F.Steel);
    sweep(k, beside(i ? cut(path, 0, L - 0.05) : path, 0, w), r);
  });
  for (let d = 0.22; d < L - 0.12; d += 0.38) {
    const q = along(path, d);
    aim(k, q.p, q.d, () => {
      k.finish(F.Black).box(0.016, r * 3.1, gap * 2 + r * 3.6, 0.002);
      k.with([0, r * 1.9, 0], () => k.box(0.012, r * 1.2, r * 2.6, 0.001));
    });
  }
  const q = along(path, -0.014);
  aim(k, q.p, q.d, () => k.finish(F.Brass).turn([[-0.012, 0], [-0.012, r * 1.7], [0.004, r * 1.7], [0.004, r * 1.35], [0.014, r * 1.35], [0.014, 0]], "x", 6));
  // The second line ends at the return union a hand's breadth earlier.
  const back = along(beside(path, 0, -gap), L - 0.05);
  aim(k, back.p, back.d, () => k.finish(F.Black).box(0.02, r * 2.8, r * 2.8, 0.002));
}

function thinLine(k: Kit, tube: Tube): void {
  const path = smooth(tube.points, 0.08, k.quality);
  k.finish(F.Black);
  sweep(k, path, tube.radius * 0.9);
  for (let d = 0.3; d < lengthOf(path) - 0.2; d += 0.4) clip(k, path, d, tube.radius * 0.9);
}

// --- Traction battery ------------------------------------------------------------------------

function tractionBattery(k: Kit, part: Part, layout: CarLayout): void {
  const [X, Y, Z] = part.size;
  // Tall packs of trucks and roof packs are closed below; the top layer of
  // cells shows in all of them.
  const flat = Math.min(Y, 0.24);
  const s = clamp(flat / 0.12, 1, 1.6);
  const top = Y / 2;
  const floorPack = X > 1.4 && Z > 1.1;
  const rail = floorPack ? Math.min(0.075, Z * 0.06) : 0.012;
  const wide = Z - rail * 2;
  const o = rounded(X - 0.01, wide, 0.035, 44);
  const inner = (g: number) => grown(o, -0.014 + g);
  const deck = top - 0.03 * s;
  // The tray: cooling plate, floor and walls with a flange for the lid.
  k.finish(F.Alu);
  layers(k, o, "y", [[-Y / 2, -0.006], [-Y / 2 + 0.006, 0], [deck, 0], [deck, 0.0]], [true, false]);
  layers(k, o, "y", [[top - 0.062 * s, -0.012], [deck, -0.012]], [false, false]);
  k.finish(F.Alu).with([0, deck, 0], () => k.plate(grown(o, 0.004), 0.006, "y", 0.001, [inner(0.002)]));
  k.finish(F.Rubber).with([0, deck + 0.0038, 0], () => k.plate(grown(o, -0.003), 0.0022, "y", 0, [inner(0.004)]));
  // The floor under the modules, dark, so that the inside reads as depth.
  const base = Math.max(-Y / 2 + 0.014, top - 0.03 * s - 0.095 * s);
  k.finish(F.Iron).with([0, base, 0], () => k.plate(inner(0.001), 0.004, "y", 0));
  const bolts = Math.round(clamp((X + Z) / 0.09, 12, 46));
  for (const { p } of spread(grown(o, -0.004), bolts, 0.5)) k.with([p[0], deck + 0.004, p[1]], () => k.finish(F.Steel).bolt(0.0042 * s));
  // Crash rails along the sides: hollow sections with their chambers.
  if (floorPack) for (const z of [1, -1]) k.with([0, 0, z * (Z / 2 - rail / 2)], () => {
    const h = Y * 0.72;
    const wall = 0.0045;
    const outline = rounded(rail, h, 0.008, 28);
    const cell = (cy: number) => rounded(rail - wall * 2.4, h / 2 - wall * 1.6, 0.005, 20).map((q): P2 => [q[0], q[1] + cy]);
    k.finish(F.Alu).with([0, -Y * 0.1, 0], () => k.plate(outline, X * 0.95, "x", 0.001, [cell(h / 4), cell(-h / 4)]));
    k.row(Math.round(X / 0.28), [0.28, 0, 0], () => k.with([0, -Y * 0.1 + h / 2, 0], () => k.finish(F.Steel).bolt(0.007)));
  });
  else for (const z of [1, -1]) {
    const count = Math.max(2, Math.round(X / 0.12));
    k.row(count, [X / (count + 0.3), 0, 0], () => k.with([0, -Y * 0.06, z * (wide / 2 + 0.002)], () => k.finish(F.Alu).box(0.012, Y * 0.72, 0.012, 0.002)));
    for (const x of [0.36, -0.36]) k.with([x * X, -Y / 2 + 0.012, z * (wide / 2 + 0.008)], () => {
      k.finish(F.Steel).box(0.05, 0.006, 0.03, 0.001);
      k.with([0, 0.003, z * 0.004], () => k.finish(F.Steel).bolt(0.006));
    });
  }
  // The modules in rows between cross members, the electronics at one end.
  const front = 0.13 * clamp(X / 1.2, 0.55, 1.1);
  const room = X - 0.05 - front;
  const cols = wide > 1.0 ? (wide > 1.35 ? 3 : 2) : wide > 0.55 ? 2 : 1;
  const rows = Math.max(1, Math.round(room / (floorPack || X > 1 ? 0.3 : 0.24)));
  const px = room / rows;
  const pz = (wide - 0.05) / cols;
  const mh = 0.075 * s;
  const my = base + 0.002 + mh / 2;
  const at = (i: number, j: number): Vec3 => [-X / 2 + 0.022 + px * (i + 0.5), my, (j - (cols - 1) / 2) * pz];
  for (let i = 1; i <= rows; i++) k.with([-X / 2 + 0.022 + px * i, base + mh * 0.5, 0], () => {
    k.finish(F.Alu).box(0.02, mh * 1.04, wide - 0.036, 0.003);
    const n = Math.round(wide / 0.24);
    k.row(n, [0, 0, wide / (n + 0.4)], () => k.with([0, mh * 0.52, 0], () => k.finish(F.Steel).bolt(0.0052)));
  });
  for (let i = 0; i < rows; i++) for (let j = 0; j < cols; j++) k.with(at(i, j), () => module(k, px - 0.036, mh, pz - 0.022, s));
  // Busbars in orange from module to module, in a meander.
  const links: Vec3[] = [];
  for (let i = 0; i < rows; i++) for (let j = 0; j < cols; j++) links.push(at(i, i % 2 ? cols - 1 - j : j));
  const pole = (c: Vec3, q: number): Vec3 => [c[0] + q * (px * 0.5 - 0.034), my + mh / 2 + 0.006, c[2]];
  links.forEach((c, i) => {
    const d = links[i + 1];
    if (!d) return;
    const same = Math.abs(d[0] - c[0]) < 1e-6;
    const [a, b] = same ? [pole(c, i % 2 ? -1 : 1), pole(d, i % 2 ? -1 : 1)] : [pole(c, 1), pole(d, -1)];
    const lift = 0.013 * s;
    const path = smooth([a, [a[0], a[1] + lift, a[2]], [b[0], b[1] + lift, b[2]], b], 0.012, k.quality);
    k.finish(F.Orange);
    const w = 0.018 * s;
    const level = path.filter((p) => p[1] > a[1] + lift * 0.5);
    rib(k, level, level.map((): Vec3 => [0, 1, 0]), 0.003, w);
    for (const p of [a, b]) k.with([p[0], p[1] + lift * 0.42, p[2]], () => slab(k, same ? w : 0.005, lift * 1.25, same ? 0.005 : w, 0.001));
  });
  // The junction box with contactors, the main fuse, the service plug and
  // the plugs of the cables.
  const jx = X / 2 - front / 2 - 0.012;
  k.with([jx, base + 0.002, 0], () => {
    const w = Math.min(wide * 0.5, 0.42);
    k.finish(F.Black).with([0, mh * 0.42, wide * 0.1], () => k.box(front * 0.8, mh * 0.84, w, 0.006));
    k.with([0, mh * 0.84, wide * 0.1], () => {
      for (const z of [-0.3, -0.06]) k.with([0, 0.008, z * w], () => {
        k.finish(F.Light).box(front * 0.46, 0.018, w * 0.17, 0.004);
        k.finish(F.Copper).with([0, 0.0105, 0], () => k.box(front * 0.56, 0.003, w * 0.07, 0.0008));
      });
      k.with([0, 0.01, w * 0.2], () => {
        k.finish(F.Light).cyl(0.0105, front * 0.42, "x");
        for (const x of [1, -1]) k.with([x * front * 0.26, 0, 0], () => k.finish(F.Copper).cyl(0.0112, front * 0.1, "x"));
      });
      k.finish(F.Orange).with([0, 0.006, w * 0.4], () => k.box(front * 0.62, 0.008, 0.016, 0.002));
    });
    k.finish(F.Alu).with([0, mh * 0.34, -wide * 0.33], () => k.box(front * 0.72, mh * 0.6, wide * 0.2, 0.004));
    for (const z of [-0.06, 0, 0.06]) k.with([front * 0.1, mh * 0.66, -wide * 0.33 + z * wide], () => k.finish(F.Black).box(front * 0.3, 0.012, wide * 0.04, 0.002));
    // Orange leads from the first modules to the box.
    const c = links[links.length - 1]!;
    k.finish(F.Orange).tube([[c[0] + px * 0.5 - 0.034 - jx, mh + 0.01, c[2]], [c[0] + px * 0.5 - jx + 0.02, mh + 0.02, c[2]], [-front * 0.3, mh + 0.02, c[2] * 0.4 + wide * 0.02], [-front * 0.2, mh * 0.9, wide * 0.1 - w * 0.3]], 0.0068 * s, 0.03);
  });
  k.with([X / 2 - 0.05, deck + 0.004, -wide * 0.12], () => {
    k.finish(F.Alu).box(0.06, 0.01, 0.075, 0.003);
    k.with([0, 0.018, 0], () => {
      k.finish(F.Orange).box(0.046, 0.028, 0.056, 0.006);
      k.with([0, 0.016, 0], () => k.box(0.014, 0.012, 0.062, 0.004));
    });
  });
  // The cooling plate under the cells and its unions at the front.
  k.finish(F.Alu).with([0, -Y / 2 + 0.002, 0], () => k.row(cols * 4, [0, 0, wide / (cols * 4 + 0.6)], () => k.box(X * 0.92, 0.0065, wide / (cols * 4) * 0.45, 0.002)));
  for (const z of [0.3, 0.38]) k.with([X / 2 - 0.004, -Y * 0.22, z * wide], () => {
    k.finish(F.Alu).box(0.012, 0.034, 0.034, 0.003);
    k.finish(F.Own).turn([[0.004, 0], [0.004, 0.0105], [0.022, 0.0105], [0.025, 0.012], [0.03, 0.0105], [0.03, 0]].reverse() as P2[], "x");
  });
  // The plugs on the wall where the cables start.
  for (const m of layout.parts.filter((p) => p.id.startsWith("motor-"))) {
    if (part.id !== "hv-battery") break;
    const q = batteryPlug(part, m);
    for (const w of [1, -1]) k.with([q[0] - part.center[0], q[1] - part.center[1], q[2] - part.center[2] + w * 0.024], () => {
      k.finish(F.Alu).with([0, -0.026, 0], () => k.cyl(0.0185, 0.012, "y"));
      k.finish(F.Orange).turn([[-0.024, 0], [-0.024, 0.0145], [-0.008, 0.0145], [-0.006, 0.016], [0.004, 0.016], [0.008, 0.0125], [0.008, 0]], "y");
    });
  }
}

// A module: end plates, the cells between them, tie bands and poles.
function module(k: Kit, X: number, Y: number, Z: number, s: number): void {
  const plate = 0.009 * s;
  slab(k.finish(F.Fabric), X - plate * 2, Y * 0.94, Z * 0.96, 0.002);
  for (const x of [1, -1]) k.with([x * (X / 2 - plate / 2), 0, 0], () => {
    slab(k.finish(F.Alu), plate, Y * 0.98, Z * 0.97, 0.0018);
    for (const z of [1, -1]) k.with([0, Y * 0.49, z * Z * 0.41], () => k.finish(F.Steel).turn([[0, 0.0042 * s], [0.0034 * s, 0.0042 * s], [0.0034 * s, 0]], "y", 6));
  });
  for (const z of [1, -1]) k.with([0, Y * 0.05, z * Z * 0.482], () => slab(k.finish(F.Alu), X - plate, Y * 0.42, 0.0024, 0.0006));
  // Cells: a cap with its vent for each, the plastic rail with the sense
  // leads over them.
  const n = Math.round(clamp((X - plate * 2) / 0.021, 5, 14) * Math.max(0.6, k.quality));
  const step = (X - plate * 2) / n;
  for (const z of [1, -1]) k.with([0, Y * 0.47, z * Z * 0.25], () => k.row(n, [step, 0, 0], () => slab(k.finish(F.Alu), step * 0.8, 0.0034, Z * 0.4, 0.0009)));
  k.with([0, Y * 0.485, 0], () => {
    slab(k.finish(F.Black), X - plate * 2.2, 0.0075, Z * 0.085, 0.0015);
    k.with([0, 0.0042, 0], () => slab(k.finish(F.Own), X * 0.5, 0.0016, Z * 0.05, 0.0004));
  });
  for (const z of [0.36, -0.36]) k.with([0, Y * 0.49, z * Z], () => k.row(Math.ceil(n / 2), [step * 2, 0, 0], () => slab(k.finish(F.Copper), step * 1.5, 0.003, Z * 0.07, 0.0007)));
  for (const x of [1, -1]) k.with([x * (X / 2 - plate - 0.007), Y * 0.5 + 0.002, 0], () => {
    slab(k.finish(F.Orange), 0.015 * s, 0.009, 0.026 * s, 0.002);
  });
}

// Where the cables to a motor leave the battery: on its deck, at the end
// nearer to the motor.
function batteryPlug(pack: Part, motor: Part): Vec3 {
  const dir = Math.sign(motor.center[0] - pack.center[0]) || 1;
  const reach = pack.size[0] / 2;
  const past = Math.abs(motor.center[0] - pack.center[0]) + motor.size[1] / 2;
  const x = Math.min(reach - 0.035, Math.max(reach * 0.3, past - motor.size[1] - 0.1));
  return [pack.center[0] + dir * x, pack.center[1] + pack.size[1] / 2 + 0.004, pack.center[2] + pack.size[2] * 0.26];
}

function hvCable(k: Kit, tube: Tube, layout: CarLayout): void {
  const i = tube.id.replace("hv-cable-", "");
  const motor = partOf(layout, `motor-${i}`);
  const inverter = partOf(layout, `inverter-${i}`);
  const pack = partOf(layout, "hv-battery");
  const r = tube.radius * 0.68;
  const safe = inside(layout, r);
  if (!motor || !inverter || !pack) return cable(k, smooth(tube.points, 0.06, k.quality), r, F.Orange);
  const s = Math.min(1.4, inverter.size[1] / 0.1);
  const toMotor = Math.sign(motor.center[0] - inverter.center[0]) || 1;
  const from = batteryPlug(pack, motor);
  const end: Vec3 = add(inverter.center, [toMotor * inverter.size[0] * 0.12, -inverter.size[1] * 0.16 - 0.02 * s, inverter.size[2] / 2 + 0.054 * s]);
  const far = Math.abs(from[0] - end[0]) > 0.9 && !layout.heavy && pack.size[0] < 1.4;
  const y = layout.hull.profile.clearance + 0.055;
  const mid: Vec3[] = far
    ? (() => {
        const dir = Math.sign(end[0] - from[0]);
        const edge = pack.center[0] + dir * (pack.size[0] / 2 + 0.05);
        return [[edge, from[1] + 0.03, from[2]], [edge + dir * 0.02, y, from[2]], [end[0] - dir * 0.52, y, from[2]], [end[0] - dir * 0.14, end[1] - 0.05, end[2] + 0.035]] as Vec3[];
      })()
    : [[from[0], from[1] + 0.05, from[2]], [(from[0] + end[0]) / 2, Math.max(from[1] + 0.05, end[1] - 0.05), (from[2] + end[2]) / 2 + 0.03]];
  for (const w of [1, -1]) {
    const a = add(from, [0, 0.006, w * 0.024]);
    const b = add(end, [w * 0.024 * s, 0.006 * s, -0.01 * s]);
    const pts = [a, ...mid.map((p, q): Vec3 => safe(add(p, q === mid.length - 1 && !far ? [w * 0.012, 0, w * 0.006] : [w * 0.004, 0, w * 0.013]))), add(b, [0, -0.012, 0.03 * s]), b];
    const path = smooth(pts, far ? 0.11 : 0.055, k.quality);
    cable(k, path, r, F.Orange);
    if (w > 0) for (let d = 0.28; d < lengthOf(path) - 0.2; d += 0.42) {
      const q = along(path, d);
      aim(k, add(q.p, [0, 0, -0.013]), q.d, () => {
        k.finish(F.Black).box(0.018, r * 3, 0.026 + r * 3.2, 0.003);
        k.with([0, r * 1.5, 0], () => k.finish(F.Steel).bolt(0.004));
      });
    }
  }
}

function cable(k: Kit, path: Vec3[], r: number, finish: Finish): void {
  k.finish(finish);
  sweep(k, path, r);
}

// --- Electrics -----------------------------------------------------------------------------------

// A 12 V battery standing on the origin's plane, terminals up; poles: where
// plus and minus stand on the lid.
function battery(k: Kit, X: number, Y: number, Z: number, plus: P2, minus: P2, s: number, accent: boolean): void {
  const lid = Y * 0.27;
  const body = rounded(X - 0.012 * s, Z - 0.012 * s, 0.008 * s, 32);
  k.finish(F.Black);
  layers(k, body, "y", [[-Y / 2, -0.004 * s], [-Y / 2 + 0.004 * s, -0.001], [-Y / 2 + 0.022 * s, -0.001], [-Y / 2 + 0.0225 * s, -0.005 * s], [lid, -0.004 * s]]);
  // Vertical ribs on the walls.
  const nx = Math.round(clamp(X / 0.03, 3, 14));
  const nz = Math.round(clamp(Z / 0.03, 2, 10));
  const h = lid + Y / 2 - 0.036 * s;
  const y = -Y / 2 + 0.026 * s + h / 2;
  for (const q of [1, -1]) {
    k.with([0, y, q * (Z / 2 - 0.0105 * s)], () => k.row(nx, [(X * 0.9) / nx, 0, 0], () => k.finish(F.Black).box(0.0035 * s, h, 0.005 * s, 0.001)));
    k.with([q * (X / 2 - 0.0105 * s), y, 0], () => k.row(nz, [0, 0, (Z * 0.88) / nz], () => k.finish(F.Black).box(0.005 * s, h, 0.0035 * s, 0.001)));
  }
  // The lid with its raised middle, the label in the colour of the group.
  const roof = Y * 0.4;
  k.finish(F.Black);
  layers(k, rounded(X, Z, 0.01 * s, 32), "y", [[lid, 0], [roof - 0.004 * s, 0], [roof, -0.004 * s]]);
  const toward = Math.sign(plus[1]) || -1;
  const deep = Z * 0.46;
  k.with([0, roof, -toward * (Z / 2 - deep / 2 - 0.01 * s)], () => {
    k.finish(F.Black).with([0, 0.005 * s, 0], () => k.box(X * 0.93, 0.013 * s, deep, 0.004 * s));
    k.finish(accent ? F.Own : F.Light).with([0, 0.0118 * s, 0], () => k.box(X * 0.5, 0.0015, deep * 0.62, 0.0006));
    for (const x of [-0.4, -0.34, 0.34, 0.4]) k.with([x * X, 0.0115 * s, 0], () => k.finish(F.Black).cyl(0.0075 * s, 0.003 * s, "y"));
  });
  k.with([X * 0.38, roof + 0.0015, toward * Z * 0.05], () => k.finish(F.Chrome).cyl(0.006 * s, 0.004 * s, "y"));
  // The poles with their clamps; the plus side under a red cover.
  for (const [p, red] of [[plus, true], [minus, false]] as const) k.with([p[0], roof, p[1]], () => {
    k.finish(F.Steel).turn([[0, 0], [0, 0.0105 * s], [0.02 * s, 0.0088 * s], [0.0215 * s, 0.0078 * s], [0.0215 * s, 0]].reverse() as P2[], "y");
    const out = Math.sign(p[0]) || 1;
    k.with([0, 0.0095 * s, 0], () => {
      k.finish(F.Brass).ring(0.0165 * s, 0.0095 * s, 0.013 * s, "y");
      k.with([out * 0.021 * s, 0, 0], () => {
        for (const z of [1, -1]) k.with([0, 0, z * 0.0052 * s], () => k.finish(F.Brass).box(0.018 * s, 0.0125 * s, 0.0042 * s, 0.001));
        k.finish(F.Steel).cyl(0.003 * s, 0.026 * s, "z");
        k.with([0, 0, 0.0072 * s], () => k.finish(F.Steel).bolt(0.0044 * s, "z"));
      });
      k.with([-out * 0.021 * s, 0, 0], () => k.finish(F.Brass).box(0.02 * s, 0.009 * s, 0.018 * s, 0.002));
      if (red) k.with([-out * 0.03 * s, 0.001, 0], () => {
        k.finish(F.Red).box(0.02 * s, 0.019 * s, 0.032 * s, 0.004 * s);
      });
    });
  });
}

function battery12(k: Kit, part: Part, layout: CarLayout): void {
  const [X, Y, Z] = part.size;
  if (layout.heavy) {
    // Two batteries in the box on the frame, linked to 24 V.
    const bz = Z * 0.43;
    const by = Y * 0.82;
    k.finish(F.Iron).with([0, -Y / 2 + 0.012, 0], () => k.box(X, 0.022, Z, 0.004));
    for (const z of [1, -1]) k.with([0, -Y / 2 + 0.05, z * (Z / 2 - 0.004)], () => k.finish(F.Iron).box(X, 0.08, 0.008, 0.002));
    for (const x of [1, -1]) k.with([x * (X / 2 - 0.004), -Y * 0.3, 0], () => k.finish(F.Iron).box(0.008, Y * 0.36, Z, 0.002));
    for (const z of [1, -1]) k.with([0, -Y / 2 + 0.024 + by / 2, z * Z * 0.235], () => battery(k, X * 0.93, by, bz, [X * 0.32 * z, -z * bz * 0.3], [-X * 0.32 * z, -z * bz * 0.3], 1.5, z > 0));
    const top = -Y / 2 + 0.024 + by * 0.9 + 0.022;
    const l = Z * 0.235 - bz * 0.3;
    k.finish(F.Rubber).tube([[X * 0.32, top, l], [X * 0.32, top + 0.03, l], [X * 0.32, top + 0.03, -l], [X * 0.32, top, -l]], 0.009, 0.025);
    k.with([0, top + 0.012, 0], () => k.finish(F.Steel).box(0.045, 0.008, Z * 1.0, 0.002));
    for (const z of [1, -1]) {
      k.finish(F.Steel).tube([[0, top + 0.03, z * (Z / 2 - 0.01)], [0, -Y / 2 + 0.03, z * (Z / 2 - 0.01)]], 0.006, 0);
      k.with([0, top + 0.016, z * (Z / 2 - 0.01)], () => k.finish(F.Steel).bolt(0.0085));
    }
    return;
  }
  const s = clamp(Y / 0.19, 0.55, 1.4);
  const moto = layout.vehicle === "moto";
  // The poles where the layout starts the ground strap and puts the fuses.
  const px = X * (moto ? 0.36 : 0.31);
  const pz = moto ? -Z * 0.3 : -Z * 0.27;
  k.with([0, 0.0, 0], () => battery(k, X, Y, Z, [px, pz], [-px, pz], s, true));
  if (moto) return;
  // The tray, the hold-down at the foot and the handle.
  k.with([0, -Y / 2 + 0.002, 0], () => k.finish(F.Black).plate(rounded(X + 0.012, Z + 0.012, 0.012, 32), 0.008, "y", 0.0015));
  for (const z of [1, -1]) k.with([z * X * 0.12, -Y / 2 + 0.02 * s, z * (Z / 2 + 0.002)], () => {
    k.finish(F.Steel).box(0.05 * s, 0.026 * s, 0.012 * s, 0.003 * s);
    k.with([0, 0, z * 0.006 * s], () => k.finish(F.Steel).bolt(0.0058 * s, "z"), [z > 0 ? 0 : Math.PI, 0, 0]);
  });
  const hz = Z / 2 - 0.012 * s;
  k.finish(F.Black).tube([[-X * 0.27, Y * 0.36, hz], [-X * 0.27, Y * 0.4 + 0.018 * s, hz], [X * 0.27, Y * 0.4 + 0.018 * s, hz], [X * 0.27, Y * 0.36, hz]], 0.0038 * s, 0.018 * s);
}

// The fuses on the plus pole: strip fuses on studs under a cover that
// stands open.
function mainFuses(k: Kit, part: Part): void {
  const [X, Y, Z] = part.size;
  const s = X / 0.1;
  k.finish(F.Black).with([0, -Y * 0.28, 0], () => k.box(X * 0.96, Y * 0.36, Z * 0.94, 0.004 * s));
  for (const z of [1, -1]) k.with([0, -Y * 0.02, z * Z * 0.455], () => k.finish(F.Black).box(X * 0.96, Y * 0.34, Z * 0.035, 0.001));
  k.finish(F.Copper).with([-X * 0.33, -Y * 0.075, 0], () => k.box(X * 0.15, Y * 0.06, Z * 0.84, 0.0008));
  const n = 4;
  k.row(n, [0, 0, (Z * 0.84) / n], (i) => {
    k.with([0.01 * s, -Y * 0.02, 0], () => {
      k.finish(F.Copper).box(X * 0.72, Y * 0.045, (Z / n) * 0.42, 0.0006);
      k.finish([F.Red, F.Own, F.Light, F.Orange][i % 4]!).with([-X * 0.02, Y * 0.02, 0], () => k.box(X * 0.27, Y * 0.17, (Z / n) * 0.62, 0.0016 * s));
      for (const x of [-0.29, 0.26]) k.with([x * X, Y * 0.02, 0], () => k.finish(F.Steel).bolt(0.0038 * s));
    });
    k.with([X * 0.44, -Y * 0.12, 0], () => {
      k.finish(F.Black).cyl((Z / n) * 0.27, X * 0.16, "x");
      k.finish(i === 0 ? F.Red : F.Black).with([X * 0.1, 0, 0], () => k.cyl((Z / n) * 0.2, X * 0.12, "x"));
    });
  });
  // The hinged cover.
  k.with([-X * 0.47, Y * 0.0, 0], () => {
    k.finish(F.Red).with([-0.004 * s, Y * 0.46, 0], () => k.box(0.0035 * s, Y * 0.95, Z * 0.94, 0.0015));
    k.finish(F.Black).cyl(0.0028 * s, Z * 0.9, "z");
  }, [0, 0, 0.18]);
}

// The fuse box: rows of blade fuses and the relays, its open side along the
// thinnest direction.
function fuseBox(k: Kit, part: Part): void {
  const [X, Y, Z] = part.size;
  const up = Y < X && Y < Z;
  const deep = up ? Y : Z;
  const [w, h] = up ? [X, Z] : [X, Y];
  // Towards the driver's door in a car, into the vehicle in a bus.
  const face = up ? 0 : part.size[1] > 0.5 ? -Math.sign(part.center[2]) || 1 : Math.sign(part.center[2]) || 1;
  k.with([0, 0, 0], () => {
    const s = clamp(Math.min(w, h) / 0.14, 0.35, 2);
    const o = rounded(w * 0.96, h * 0.96, 0.01 * s, 32);
    k.finish(F.Black);
    layers(k, o, "z", [[-deep / 2, -0.006 * s], [-deep / 2 + 0.004 * s, 0], [deep * 0.06, 0], [deep * 0.06, 0.004 * s], [deep * 0.13, 0.004 * s], [deep * 0.13, -0.002 * s], [deep * 0.16, -0.002 * s]]);
    k.with([0, 0, deep * 0.25], () => k.finish(F.Black).plate(o, deep * 0.2, "z", 0.001, [grown(o, -0.0045 * s)]));
    const lip = deep * 0.16;
    const big = Math.min(w, h);
    const area = { w: w * 0.86, h: h * 0.86 };
    // Relays along the top, fuses in rows below.
    const tall = big > 0.05;
    const relayH = tall ? area.h * 0.3 : 0;
    const colours: Finish[] = [F.Red, F.Own, F.Brass, F.Light, F.Copper, F.Orange, F.Own, F.Red, F.Light];
    if (tall) {
      const n = Math.max(3, Math.round(area.w / (relayH * 0.86)));
      k.with([0, area.h / 2 - relayH / 2, lip], () => k.row(n, [area.w / n, 0, 0], (i) => {
        const d = deep * 0.3;
        k.finish(i % 3 === 1 ? F.Light : F.Black).with([0, 0, d / 2], () => k.box((area.w / n) * 0.84, relayH * 0.84, d, 0.0022 * s));
        k.finish(F.Steel).with([0, 0, d + 0.0003], () => k.box((area.w / n) * 0.5, relayH * 0.32, 0.0008, 0));
      }));
    }
    const room = area.h - relayH - (tall ? 0.004 * s : 0);
    const unit = clamp(0.0155 * s ** 0.5, 0.008, 0.03);
    const rows = Math.max(1, Math.round(room / (unit * 1.55)));
    const cols = Math.max(3, Math.round(area.w / (unit * 0.62)));
    const [cw, rh] = [area.w / cols, room / rows];
    for (let r = 0; r < rows; r++) k.with([0, -area.h / 2 + rh * (r + 0.5), lip], () => {
      k.finish(F.Fabric).box(area.w, rh * 0.9, deep * 0.05, 0.0006);
      k.row(cols, [cw, 0, 0], (i) => {
        if ((i * 7 + r * 5) % 11 === 3) return;
        const d = deep * 0.22;
        k.finish(colours[(i * 5 + r * 3 + ((i * r) % 4)) % colours.length]!).with([0, 0, d / 2], () => {
          slab(k, cw * 0.56, d, rh * 0.74, 0.0006);
          k.with([0, d / 2 + 0.0008, 0], () => slab(k, cw * 0.7, 0.002, rh * 0.5, 0.0004));
        }, [Math.PI / 2, 0, 0]);
      });
    });
    // The plugs of the harness on the back, latches at the sides.
    const n = Math.max(2, Math.round(w / (0.045 * s)));
    k.with([0, -h * 0.2, -deep / 2], () => k.row(n, [(w * 0.84) / n, 0, 0], () => k.finish(F.Black).box(((w * 0.84) / n) * 0.8, h * 0.3, deep * 0.16, 0.002 * s)));
    for (const x of [1, -1]) k.with([x * w * 0.485, 0, deep * 0.1], () => k.finish(F.Black).box(0.004 * s, h * 0.2, deep * 0.4, 0.001));
    for (const x of [1, -1]) k.with([x * w * 0.4, h * 0.5, -deep * 0.2], () => {
      k.finish(F.Black).box(0.02 * s, 0.014 * s, 0.006 * s, 0.001);
      k.with([0, 0.002, 0.003 * s], () => k.finish(F.Steel).bolt(0.0036 * s, "z"));
    });
  }, up ? [-Math.PI / 2, 0, 0] : [0, face > 0 ? 0 : Math.PI, 0]);
}

function groundPoint(k: Kit, part: Part): void {
  const s = part.size[0] / 0.04;
  k.with([0, -0.006 * s, 0], () => {
    k.finish(F.Steel).with([0, -0.006 * s, 0], () => k.box(0.038 * s, 0.004 * s, 0.038 * s, 0.001));
    k.finish(F.Steel).cyl(0.0036 * s, 0.034 * s, "y");
    for (const [y, a] of [[0, 0.4], [0.0026, 2.5]] as const) k.with([0, y * s, 0], () => {
      k.finish(F.Copper).plate(band([[0, 0, 0.0092 * s], [0.013 * s, 0, 0.0052 * s]], 28), 0.0022 * s, "y", 0.0004);
      k.with([0.018 * s, 0.002 * s, 0], () => k.finish(F.Copper).cyl(0.0052 * s, 0.014 * s, "x"));
    }, [0, a, 0]);
    k.with([0, 0.004 * s, 0], () => k.finish(F.Steel).bolt(0.0072 * s));
  });
}

// A clip that holds a line: a band round it and its foot.
function clip(k: Kit, path: Vec3[], dist: number, r: number): void {
  const q = along(path, dist);
  aim(k, q.p, q.d, () => {
    k.finish(F.Black).ring(r + 0.0026, r - 0.001, 0.011, "x", 0.0005);
    k.with([0, r + 0.0055, 0], () => k.box(0.011, 0.008, 0.013, 0.002));
    k.with([0, r + 0.0115, 0], () => k.cyl(0.0034, 0.007, "y"));
  });
}

const WIRES: Finish[] = [F.Red, F.Own, F.Brass, F.Light, F.Copper, F.Rubber];

// A plug at the end of a line, its face along +x.
function plug(k: Kit, s: number): void {
  k.finish(F.Rubber).with([-0.012 * s, 0, 0], () => k.box(0.006 * s, 0.017 * s, 0.026 * s, 0.002 * s));
  k.finish(F.Black).box(0.02 * s, 0.02 * s, 0.03 * s, 0.0025 * s);
  k.with([0.015 * s, 0, 0], () => k.box(0.014 * s, 0.0165 * s, 0.0265 * s, 0.002 * s));
  k.with([0.002 * s, 0.0115 * s, 0], () => k.box(0.018 * s, 0.0032 * s, 0.01 * s, 0.001));
}

// The end of a bundle: the wires fan out of the tape into a plug.
function tail(k: Kit, path: Vec3[], r: number, s: number, wires = 5): void {
  const L = lengthOf(path);
  const room = Math.min(0.05 * s, L * 0.4);
  const a = along(path, L - room);
  aim(k, a.p, a.d, () => {
    const l = room - 0.012 * s;
    for (let i = 0; i < wires; i++) {
      const t = wires > 1 ? i / (wires - 1) - 0.5 : 0;
      const g = (i % 2 ? 1 : -1) * 0.0032 * s;
      k.finish(WIRES[i % WIRES.length]!).tube([[-0.004, g * 0.4, t * r], [l * 0.3, g * 0.6, t * r * 1.4], [l * 0.75, g, t * 0.02 * s], [l + 0.004, g, t * 0.02 * s]], 0.0014 * s ** 0.5, 0.01);
    }
    k.with([0.0, 0, 0], () => k.finish(F.Rubber).cyl(r * 1.12, 0.012, "x", r * 0.8));
    k.with([l + 0.012 * s, 0, 0], () => plug(k, s));
  });
}

// A wiring bundle: a cloth sleeve, tape at regular places and where it
// branches, clips to the body; ends: what stands at the start and the end.
function bundle(k: Kit, points: Vec3[], r: number, ends: [boolean, boolean], bend = 0.05, conduit = false): Vec3[] {
  const path = smooth(points, bend, k.quality);
  const L = lengthOf(path);
  const s = clamp(r / 0.0095, 0.75, 1.7);
  const cutEnd = (on: boolean) => (on ? Math.min(0.05 * s, L * 0.4) : 0);
  const body = cut(path, cutEnd(ends[0]), L - cutEnd(ends[1]));
  const l = lengthOf(body);
  if (conduit) {
    const n = Math.round(Math.min(l / (r * 0.75), 90));
    const even = Array.from({ length: n * 3 + 1 }, (_, i) => along(body, (l * i) / (n * 3)).p);
    k.finish(F.Black);
    sweep(k, even, (t) => (Math.round(t * n * 3) % 3 === 2 ? r * 0.86 : r));
  } else {
    k.finish(F.Fabric);
    sweep(k, body, r);
  }
  // Tape: a short wrap, a little thicker, every hand's breadth.
  for (let d = 0.06; d < l - 0.03; d += conduit ? 0.24 : 0.13) {
    const q = along(body, d);
    aim(k, q.p, q.d, () => k.finish(F.Rubber).turn([[-0.011, r * 0.98], [-0.0105, r * 1.07], [-0.001, r * 1.07], [0.0, r * 1.12], [0.0105, r * 1.12], [0.011, r * 0.98]], "x"));
  }
  for (let d = 0.16; d < l - 0.08; d += 0.42) clip(k, body, d, r);
  if (ends[1]) tail(k, path, r, s);
  if (ends[0]) tail(k, [...path].reverse(), r, s);
  return path;
}

// The taped knot where strands part.
function knot(k: Kit, p: Vec3, r: number): void {
  k.with(p, () => k.finish(F.Rubber).sphere(r * 1.45, [1.25, 1, 1]));
}

// A battery cable with crimped lugs.
function lugged(k: Kit, points: Vec3[], r: number, finish: Finish, bend = 0.04): Vec3[] {
  const path = smooth(points, bend, k.quality);
  const L = lengthOf(path);
  const lug = Math.min(0.022, L * 0.2);
  k.finish(finish);
  sweep(k, cut(path, lug, L - lug), r);
  for (const e of [0, 1]) {
    const q = along(path, e ? L : 0);
    aim(k, q.p, e ? q.d : [-q.d[0], -q.d[1], -q.d[2]], () => {
      k.finish(F.Rubber).with([-lug * 1.25, 0, 0], () => k.cyl(r * 1.14, lug * 1.1, "x"));
      k.finish(F.Copper).with([-lug * 0.55, 0, 0], () => k.cyl(r * 0.8, lug * 0.9, "x"));
      k.finish(F.Copper).plate(band([[0, 0, r * 1.05], [-lug * 0.5, 0, r * 0.6]], 24), 0.0028, "y", 0.0004);
      k.with([0, 0.0014, 0], () => k.finish(F.Steel).bolt(Math.min(0.0055, r * 0.6)));
    });
  }
  return path;
}

// The line of a motorcycle harness, led under the tank instead of through it.
function underTank(points: Vec3[], tank: Part): Vec3[] {
  const [hx, hy] = [tank.size[0] / 2 + 0.006, tank.size[1] / 2 + 0.012];
  const low = tank.center[1] - tank.size[1] / 2 - 0.012;
  const out: Vec3[] = [];
  let under = false;
  for (const p of points) {
    const hit = Math.abs(p[0] - tank.center[0]) < hx && Math.abs(p[1] - tank.center[1]) < hy;
    if (hit) out.push([p[0], low, p[2]]);
    else {
      if (under) out.push([tank.center[0] + Math.sign(p[0] - tank.center[0]) * (hx + 0.035), low, p[2]]);
      out.push(p);
    }
    under = hit;
  }
  return out;
}

// How far out the wheels of an axle stand; for a wheel under the middle of
// the body, where one at its side would.
const sideOf = (layout: CarLayout, w?: Wheel) => (w?.tucked ? layout.hull.width / 2 - 0.12 : Math.abs(w?.center[2] ?? 0.7));

interface Bay { wide: boolean; rearBattery: boolean; low: number; sill: number }
function bayOf(layout: CarLayout): Bay {
  const engine = partOf(layout, "engine");
  const battery = partOf(layout, "battery12");
  const rear = layout.wheels.find((w) => !w.front);
  return {
    wide: !!engine && crossways(engine),
    rearBattery: !!battery && battery.center[0] < layout.rearAxle + 0.4,
    low: layout.hull.profile.clearance + 0.1,
    sill: sideOf(layout, rear) - (rear?.width ?? 0.2) / 2 - 0.06,
  };
}

// The way of a thick cable from the front battery to the starter: down in
// front of a transverse gearbox, beside a longitudinal engine.
function toStarter(layout: CarLayout, from: Vec3): Vec3[] {
  const starter = partOf(layout, "starter")!;
  const engine = partOf(layout, "engine")!;
  const b = bayOf(layout);
  const c = starter.center;
  const front = Math.abs(engine.center[0] - layout.frontAxle) < 0.6;
  if (b.rearBattery) {
    const z = Math.sign(from[2]) * Math.min(b.sill - 0.02, 0.54);
    return [from, [from[0] + 0.05, from[1] - 0.06, z], [from[0] + 0.12, b.low, z], [c[0] - 0.24, b.low, z], [c[0] - 0.08, c[1] + 0.02, c[2] + Math.sign(z) * 0.08], add(c, [0, starter.size[1] * 0.3, Math.sign(z) * starter.size[1] * 0.5])];
  }
  if (b.wide && front) {
    const x = engine.center[0] + engine.size[0] / 2 - 0.005;
    const z = engine.center[2] + engine.size[2] / 2 + 0.045;
    return [from, [from[0] + 0.05, from[1] - 0.02, from[2] - 0.09], [x, Math.min(from[1] - 0.06, engine.center[1] + 0.19), z + 0.03], [x, c[1] + 0.06, z], [c[0] + 0.05, c[1] + 0.01, c[2] + 0.02]];
  }
  if (front) {
    // Under the front of the engine to its other side.
    const z = engine.center[2] + engine.size[2] / 2 + 0.06;
    const y = engine.center[1] - engine.size[1] / 2 - 0.06;
    const x = engine.center[0] - engine.size[0] / 2 - 0.2;
    return [from, [from[0], from[1] - 0.1, Math.max(z, from[2] - 0.04)], [c[0] + 0.1, y + 0.12, z], [x + 0.1, y, z * 0.7], [x + 0.1, y, c[2] - 0.02], add(c, [-0.02, -0.01, -starter.size[1] * 0.45])];
  }
  const z = Math.sign(from[2]) * Math.min(b.sill - 0.02, 0.54);
  return [from, [from[0] - 0.1, b.low, z], [c[0] + 0.3, b.low, z], [c[0] + 0.06, c[1], c[2] + 0.06], c];
}

function wiring(k: Kit, tube: Tube, layout: CarLayout): boolean {
  const r = tube.radius;
  const safe = inside(layout, r);
  const fix = (pts: Vec3[]): Vec3[] => pts.map((p, i) => (i === 0 || i === pts.length - 1 ? p : safe(p)));
  const car = layout.vehicle === "car" && !layout.heavy;
  const branches = tube.branches ?? [];
  const b = bayOf(layout);
  const first = tube.points[0]!;
  const last = tube.points[tube.points.length - 1]!;
  switch (tube.id) {
    case "ground": {
      const minus = first;
      lugged(k, tube.points, r * 0.85, F.Rubber);
      for (const s of branches) {
        const end = s[s.length - 1]!;
        const box = partOf(layout, "gearbox");
        const engine = partOf(layout, "engine");
        if (!car || !box || !engine) {
          lugged(k, s, r * 0.85, F.Rubber);
        } else if (b.rearBattery) {
          const z = Math.sign(minus[2]) * Math.min(b.sill - 0.055, 0.5);
          const x = engine.center[0] - engine.size[0] / 2;
          lugged(k, fix([minus, [minus[0] + 0.02, minus[1] - 0.1, z], [minus[0] + 0.16, b.low, z], [x - 0.3, b.low, z], [x - 0.1, engine.center[1] - 0.06, engine.center[2] + Math.sign(z) * (engine.size[2] / 2 + 0.05)], [x + 0.04, engine.center[1] - 0.04, engine.center[2] + Math.sign(z) * (engine.size[2] / 2 + 0.004)]]), r * 0.85, F.Rubber);
        } else if (b.wide && box.center[2] > engine.center[2] + 0.1) {
          // To a bolt of the bell housing.
          const face = engine.center[2] + engine.size[2] / 2;
          const x = box.center[0] + (engine.center[0] - box.center[0]) * 0.4;
          lugged(k, fix([minus, [minus[0] - 0.05, minus[1] - 0.03, minus[2] - 0.08], [x - 0.09, box.center[1] + 0.21, face + 0.07], [x - 0.02, box.center[1] + 0.166, face + 0.022]]), r * 0.85, F.Rubber);
        } else {
          const side = Math.sign(minus[2] - engine.center[2]) || 1;
          const z = engine.center[2] + (side * engine.size[2]) / 2;
          if (Math.abs(minus[0] - engine.center[0]) < 1) lugged(k, fix([minus, [minus[0] - 0.03, minus[1] - 0.15, minus[2] - side * 0.02], [end[0] + 0.12, end[1] - 0.06, z + side * 0.05], [end[0] + 0.06, end[1] - 0.06, z + side * 0.004]]), r * 0.85, F.Rubber);
          else lugged(k, fix(s), r * 0.85, F.Rubber);
        }
      }
      return true;
    }
    case "starter-cable": {
      const starter = partOf(layout, "starter");
      const pts = car && starter && partOf(layout, "engine") ? fix(toStarter(layout, first)) : tube.points;
      const path = lugged(k, pts, r * 0.8, F.Red, 0.055);
      const L = lengthOf(path);
      // Most of its length runs in a corrugated tube.
      if (L > 0.3) bundle(k, cut(path, L * 0.16, L * 0.86), r, [false, false], 0, true);
      return true;
    }
    case "engine-harness": {
      const coils = layout.parts.filter((p) => p.id.startsWith("coil-"));
      if (layout.vehicle === "moto" || coils.length === 0 || tube.points.length < 4) break;
      const [a, z] = [tube.points[tube.points.length - 2]!, last];
      bundle(k, fix(tube.points), r, [true, false], 0.05, false);
      // The other bank of a V or flat engine has a strand of its own.
      const bank = headsOf(layout).length > 1 ? branches[2] : undefined;
      if (bank) bundle(k, fix(bank), r * 0.8, [false, true]);
      const reach = (c: Part, p: Vec3) => (c.center[0] - p[0]) ** 2 + (c.center[1] - p[1]) ** 2 + (c.center[2] - p[2]) ** 2;
      // A drop to every coil.
      for (const c of coils) {
        const [a0, z0] = bank && reach(c, mid(bank[1]!, bank[2]!)) < reach(c, mid(a, z)) ? [bank[1]!, bank[2]!] : [a, z];
        const l = add(z0, a0, -1);
        const ll = l[0] ** 2 + l[1] ** 2 + l[2] ** 2 || 1;
        const t = clamp(((c.center[0] - a0[0]) * l[0] + (c.center[2] - a0[2]) * l[2]) / ll, 0, 1);
        const p = add(a0, l, t);
        const h = c.size[0] / 2;
        const top: Vec3 = [c.center[0], c.center[1] + h * 0.62, c.center[2]];
        const flat: Vec3 = [p[0] - top[0], 0, p[2] - top[2]];
        const d = Math.hypot(...flat) || 1;
        const end = add(top, flat, (c.size[1] * 0.75) / d);
        k.finish(F.Black).tube([p, add(p, [0, 0.008, 0]), add(end, flat, 0.018 / d), end], 0.0034, 0.012);
        aim(k, add(end, flat, 0.008 / d), [-flat[0], 0, -flat[2]], () => plug(k, 0.62));
        knot(k, p, r * 0.8);
      }
      const alternator = partOf(layout, "alternator");
      const starter = partOf(layout, "starter");
      if (car && alternator && starter && partOf(layout, "engine")) {
        const head = headsOf(layout)[0]!;
        const e = partOf(layout, "engine")!;
        const at = alternator.center;
        const ra = r * 0.62;
        const end: Vec3 = add(at, [0, alternator.size[1] * 0.5 + 0.012, 0]);
        if (b.wide) {
          const zz = head.center[2] - head.size[2] / 2 - 0.05;
          bundle(k, fix([z, [z[0] + 0.01, z[1], zz], [(z[0] + at[0]) / 2, z[1] - 0.12, Math.min(zz, at[2])], add(end, [0, 0.05, 0]), end]), ra, [false, true]);
        } else {
          const xx = head.center[0] + head.size[0] / 2 + 0.05;
          const from = a[0] > z[0] ? a : z;
          bundle(k, fix([from, [xx, from[1] - 0.02, from[2] * 0.5], [xx + 0.015, from[1] - 0.05, at[2] * 0.8], add(end, [0, 0.05, 0]), end]), ra, [false, true]);
        }
        const way = b.rearBattery || !b.wide
          ? [z, [head.center[0] - head.size[0] / 2 - 0.05, z[1] - 0.03, z[2]], [starter.center[0] - 0.02, e.center[1] + 0.12, starter.center[2] * 1.15], [starter.center[0], starter.center[1] + 0.09, starter.center[2] * 1.1], add(starter.center, [0, starter.size[1] * 0.55, 0])] as Vec3[]
          : toStarter(layout, first).map((p, i): Vec3 => (i === 0 ? first : add(p, [0.012, 0.022, 0.006])));
        bundle(k, fix(way), ra, [false, true]);
      } else for (const s of branches) bundle(k, s, r * 0.7, [false, true]);
      knot(k, a, r);
      return true;
    }
    case "harness": {
      if (!car) break;
      const box = partOf(layout, "fuse-box")!.center;
      const wheel = layout.wheels.find((w) => !w.front)!;
      const rear = layout.rearAxle;
      const over = Math.max(wheel.radius * 2 + 0.05, Math.min(last[1], wheel.radius * 2 + 0.16));
      const arch = (s: number): Vec3[] => [[rear + wheel.radius + 0.14, b.low + 0.04, s * (b.sill + 0.02)], [rear + wheel.radius * 0.75, over - 0.04, s * (b.sill - 0.01)], [rear, over, s * (b.sill - 0.01)]];
      const low = tube.points[4]!;
      const back = [box, low, ...arch(1), last];
      if (b.rearBattery) {
        // Forward along the other sill and across behind the dashboard.
        const s = Math.sign(first[2]) || -1;
        bundle(k, fix([first, [rear - 0.1, over, s * (b.sill - 0.01)], ...arch(s).reverse().slice(1), [low[0], low[1], -low[2]], [box[0] + 0.05, box[1] + 0.02, -box[2]], [box[0] + 0.1, box[1] + 0.06, 0], [box[0] + 0.04, box[1] + 0.04, box[2] - 0.12], box]), r * 0.8, [false, false], 0.07);
      } else bundle(k, fix(tube.points.slice(0, 4)), r, [false, false], 0.07);
      bundle(k, fix(back), r, [false, false], 0.07);
      knot(k, last, r);
      return true;
    }
    case "harness-front": {
      const rad = partOf(layout, "radiator");
      const box = partOf(layout, "fuse-box");
      const right = branches[0]?.[branches[0].length - 1];
      if (!car || !rad || !box || !right) break;
      const y = rad.center[1] + rad.size[1] / 2 + 0.05;
      const x = Math.max(rad.center[0] - 0.02, layout.frontAxle + 0.1);
      const z = Math.min(0.46, Math.abs(last[2]) - 0.06);
      const w = layout.wheels[0]!;
      const inner = sideOf(layout, w) - w.width / 2 - 0.05;
      const start: Vec3[] = Math.abs(first[0] - layout.frontAxle) < 0.8
        ? [first, [first[0] + 0.1, first[1] - 0.01, Math.max(first[2] + 0.06, Math.min(inner, 0.52))]]
        : [box.center, [layout.hull.xAt(layout.hull.profile.cowl), box.center[1] + 0.1, inner], [layout.frontAxle, Math.max(w.radius * 2 + 0.05, box.center[1] + 0.06), inner]];
      const split = safe([x - 0.06, Math.max(y, last[1] - 0.05), z]);
      bundle(k, fix([...start, split, last]), r, [false, true], 0.06);
      bundle(k, fix([split, [x, y, z - 0.1], [x, y, -z], right]), r * 0.85, [false, true], 0.05);
      knot(k, split, r);
      return true;
    }
    case "obd-feed": {
      // Out of the back of the fuse box, not across its fuses.
      const box = partOf(layout, "fuse-box");
      const pts = [...tube.points];
      if (box && car) {
        const side = Math.sign(box.center[2]) || 1;
        const back = box.center[2] - side * (box.size[2] / 2 + 0.004);
        const low = box.center[1] - box.size[1] * 0.2;
        const y = box.center[1] - box.size[1] / 2 - 0.03;
        pts.splice(0, 1);
        const before = (p: Vec3) => Math.abs(p[0] - box.center[0]) < box.size[0] / 2 && Math.abs(p[1] - box.center[1]) < box.size[1] / 2 && (p[2] - box.center[2]) * side > 0;
        while (pts.length > 1 && before(pts[0]!)) pts.shift();
        const next = pts[0]!;
        const way: Vec3[] = [[box.center[0], low, back]];
        if ((next[2] - box.center[2]) * side > 0) way.push([box.center[0], low - 0.012, back - side * 0.03], [box.center[0], y, back - side * 0.02], [next[0], y, (back + next[2]) / 2]);
        pts.unshift(...way);
      }
      bundle(k, pts, r * 0.9, [false, true], 0.04);
      return true;
    }
  }
  // Everything else follows the lines of the layout.
  const tank = layout.vehicle === "moto" ? partOf(layout, "fuel-tank") : undefined;
  const heads = [tube.points, ...branches].map((s) => (tank ? underTank(s, tank) : s));
  heads.forEach((s, i) => {
    if (s.length > 1) bundle(k, s, i ? r * 0.85 : r, [false, tube.id !== "harness" || !!layout.heavy || layout.vehicle === "moto"], 0.06);
  });
  for (const s of heads.slice(1)) if (s.length > 1) knot(k, s[0]!, r);
  return true;
}

// --- The entries -----------------------------------------------------------------------------------

// Builds a part round the origin (its centre), within its size. False for a
// part this file does not know.
export function buildSystems(k: Kit, part: Part, layout: CarLayout): boolean {
  const id = part.id;
  if (id === "radiator") return radiator(k, part, layout), true;
  if (id === "fan") return fan(k, part, layout), true;
  if (id === "expansion-tank") return expansionTank(k, part), true;
  if (id === "fuel-tank" || id === "fuel-tank-2") return fuelTank(k, part, layout), true;
  if (id === "adblue-tank") return adblueTank(k, part), true;
  if (/^hv-battery(-\d+)?$/.test(id)) return tractionBattery(k, part, layout), true;
  if (id === "battery12") return battery12(k, part, layout), true;
  if (id === "main-fuses") return mainFuses(k, part), true;
  if (id === "fuse-box") return fuseBox(k, part), true;
  if (id === "ground-point") return groundPoint(k, part), true;
  return false;
}

// Builds a pipe or cable at its place in the car.
export function buildSystemsTube(k: Kit, tube: Tube, layout: CarLayout): boolean {
  const id = tube.id;
  if (id === "hose-upper" || id === "hose-lower") return coolantHose(k, tube, layout), true;
  if (id === "filler-neck") return fillerNeck(k, tube, layout), true;
  if (id === "fuel-line") return fuelLine(k, tube, layout), true;
  if (id === "adblue-line") return thinLine(k, tube), true;
  if (id.startsWith("hv-cable-")) return hvCable(k, tube, layout), true;
  if (id === "ground" || id === "starter-cable" || id === "obd-feed" || id === "engine-harness" || id.startsWith("harness")) return wiring(k, tube, layout);
  return false;
}

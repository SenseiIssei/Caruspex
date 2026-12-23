// What is fixed to the body: mirrors, door handles, wipers, the number
// plates, the inside of the lamps and the slats of the grille. Placed on the
// surface of the body (surface.ts), so they sit right on every shape. Own
// work; the plates carry no text, the grille no emblem.
import * as THREE from "three";
import type { CarLayout, Vec3 } from "../layout";
import { F, Kit, type P2 } from "../parts/kit";
import { faceOf } from "./face";
import { bodyInput } from "./input";
import { FINISHES } from "./panels";
import { carSurface } from "./surface";

// The finishes of the body (panels.ts) as the kit's surface numbers.
const paint = FINISHES.indexOf("paint") as never;
const glass = FINISHES.indexOf("glass") as never;
const trim = FINISHES.indexOf("trim") as never;

export interface BodyDetails {
  // Drawn like the body, as clear lacquer (left half, mirrored).
  clear: THREE.BufferGeometry;
  // Drawn like the parts inside (left half, mirrored).
  solid: THREE.BufferGeometry;
  // Lit surfaces of the head and tail lamps (left half, mirrored).
  head: THREE.BufferGeometry;
  tail: THREE.BufferGeometry;
}

export function bodyDetails(layout: CarLayout, quality: number): BodyDetails {
  const input = bodyInput(layout);
  const s = carSurface(input);
  const nose = faceOf(input, s, "front");
  const stern = faceOf(input, s, "rear");
  const { hull } = layout;
  const p = hull.profile;
  const { at, belt, cowl, sill } = s;
  const half = hull.width / 2;
  const clear = new Kit(quality);
  const solid = new Kit(quality);
  const head = new Kit(quality);
  const tail = new Kit(quality);

  // --- Mirror ---------------------------------------------------------------------
  const mx = Math.min(hull.xAt(p.dlo[0]), cowl - 0.16) - 0.13;
  const my = belt(mx) + 0.05;
  const mz = s.side(mx, belt(mx) - 0.01);
  clear.finish(trim).with([mx + 0.015, my - 0.022, mz + 0.035], () => clear.box(0.07, 0.034, 0.12, 0.015), [-0.4, 0.15, 0]);
  clear.with([mx, my + 0.035, mz + 0.145], () => {
    // The housing: a rounded shell, full in front, flat behind.
    clear.finish(paint).geometry(shell(0.088, 0.066, 0.112, quality));
    clear.finish(trim).with([-0.052, 0, 0], () => clear.plate(rounded(0.094, 0.056, 0.03), 0.008, "x"));
    clear.finish(glass).with([-0.058, 0, 0], () => clear.plate(rounded(0.084, 0.047, 0.026), 0.004, "x"));
  }, [0, 0.12, 0]);

  // --- Door handles -----------------------------------------------------------------
  const seams = p.seams.map((q) => q.x);
  const handles = seams.length >= 3 ? [seams[1]! + 0.13, seams[2]! + 0.3] : seams.length === 2 ? [seams[1]! + 0.14] : [];
  handles.forEach((hx) => {
    const hy = s.light(hx) + 0.036;
    const hz = s.side(hx, hy);
    const lean = Math.atan2(s.side(hx, hy + 0.02) - s.side(hx, hy - 0.02), 0.04);
    clear.with([hx, hy, hz], () => {
      clear.finish(trim).with([0, -0.003, -0.001], () => clear.box(0.15, 0.045, 0.006, 0.0029));
      clear.finish(paint).with([0, 0.004, 0.02], () => clear.geometry(shell(0.107, 0.0125, 0.0115, quality, 3.4)));
      for (const e of [-0.084, 0.084]) clear.with([e, 0.004, 0.009], () => clear.box(0.024, 0.02, 0.02, 0.006));
    }, [lean, 0, 0]);
  });

  // --- Wipers -----------------------------------------------------------------------
  const onScreen = (x: number, z: number): Vec3 => {
    let y = hull.height + 0.1;
    // Down on to the surface.
    for (let i = 0; i < 24; i++) y -= Math.max(0.0008, s.f(x, y, z) * 0.8);
    return [x, y, z];
  };
  const wiper = (z0: number, z1: number, back: number) => {
    const pts: Vec3[] = [];
    for (let i = 0; i <= 10; i++) {
      const t = i / 10;
      const z = z0 + (z1 - z0) * t;
      const x = cowl - 0.05 - s.screenSweep(Math.abs(z)) - back * t;
      const q = onScreen(x, z);
      pts.push([q[0] + 0.006, q[1] + 0.012, q[2]]);
    }
    solid.finish(F.Black).tube(pts, 0.0045, 0);
  };
  if (!layout.heavy) wiper(0.03, half - 0.33, 0.05);

  // --- Number plates ----------------------------------------------------------------
  // Where the front (dir 1) or the rear (-1) of the body is at a height.
  const face = (dir: 1 | -1, y: number, z: number): number => {
    let x = dir > 0 ? at.front + 0.05 : at.rear - 0.05;
    for (let i = 0; i < 40; i++) {
      const d = s.f(x, y, z);
      if (d < 0.0004) break;
      x -= dir * d * 0.7;
    }
    return x;
  };
  // A plate bent with the bumper: one curved sheet, its left half.
  const plate = (y: number, dir: 1 | -1) => {
    const w = 0.26;
    const n = 10;
    const x0 = face(dir, y, 0);
    const sheet = (f: typeof F.Black | typeof F.Light, out: number, h: number, width: number) => {
      const position: number[] = [];
      const normal: number[] = [];
      const index: number[] = [];
      for (let i = 0; i <= n; i++) {
        const z = (width * i) / n;
        const x = x0 - dir * (dir > 0 ? s.noseSweep(z) : s.tailSweep(z)) * 0.8 + dir * out;
        for (const q of [-h / 2, h / 2]) {
          position.push(x, y + q, z);
          normal.push(dir, 0, 0);
        }
        if (i < n) {
          const k = i * 2;
          index.push(...(dir > 0 ? [k, k + 1, k + 2, k + 2, k + 1, k + 3] : [k, k + 2, k + 1, k + 2, k + 3, k + 1]));
        }
      }
      solid.finish(f).mesh(position, normal, index);
    };
    sheet(F.Black, 0.008, 0.124, w + 0.006);
    sheet(F.Light, 0.0095, 0.108, w - 0.003);
  };
  // In front between grille and intake, or over the intake.
  const lowGrille = Math.min(at.noseTop - 0.1, ...nose.grille.map((o) => o.low));
  const highIntake = Math.max(sill + 0.1, ...nose.intake.map((o) => o.high));
  const gap = lowGrille - highIntake;
  plate(gap > 0.14 ? (lowGrille + highIntake) / 2 : highIntake + 0.03, 1);
  // Behind in the tailgate or lid, below the lamps on older bodies.
  if (!s.cab) plate(sill + (at.tailTop - sill) * (layout.shape.taillight.round >= 8 && layout.shape.taillight.wrap < 0.05 ? 0.44 : 0.745), -1);

  // --- Lamps -------------------------------------------------------------------------
  const unit = (d: number, y: number, r: number, depth: number) => {
    const [x, , z] = nose.point(d, y);
    solid.with([x - depth, y, z], () => {
      // Reflector bowl, bezel and the lens of a projector.
      solid.finish(F.Chrome).turn([[-r * 0.9, r * 0.25], [-r * 0.6, r * 0.62], [-r * 0.2, r * 0.88], [0.006, r], [0.012, r * 1.05], [0.004, r * 1.1], [-r * 0.9, r * 0.42], [-r * 0.9, r * 0.25]], "x");
      solid.finish(F.Black).ring(r * 0.78, r * 0.62, 0.012);
    });
    head.with([x - depth - r * 0.12, y, z], () => head.turn([[-0.01, r * 0.6], [0, r * 0.58], [r * 0.22, r * 0.46], [r * 0.34, r * 0.24], [r * 0.38, 0]], "x"));
  };
  const L = nose.lamp;
  if (L) {
    const w = L.s1 - L.s0;
    const mid = L.top - L.height / 2;
    if (L.kind === "round") {
      const r = Math.min(L.height, L.twin ? w / 2 : w) * 0.4;
      if (L.twin) for (const t of [0.25, 0.75]) unit(L.s0 + w * t, mid, r, r * 0.5);
      else unit(w / L.height < 1.35 ? L.s1 - Math.min(w, L.height) / 2 : (L.s0 + L.s1) / 2, mid, r, r * 0.55);
    } else {
      const r = Math.min(0.043, L.height * 0.36, w * 0.13);
      const tilt = (t: number) => mid + L.rise * (t - 0.5) - (L.kind === "swept" ? L.height * 0.12 * (1 - t) : 0);
      unit(L.s0 + w * 0.17, tilt(0.17), r * 0.92, 0.055);
      unit(L.s0 + w * 0.36, tilt(0.36), r, 0.065);
      if (L.kind === "swept") {
        // Daytime light: a slim strip along the lower edge, bending up outside.
        const strip: Vec3[] = [];
        for (let i = 0; i <= 26; i++) {
          const t = i / 26;
          const u = 0.05 + 0.84 * t;
          const y = L.top - L.height * (0.86 - 0.5 * Math.max(0, (t - 0.72) / 0.28) ** 2) + L.rise * (u - 0.5);
          const q = nose.point(L.s0 + w * u, y);
          strip.push([q[0] - 0.012, y, Math.max(0, q[2] - 0.008 * t)]);
        }
        head.tube(strip, Math.min(0.006, L.height * 0.06), 0);
      }
    }
    if (L.bar) head.tube(across(nose, L.s0, mid - L.rise / 2, 0.004), 0.004, 0);
  }
  const T = stern.lamp;
  if (T) {
    const w = T.s1 - T.s0;
    if (T.kind === "round") {
      const r = Math.min(T.height, T.twin ? w / 2 : w) * 0.36;
      for (const t of T.twin ? [0.25, 0.75] : [0.5]) {
        const [x, y, z] = stern.point(T.s0 + w * t, T.top - T.height / 2);
        tail.with([x + 0.02, y, z], () => tail.ring(r, r * 0.72, 0.008));
      }
    } else if (T.kind === "tall") {
      // Stacked chambers.
      for (const t of [0.2, 0.5, 0.8]) {
        const y = T.top - T.height * t;
        const a = stern.point(T.s0 - T.lean(y) + w * 0.2, y);
        const b = stern.point(T.s0 - T.lean(y) + w * 0.62, y);
        tail.tube([[a[0] + 0.02, y, a[2]], [b[0] + 0.02, y, b[2]]], Math.min(0.012, w * 0.08), 0);
      }
    } else {
      // Two light guides following its outline.
      for (const v of [0.24, 0.8]) {
        const pts: Vec3[] = [];
        for (let i = 0; i <= 22; i++) {
          const t = 0.07 + 0.8 * (i / 22);
          const y = T.top - T.height * v + T.rise * (t - 0.5);
          const q = stern.point(T.s0 + w * t, y);
          pts.push([q[0] + 0.014, y, Math.max(0, q[2] - 0.01 * t)]);
        }
        tail.tube(pts, Math.min(0.006, T.height * 0.06), 0);
      }
    }
    if (T.bar) tail.tube(across(stern, T.s0, T.top - T.height * 0.5 - T.rise / 2, -0.004), 0.006, 0);
  } else if (s.cab) {
    // A pickup's lamps stand at the rear corners of its bed.
    const y = p.bed ? (p.bed.rim + p.bed.floor) / 2 + 0.05 : 0.85;
    tail.with([hull.rear + 0.012, y, half - 0.115], () => tail.box(0.02, 0.28, 0.1, 0.008));
  }

  // --- Grille and intake ------------------------------------------------------------
  const kidney = nose.grille[0] && nose.grille[0].from > 0;
  for (const o of [...nose.grille, ...nose.intake]) {
    const h = o.high - o.low;
    const z1 = o.half > 0 ? o.half - 0.012 : 0;
    if (z1 <= 0) continue;
    const n = Math.max(2, Math.min(7, Math.round(h / 0.026)));
    for (let i = 0; i < n; i++) {
      const y = o.low + (h * (i + 0.5)) / n;
      solid.finish(F.Black).tube(across(nose, z1, y, -0.014), Math.min(0.0045, (h / n) * 0.2), 0);
    }
  }
  if (kidney) {
    // Two openings side by side: upright bars, a bright frame round each.
    const o = nose.grille[0]!;
    const w = o.half > 0 ? o.half : Math.max(0.1, p.grille.width);
    const n = Math.max(4, Math.round((w - 0.03) / 0.026));
    for (let i = 1; i < n; i++) {
      const z = 0.02 + ((w - 0.03) * i) / n;
      const pts: Vec3[] = [0.08, 0.5, 0.92].map((t): Vec3 => {
        const y = o.low + (o.high - o.low) * t;
        return [face(1, y, z) - 0.012, y, z];
      });
      solid.finish(F.Chrome).tube(pts, 0.0032, 0);
    }
  }

  return { clear: clear.build(), solid: solid.build(), head: head.build(), tail: tail.build() };
}

// A line across the face from the middle to a distance, a little off it.
function across(face: ReturnType<typeof faceOf>, to: number, y: number, off: number): Vec3[] {
  const pts: Vec3[] = [];
  for (let i = 0; i <= 10; i++) {
    const q = face.point((to * i) / 10, y);
    pts.push([q[0] + off, y, i === 0 ? 0 : q[2]]);
  }
  return pts;
}

// A rounded shell (superellipsoid): half extents and how boxy it is.
export function shell(a: number, b: number, c: number, quality: number, power = 2.7): THREE.BufferGeometry {
  const n = Math.round(28 * quality);
  const geo = new THREE.SphereGeometry(1, n, Math.round(n * 0.7));
  const p = geo.getAttribute("position");
  const m = geo.getAttribute("normal");
  const v = new THREE.Vector3();
  for (let i = 0; i < p.count; i++) {
    v.fromBufferAttribute(p, i);
    const l = (Math.abs(v.x) ** power + Math.abs(v.y) ** power + Math.abs(v.z) ** power) ** (1 / power);
    v.divideScalar(l);
    // The back of a mirror housing is cut flat.
    p.setXYZ(i, v.x * a, v.y * b, v.z * c);
    const g = (q: number, w: number) => (Math.sign(q) * Math.abs(q) ** (power - 1)) / w;
    v.set(g(v.x, a), g(v.y, b), g(v.z, c)).normalize();
    m.setXYZ(i, v.x, v.y, v.z);
  }
  return geo;
}

export function rounded(a: number, b: number, r: number): P2[] {
  const out: P2[] = [];
  for (const [cx, cy, q] of [[a - r, b - r, 0], [r - a, b - r, 1], [r - a, r - b, 2], [a - r, r - b, 3]] as const) {
    for (let i = 0; i <= 5; i++) {
      const t = ((q + i / 5) * Math.PI) / 2;
      out.push([cx + Math.cos(t) * r, cy + Math.sin(t) * r]);
    }
  }
  return out;
}

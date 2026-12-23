// The X-ray scene alone, for pictures and measurements while working on the
// model (tools/xray_bench.py drives it in a headless browser). Only the
// development server serves this page, the app build does not contain it.
import { readPalette } from "../src/pages/xray/support";
import { LAYERS, type Layer } from "../src/xray/layout";
import { XrayScene, type FrameStats } from "../src/xray/scene";
import { layoutOf, type Shot } from "./car";
import "../src/styles/theme.css";

let scene: XrayScene | null = null;
let last = "";
let stats: FrameStats | null = null;

const frames = (n: number) => new Promise<void>((done) => {
  const step = () => (n-- > 0 ? requestAnimationFrame(step) : done());
  step();
});

async function show(shot: Shot) {
  const theme = shot.theme ?? "dark";
  document.documentElement.dataset.theme = theme;
  const key = `${shot.car}|${theme}|${shot.powertrain ?? 0}`;
  let buildMs = 0;
  if (!scene) scene = new XrayScene(document.getElementById("stage")!, readPalette(), true, { onStats: (s) => (stats = s) });
  if (key !== last) {
    const layout = layoutOf(shot);
    const t0 = performance.now();
    scene.setPalette(readPalette());
    scene.setCar(layout);
    buildMs = performance.now() - t0;
    last = key;
  }
  const on = Object.fromEntries(LAYERS.map((l) => [l, shot.only ? shot.only.includes(l) : !shot.hide?.includes(l)])) as Record<Layer, boolean>;
  scene.setLayers(on);
  scene.setExplode(!!shot.explode);
  scene.setSection(shot.section ? { axis: shot.section[0], t: shot.section[1] } : null);
  scene.setHighlight({ zones: shot.zones ?? [], focusZone: null, focusEcu: null, selectedEcu: null });
  const inner = scene as unknown as { camera: import("three").PerspectiveCamera; controls: { target: import("three").Vector3; update(): void; minDistance: number }; home: { target: import("three").Vector3 }; layout: { hull: { length: number } }; invalidate(): void };
  const az = ((shot.az ?? 45) * Math.PI) / 180;
  const el = ((shot.el ?? 22) * Math.PI) / 180;
  const d = (shot.dist ?? 1.9) * inner.layout.hull.length;
  const at = shot.at ?? inner.home.target.toArray();
  inner.controls.minDistance = 0.1;
  inner.controls.target.set(...(at as [number, number, number]));
  inner.camera.position.set(at[0] + Math.cos(el) * Math.cos(az) * d, at[1] + Math.sin(el) * d, at[2] + Math.cos(el) * Math.sin(az) * d);
  inner.controls.update();
  inner.invalidate();
  await scene.whenReady();
  await frames(3);
  const info = (scene as unknown as { renderer: import("three").WebGLRenderer }).renderer.info;
  return { buildMs: Math.round(buildMs), triangles: info.render.triangles, calls: info.render.calls, geometries: info.memory.geometries, textures: info.memory.textures };
}

async function measure(ms: number) {
  scene!.setStats(true);
  await new Promise((r) => setTimeout(r, ms));
  scene!.setStats(false);
  return stats;
}

(window as unknown as { bench: object }).bench = { show, measure };

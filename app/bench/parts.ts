// Single parts of the X-ray view without the body, large and in studio
// light, for working on their form (app/src/xray/parts).
import * as THREE from "three";
import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
import { XrayScene } from "../src/xray/scene";
import { partDetail, tubeDetail, wheelDetail } from "../src/xray/parts";
import { finishTable, partMaterial } from "../src/xray/parts/look";
import { readPalette } from "../src/pages/xray/support";
import { layoutOf, type Shot } from "./car";
import "../src/styles/theme.css";

interface PartShot extends Shot {
  // Ids of parts and tubes; "wheel", "brake" and "corner" for the front left
  // ones, "wheel-rear" and so on for the rear left ones. "engine*" matches
  // every id that begins with engine.
  ids: string[];
  bounds?: boolean;
}

const renderer = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
document.body.appendChild(renderer.domElement);
renderer.setSize(innerWidth, innerHeight);
renderer.toneMapping = THREE.ACESFilmicToneMapping;
const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera(24, innerWidth / innerHeight, 0.01, 100);
scene.environment = new THREE.PMREMGenerator(renderer).fromScene(new RoomEnvironment(), 0.03).texture;
const sun = new THREE.DirectionalLight(0xffffff, 1.8);
sun.position.set(3, 6, 4);
scene.add(sun);
const group = new THREE.Group();
scene.add(group);

async function show(o: PartShot) {
  const theme = o.theme ?? "dark";
  document.documentElement.dataset.theme = theme;
  scene.background = new THREE.Color(theme === "light" ? "#e9edf4" : "#10141c");
  const layout = layoutOf(o);
  const table = finishTable(theme === "light");
  const palette = readPalette();
  const colour = (m: string) => XrayScene.colour(palette, m as never);
  group.traverse((x) => (x as THREE.Mesh).geometry?.dispose());
  group.clear();
  const wanted = (id: string) => o.ids.some((q) => (q.endsWith("*") ? id.startsWith(q.slice(0, -1)) : q === id));
  const report: Record<string, string> = {};
  const add = (id: string, geo: THREE.BufferGeometry | null, material: string, at: number[], size?: number[]) => {
    if (!geo) {
      report[id] = "not built";
      return;
    }
    const mesh = new THREE.Mesh(geo, partMaterial(colour(material), table));
    mesh.position.set(at[0]!, at[1]!, at[2]!);
    group.add(mesh);
    geo.computeBoundingBox();
    const b = geo.boundingBox!;
    let over = "";
    if (size) {
      const out = ["x", "y", "z"].map((axis, i) => Math.max(b.max[axis as "x"] - size[i]! / 2, -b.min[axis as "x"] - size[i]! / 2));
      over = out.some((q) => q > 0.004) ? ` over by ${out.map((q) => (Math.max(0, q) * 1000).toFixed(0)).join("/")} mm` : "";
    }
    report[id] = `${geo.index!.count / 3} triangles${over}`;
  };
  for (const p of layout.parts) {
    if (!wanted(p.id)) continue;
    const size = p.shape !== "cylinder" ? p.size : p.axis === "x" ? p.size : p.axis === "y" ? [p.size[1], p.size[0], p.size[1]] : [p.size[1], p.size[1], p.size[0]];
    const out = o.explode && p.explode ? p.explode : [0, 0, 0];
    add(p.id, partDetail(p, layout, 1), p.material, p.center.map((q, i) => q + out[i]!), size);
  }
  for (const t of layout.tubes) if (wanted(t.id)) add(t.id, tubeDetail(t, layout, 1), t.material, o.explode && t.explode ? t.explode : [0, 0, 0]);
  for (const [suffix, w] of [["", layout.wheels.find((w) => w.front && w.center[2] >= 0)], ["-rear", layout.wheels.find((w) => !w.front && w.center[2] >= 0)]] as const) {
    if (!w) continue;
    const d = wheelDetail(w, layout, 1);
    for (const key of ["wheel", "brake", "corner"] as const) if (wanted(key + suffix)) add(key + suffix, d[key], key === "wheel" ? "tyre" : "metal", w.center);
  }
  const box = new THREE.Box3().setFromObject(group);
  const mid = o.at ? new THREE.Vector3(...o.at) : box.getCenter(new THREE.Vector3());
  const r = box.getSize(new THREE.Vector3()).length() / 2;
  const az = ((o.az ?? 35) * Math.PI) / 180;
  const el = ((o.el ?? 22) * Math.PI) / 180;
  const d = o.dist ?? (r / Math.sin((camera.fov * Math.PI) / 360)) * 0.92;
  camera.position.set(mid.x + Math.cos(el) * Math.cos(az) * d, mid.y + Math.sin(el) * d, mid.z + Math.cos(el) * Math.sin(az) * d);
  camera.lookAt(mid);
  renderer.render(scene, camera);
  return report;
}
(window as unknown as { bench: object }).bench = { show };

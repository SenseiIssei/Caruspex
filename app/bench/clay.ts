// The body panels alone, opaque, as a clay model: shows faults of the form
// that glass hides.
import * as THREE from "three";
import { layoutOf } from "./car";
import { bodyInput } from "../src/xray/body/input";
import { buildBody } from "../src/xray/body/panels";

const renderer = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
document.body.appendChild(renderer.domElement);
renderer.setSize(innerWidth, innerHeight);
renderer.toneMapping = THREE.ACESFilmicToneMapping;
const scene = new THREE.Scene();
scene.background = new THREE.Color("#cfd4da");
const camera = new THREE.PerspectiveCamera(20, innerWidth / innerHeight, 0.1, 100);
// Zebra room: bands of light show every dent of the surface.
const room = new THREE.Scene();
for (let i = 0; i < 9; i++) {
  const m = new THREE.Mesh(new THREE.BoxGeometry(20, 0.35, 1.0), new THREE.MeshBasicMaterial({ color: new THREE.Color(5, 5, 5) }));
  m.position.set(0, 6, -9 + i * 2.2);
  room.add(m);
}
room.add(new THREE.Mesh(new THREE.BoxGeometry(24, 16, 24), new THREE.MeshBasicMaterial({ color: new THREE.Color(0.55, 0.57, 0.6), side: THREE.BackSide })));
const env = new THREE.PMREMGenerator(renderer).fromScene(room, 0.0).texture;
scene.environment = env;
const sun = new THREE.DirectionalLight(0xffffff, 1.6);
sun.position.set(3, 6, 4);
scene.add(sun);
const looks: Record<string, THREE.Material> = {
  paint: new THREE.MeshStandardMaterial({ color: "#5f7f9f", metalness: 0.35, roughness: 0.22 }),
  glass: new THREE.MeshStandardMaterial({ color: "#11151b", metalness: 0.2, roughness: 0.05 }),
  trim: new THREE.MeshStandardMaterial({ color: "#1b1e22", roughness: 0.5 }),
  lamp: new THREE.MeshStandardMaterial({ color: "#e8eef6", roughness: 0.1, metalness: 0.4 }),
  taillamp: new THREE.MeshStandardMaterial({ color: "#a31318", roughness: 0.15 }),
  opening: new THREE.MeshStandardMaterial({ color: "#0c0e10", roughness: 0.8 }),
};
const group = new THREE.Group();
scene.add(group);
let last = "";
async function show(o: { car: string; az?: number; el?: number; dist?: number; at?: [number, number, number]; cell?: number }) {
  let ms = 0;
  let tris = 0;
  if (o.car !== last) {
    last = o.car;
    const layout = layoutOf(o);
    const t = performance.now();
    const model3 = buildBody(bodyInput(layout), o.cell);
    ms = performance.now() - t;
    group.clear();
    for (const q of model3.panels) {
      const geo = new THREE.BufferGeometry();
      geo.setAttribute("position", new THREE.BufferAttribute(q.position, 3));
      geo.setAttribute("normal", new THREE.BufferAttribute(q.normal, 3));
      geo.setIndex(new THREE.BufferAttribute(q.index, 1));
      tris += q.index.length / 3;
      for (const side of [1, -1]) {
        const mesh = new THREE.Mesh(geo, looks[q.finish]);
        mesh.scale.z = side;
        group.add(mesh);
      }
    }
    for (const w of layout.wheels) {
      const mesh = new THREE.Mesh(new THREE.CylinderGeometry(w.radius, w.radius, w.width, 48).rotateX(Math.PI / 2), looks.trim);
      mesh.position.set(...w.center);
      group.add(mesh);
    }
  }
  const az = ((o.az ?? 45) * Math.PI) / 180;
  const el = ((o.el ?? 14) * Math.PI) / 180;
  const d = o.dist ?? 13;
  const at = o.at ?? [0, 0.62, 0];
  camera.position.set(at[0] + Math.cos(el) * Math.cos(az) * d, at[1] + Math.sin(el) * d, at[2] + Math.cos(el) * Math.sin(az) * d);
  camera.lookAt(...(at as [number, number, number]));
  renderer.render(scene, camera);
  return { ms: Math.round(ms), tris };
}
(window as unknown as { bench: object }).bench = { show };

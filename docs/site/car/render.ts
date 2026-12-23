// Draws the glass car of the start page with the X-ray view of the app
// (app/src/xray), one picture per layer and all from the same spot, on a
// clear ground. render.mjs bundles this, opens it in a hidden browser and
// saves what `layers` gives back.
import * as THREE from "three";
import { BodyType, DrivenAxles, EngineLayout, Powertrain, TractionBattery, type VehicleAnatomy } from "../../../app/src/api/types";
import { EcuKind, LAYERS, buildLayout, type EcuInput, type Layer } from "../../../app/src/xray/layout";
import { XrayScene, type XrayPalette } from "../../../app/src/xray/scene";

// The dark colours of app/src/styles/theme.css.
const PALETTE: XrayPalette = {
  light: false,
  accent: "#8f8cff",
  sky: "#5ab8ff",
  good: "#4fd39a",
  warn: "#f2bc5c",
  bad: "#ff7a7a",
  info: "#6fb8ff",
  text: "#eceef3",
  muted: "#a4abb9",
  bus: {
    powertrain: "#ff9f43",
    comfort: "#4fd39a",
    infotainment: "#b18cff",
    diagnostic: "#5ab8ff",
    kline: "#f2bc5c",
    mscan: "#ff7ac6",
    swcan: "#9ad14f",
  },
};

// No real model: a saloon with typical sizes.
const ANATOMY = {
  brand: "",
  model: "",
  generation: "",
  year: 2022,
  lengthMm: 4720,
  widthMm: 1840,
  heightMm: 1440,
  wheelbaseMm: 2830,
  trackMm: 1580,
  wheelMm: 680,
  engine: EngineLayout.FrontLongitudinal,
  driven: DrivenAxles.Rear,
  powertrain: Powertrain.Petrol,
  battery: TractionBattery.None,
  frontMotor: false,
  rearMotor: false,
  fuelTank: true,
  socketLocation: 1,
  socketSpot: 1,
} as unknown as VehicleAnatomy;

const UNITS = ["Engine", "Gearbox", "Brakes", "Airbag", "Steering", "Instruments", "Gateway", "Body", "Climate", "Doors", "Seats", "Infotainment"] as const;

const units = (): EcuInput[] => UNITS.map((name) => ({ key: name, name, kind: EcuKind[name], faulty: false, source: "uds" }));

interface Inside {
  renderer: THREE.WebGLRenderer;
  scene: THREE.Scene;
  camera: THREE.PerspectiveCamera;
  floorGroup: THREE.Group;
  wheelGroup: THREE.Group;
  layerGroups: Map<Layer, THREE.Group>;
}

async function layers(width: number, height: number, quality: number, view: { turn: number; up: number; distance: number }) {
  const host = document.createElement("div");
  host.style.cssText = `width:${width}px;height:${height}px`;
  document.body.append(host);
  const car = new XrayScene(host, PALETTE, true);
  const layout = buildLayout({ anatomy: ANATOMY, body: BodyType.Sedan, ecus: units(), kline: false, turbo: true });
  car.setCar(layout);
  // The body and the parts may come from workers: wait until they stand.
  await (car as { whenReady?: () => Promise<unknown> }).whenReady?.();
  await new Promise((done) => setTimeout(done, 1500));
  const inside = car as unknown as Inside;
  const target = new THREE.Vector3(0, layout.hull.height * 0.42, 0);
  const turn = (view.turn * Math.PI) / 180;
  const up = (view.up * Math.PI) / 180;
  inside.camera.position.set(Math.cos(turn) * Math.cos(up), Math.sin(up), Math.sin(turn) * Math.cos(up)).multiplyScalar(view.distance).add(target);
  inside.camera.lookAt(target);
  inside.camera.updateMatrixWorld();
  inside.floorGroup.visible = false;
  const drawn = new Map<string, OffscreenCanvasRenderingContext2D>();
  // The wheels lie below everything: with the glass on top the far ones
  // would cover the engine.
  for (const only of ["wheels", ...LAYERS]) {
    for (const layer of LAYERS) inside.layerGroups.get(layer)!.visible = layer === only;
    inside.wheelGroup.visible = only === "wheels";
    inside.renderer.render(inside.scene, inside.camera);
    // Copied in the same task: the drawing buffer is not kept.
    const copy = new OffscreenCanvas(width, height).getContext("2d", { willReadFrequently: true })!;
    copy.drawImage(inside.renderer.domElement, 0, 0, width, height);
    drawn.set(only, copy);
  }

  // One frame around everything drawn, the same for every layer.
  let [left, top, right, bottom] = [width, height, 0, 0];
  for (const copy of drawn.values()) {
    const { data } = copy.getImageData(0, 0, width, height);
    for (let i = 3; i < data.length; i += 4) {
      if (data[i]! < 4) continue;
      const x = ((i - 3) / 4) % width;
      const y = Math.floor((i - 3) / 4 / width);
      left = Math.min(left, x);
      right = Math.max(right, x + 1);
      top = Math.min(top, y);
      bottom = Math.max(bottom, y + 1);
    }
  }
  const size = { width: right - left, height: bottom - top };
  const pictures: Record<string, string> = {};
  for (const [name, copy] of drawn) {
    const cut = document.createElement("canvas");
    Object.assign(cut, size);
    cut.getContext("2d")!.drawImage(copy.canvas, -left, -top);
    pictures[name] = cut.toDataURL("image/webp", quality);
  }

  // Where the labels of the page point to, in percent of the picture.
  const spots: Record<string, [number, number]> = {};
  const percent = (part: number, whole: number) => Math.round((part / whole) * 1000) / 10;
  for (const [name, at] of Object.entries({ ...layout.anchors, obd: layout.obd })) {
    const p = new THREE.Vector3(...at).project(inside.camera);
    spots[name] = [percent(((p.x + 1) / 2) * width - left, size.width), percent(((1 - p.y) / 2) * height - top, size.height)];
  }
  return { pictures, about: { ...size, spots } };
}

(window as unknown as { carLayers: typeof layers }).carLayers = layers;

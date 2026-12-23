// The material of the detailed parts: one standard material whose colour,
// roughness and metal come from the surface number of each vertex (kit.ts).
// Every part keeps a material of its own, because faults and the focus
// change its glow and opacity, but all of them share one shader program and
// one table of surfaces.
import * as THREE from "three";

interface Look {
  dark: string;
  light: string;
  rough: number;
  metal: number;
}

// In the order of F in kit.ts.
const LOOKS: Look[] = [
  { dark: "#ffffff", light: "#ffffff", rough: 0.42, metal: 0.35 }, // the group's own colour
  { dark: "#d3d9e2", light: "#c3cad6", rough: 0.24, metal: 0.95 },
  { dark: "#a2abb9", light: "#98a2b2", rough: 0.52, metal: 0.7 },
  { dark: "#8d97a6", light: "#7f8a9b", rough: 0.32, metal: 0.95 },
  { dark: "#59616e", light: "#565e6c", rough: 0.62, metal: 0.6 },
  { dark: "#23272f", light: "#2c313b", rough: 0.55, metal: 0.05 },
  { dark: "#14161b", light: "#1d2027", rough: 0.88, metal: 0.0 },
  { dark: "#d98a55", light: "#c27440", rough: 0.32, metal: 0.95 },
  { dark: "#d8b765", light: "#bf9d4b", rough: 0.34, metal: 0.9 },
  { dark: "#eef2f8", light: "#e2e7ef", rough: 0.08, metal: 1.0 },
  { dark: "#97765c", light: "#8a6a52", rough: 0.5, metal: 0.8 },
  { dark: "#ff8128", light: "#ee6c12", rough: 0.45, metal: 0.0 },
  { dark: "#dfe5ee", light: "#eef1f6", rough: 0.5, metal: 0.0 },
  { dark: "#d8372f", light: "#c62d26", rough: 0.4, metal: 0.1 },
  { dark: "#3a414e", light: "#4b5362", rough: 0.95, metal: 0.0 },
  { dark: "#2b303a", light: "#3a404c", rough: 0.6, metal: 0.0 },
];

export interface FinishTable {
  uFinishColor: { value: THREE.Color[] };
  uFinishSurface: { value: THREE.Vector2[] };
}

export function finishTable(light: boolean): FinishTable {
  return {
    uFinishColor: { value: LOOKS.map((l) => new THREE.Color(light ? l.light : l.dark)) },
    uFinishSurface: { value: LOOKS.map((l) => new THREE.Vector2(l.rough, l.metal)) },
  };
}

export function partMaterial(color: THREE.Color, table: FinishTable, opacity = 1): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ color, transparent: opacity < 1, opacity, depthWrite: opacity >= 1 });
  m.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, table);
    shader.vertexShader = shader.vertexShader
      .replace("#include <common>", `#include <common>
attribute float aFinish;
uniform vec3 uFinishColor[${LOOKS.length}];
uniform vec2 uFinishSurface[${LOOKS.length}];
varying vec4 vFinish;
varying vec2 vSurface;`)
      .replace("#include <begin_vertex>", `#include <begin_vertex>
int finish = int(aFinish + 0.5);
vFinish = vec4(uFinishColor[finish], finish == 0 ? 1.0 : 0.0);
vSurface = uFinishSurface[finish];`);
    shader.fragmentShader = shader.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec4 vFinish;\nvarying vec2 vSurface;")
      .replace("#include <color_fragment>", "diffuseColor.rgb = mix(vFinish.rgb, diffuseColor.rgb, vFinish.a);")
      .replace("#include <roughnessmap_fragment>", "float roughnessFactor = vSurface.x;")
      .replace("#include <metalnessmap_fragment>", "float metalnessFactor = vSurface.y;")
      // Cut open, a part shows its inner faces. All in one flat tone they
      // read as the cut through solid material, without a cap to compute.
      .replace("#include <tonemapping_fragment>", `#ifdef DOUBLE_SIDED
if (!gl_FrontFacing) gl_FragColor.rgb = mix(diffuseColor.rgb, vec3(0.32, 0.42, 0.62), 0.55) * 0.62;
#endif
#include <tonemapping_fragment>`);
  };
  m.userData.part = true;
  m.forceSinglePass = true;
  m.customProgramCacheKey = () => "part";
  return m;
}

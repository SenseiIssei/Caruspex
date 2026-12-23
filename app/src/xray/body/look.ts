// How the body is drawn: as a sheet of clear lacquer over the technology.
// Seen straight on it is almost clear, towards its edges it closes, and the
// long lamps of a studio run over it. Only the nearest layer of the body is
// drawn (a pass that writes only depth goes first), so the far side does not
// shine through and the picture stays calm.
import * as THREE from "three";

export interface BodyColors {
  light: boolean;
  accent: string;
  sky: string;
}

const VERTEX = /* glsl */ `
#include <clipping_planes_pars_vertex>
attribute float aFinish;
varying vec3 vWorld;
varying vec3 vNormalW;
varying float vFinish;
void main() {
  vec4 world = modelMatrix * vec4(position, 1.0);
  vWorld = world.xyz;
  vNormalW = mat3(modelMatrix) * normal;
  vFinish = aFinish;
  vec4 mvPosition = viewMatrix * world;
  gl_Position = projectionMatrix * mvPosition;
  #include <clipping_planes_vertex>
}
`;

const FRAGMENT = /* glsl */ `
uniform vec3 uPaint;
uniform vec3 uGlass;
uniform vec3 uTrim;
uniform vec3 uLens;
uniform vec3 uTail;
uniform vec3 uRim;
uniform vec3 uShine;
uniform float uLight;
uniform float uFade;
varying vec3 vWorld;
varying vec3 vNormalW;
varying float vFinish;
#include <clipping_planes_pars_fragment>

float band(float a, float b, float soft, float x) {
  return smoothstep(a - soft, a + soft, x) * (1.0 - smoothstep(b - soft, b + soft, x));
}

// A photo studio: two long lamps overhead along the car, a bright horizon.
float studio(vec3 r) {
  float up = max(r.y, 0.001);
  vec2 p = r.xz / up;
  float lamps = r.y > 0.0 ? band(0.28, 0.95, 0.05, abs(p.y)) * band(-2.6, 2.6, 0.5, p.x) : 0.0;
  float horizon = band(-0.03, 0.2, 0.06, r.y);
  return lamps * 0.95 + horizon * 0.5 + 0.08 * smoothstep(-0.2, 1.0, r.y);
}

void main() {
  #include <clipping_planes_fragment>
  vec3 n = normalize(vNormalW);
  bool back = !gl_FrontFacing;
  if (back) n = -n;
  vec3 v = normalize(cameraPosition - vWorld);
  float ndv = clamp(dot(n, v), 0.0, 1.0);
  float edge = pow(1.0 - ndv, 3.0);
  float shine = studio(reflect(-v, n));
  float facing = 0.55 + 0.45 * n.y;

  vec3 base;
  float a;
  float gloss;
  int finish = int(vFinish + 0.5);
  if (finish == 1) {
    base = uGlass; a = mix(0.30, 0.26, uLight); gloss = 0.32;
  } else if (finish == 2) {
    base = uTrim; a = 0.62; gloss = 0.12;
  } else if (finish == 3) {
    base = uLens; a = 0.10; gloss = 0.5;
  } else if (finish == 4) {
    base = uTail; a = 0.42; gloss = 0.4;
  } else if (finish == 5) {
    base = uTrim; a = 0.55; gloss = 0.05;
  } else {
    base = uPaint * mix(0.75, 1.15, facing); a = mix(0.17, 0.20, uLight); gloss = 0.30;
  }
  // The inside, seen through a cut or an opening: plain and matt.
  if (back) { gloss *= 0.1; a *= 0.8; edge *= 0.35; }
  float rim = edge * (finish == 0 ? 0.62 : 0.4);
  float alpha = clamp(a + rim, 0.0, 0.94);
  // Mixed in the colours of the screen: the colour of the sheet goes there
  // first and is weighted after, or a thin sheet would come out as fog.
  vec3 sheet = sRGBTransferOETF(vec4(mix(base, uRim, clamp(edge * 0.75, 0.0, 1.0)), 1.0)).rgb;
  float glint = shine * gloss * (0.6 + 0.9 * edge);
  float cover = clamp(alpha + glint * 0.85, 0.0, 1.0);
  gl_FragColor = vec4((sheet * alpha + uShine * glint) * uFade, cover * uFade);
}
`;

export function bodyMaterials(c: BodyColors): { depth: THREE.ShaderMaterial; color: THREE.ShaderMaterial } {
  const color = (hex: string) => new THREE.Color(hex);
  const uniforms = {
    uPaint: { value: c.light ? color("#6f8bb8") : color(c.accent).lerp(color(c.sky), 0.55).lerp(color("#9fb4d6"), 0.35) },
    uGlass: { value: c.light ? color("#20304e") : color("#05080f") },
    uTrim: { value: c.light ? color("#1c2434") : color("#0a0d14") },
    uLens: { value: c.light ? color("#dfe9fb") : color("#cfe0ff") },
    uTail: { value: c.light ? color("#c41f1f") : color("#d8262b") },
    uRim: { value: c.light ? color("#33496f") : color(c.sky).lerp(color("#ffffff"), 0.45) },
    uShine: { value: c.light ? color("#ffffff") : color("#dbe8ff") },
    uLight: { value: c.light ? 1 : 0 },
    uFade: { value: 1 },
  };
  const depth = new THREE.ShaderMaterial({
    vertexShader: VERTEX,
    fragmentShader: "#include <clipping_planes_pars_fragment>\nvoid main() {\n#include <clipping_planes_fragment>\ngl_FragColor = vec4(0.0);\n}",
    clipping: true,
    transparent: true,
    colorWrite: false,
    side: THREE.DoubleSide,
    // A little behind the surface, so the lines of the joints lie on it.
    polygonOffset: true,
    polygonOffsetFactor: 1,
    polygonOffsetUnits: 2,
  });
  const look = new THREE.ShaderMaterial({
    vertexShader: VERTEX,
    fragmentShader: FRAGMENT,
    uniforms,
    clipping: true,
    transparent: true,
    depthWrite: false,
    side: THREE.DoubleSide,
    premultipliedAlpha: true,
    blending: THREE.CustomBlending,
    blendSrc: THREE.OneFactor,
    blendDst: THREE.OneMinusSrcAlphaFactor,
  });
  return { depth, color: look };
}

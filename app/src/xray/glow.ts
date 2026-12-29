// The red glow of the wheels' brakes. Unlike the other parts they have no
// colour of their own on file, so each material keeps what it looked like
// before the first glow and gets it back when the fault is gone.
import type * as THREE from "three";

interface Rest {
  colour: number;
  intensity: number;
}

function eachGlowing(root: THREE.Object3D, fn: (mat: THREE.MeshStandardMaterial) => void): void {
  root.traverse((o) => {
    const mat = (o as THREE.Mesh).material as THREE.MeshStandardMaterial | undefined;
    if (o.userData.glow && mat && "emissive" in mat) fn(mat);
  });
}

export function glow(root: THREE.Object3D, colour: THREE.Color, intensity: number): void {
  eachGlowing(root, (mat) => {
    mat.userData.rest ??= { colour: mat.emissive.getHex(), intensity: mat.emissiveIntensity } satisfies Rest;
    mat.emissive.copy(colour);
    mat.emissiveIntensity = intensity;
  });
}

export function endGlow(root: THREE.Object3D): void {
  eachGlowing(root, (mat) => {
    const rest = mat.userData.rest as Rest | undefined;
    if (!rest) return;
    mat.emissive.setHex(rest.colour);
    mat.emissiveIntensity = rest.intensity;
    delete mat.userData.rest;
  });
}

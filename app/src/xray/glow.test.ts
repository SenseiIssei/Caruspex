// The brakes stop glowing when the fault is gone.
import * as THREE from "three";
import { expect, it } from "vitest";
import { endGlow, glow } from "./glow";

it("gives the brakes their look back and leaves the rest alone", () => {
  const wheel = new THREE.Group();
  const disc = new THREE.Mesh(new THREE.BoxGeometry(), new THREE.MeshStandardMaterial({ emissive: 0x112233, emissiveIntensity: 0.4 }));
  disc.userData.glow = true;
  const tyre = new THREE.Mesh(new THREE.BoxGeometry(), new THREE.MeshStandardMaterial());
  wheel.add(disc, tyre);

  endGlow(wheel);
  glow(wheel, new THREE.Color(0xff0000), 0.5);
  glow(wheel, new THREE.Color(0xff0000), 0.8);
  expect([disc.material.emissive.getHex(), disc.material.emissiveIntensity]).toEqual([0xff0000, 0.8]);
  expect(tyre.material.emissive.getHex()).toBe(0);
  endGlow(wheel);
  expect([disc.material.emissive.getHex(), disc.material.emissiveIntensity]).toEqual([0x112233, 0.4]);
});

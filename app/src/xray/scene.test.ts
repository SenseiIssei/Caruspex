// What the X-ray scene holds on the graphics card, with a renderer that
// draws nothing: the body of the last car goes when a motorcycle follows,
// the mirrored room comes back after a restart of the driver, and the
// question whether there is WebGL leaves no context behind.
import * as THREE from "three";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { layoutOf } from "../../bench/car";
import type { XrayPalette } from "./scene";

const rooms: { dispose: ReturnType<typeof vi.fn>; texture: THREE.Texture }[] = [];
let lost = 0;

vi.mock("three", async (original) => {
  const three = await original<typeof THREE>();
  class WebGLRenderer {
    domElement = fake();
    info = { memory: { geometries: 0, textures: 0 }, programs: [], render: { calls: 0, triangles: 0 } };
    setPixelRatio() {}
    setClearColor() {}
    setSize() {}
    render() {}
    dispose() {}
    forceContextLoss() {}
  }
  class PMREMGenerator {
    fromScene() {
      const target = { dispose: vi.fn(), texture: new three.Texture() };
      rooms.push(target);
      return target;
    }
    dispose() {}
  }
  return { ...three, WebGLRenderer, PMREMGenerator };
});

// An element or canvas that takes everything and remembers its listeners.
function fake(): HTMLCanvasElement & { fire(type: string): void } {
  const listeners = new Map<string, () => void>();
  const paint = new Proxy({}, { get: () => () => ({ addColorStop() {} }), set: () => true });
  const gl = { getExtension: () => ({ loseContext: () => lost++ }) };
  return {
    style: {},
    clientWidth: 800,
    clientHeight: 500,
    ownerDocument: { addEventListener() {}, removeEventListener() {} },
    getRootNode: () => fake(),
    setAttribute() {},
    appendChild() {},
    remove() {},
    getContext: (type: string) => (type === "2d" ? paint : gl),
    addEventListener: (type: string, fn: () => void) => listeners.set(type, fn),
    removeEventListener() {},
    fire: (type: string) => listeners.get(type)?.(),
  } as unknown as HTMLCanvasElement & { fire(type: string): void };
}

beforeAll(() => {
  vi.stubGlobal("window", { devicePixelRatio: 1 });
  vi.stubGlobal("document", { visibilityState: "visible", createElement: fake, createElementNS: fake, addEventListener() {}, removeEventListener() {} });
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.stubGlobal("requestAnimationFrame", () => 1);
  vi.stubGlobal("cancelAnimationFrame", () => undefined);
});
afterAll(() => vi.unstubAllGlobals());

const palette = {
  light: false, accent: "#6fa8ff", sky: "#8fc7ff", good: "#40c080", warn: "#ffc040", bad: "#ff5050", info: "#60b0ff",
  bus: new Proxy({}, { get: () => "#80a0ff" }),
} as unknown as XrayPalette;

type Inside = { skin: { mesh: THREE.BufferGeometry } | null; renderer: { domElement: ReturnType<typeof fake> }; scene: THREE.Scene };

describe("X-ray scene", () => {
  it("lets go of the last car's body when a motorcycle follows", async () => {
    const { XrayScene } = await import("./scene");
    const scene = new XrayScene(fake(), palette, true);
    const inside = scene as unknown as Inside;
    scene.setCar(layoutOf({ car: "Volkswagen|Golf|VII" }));
    await scene.whenReady();
    const freed = vi.fn();
    inside.skin!.mesh.addEventListener("dispose", freed);
    scene.setCar(layoutOf({ car: "Honda|CB500F|I" }));
    expect(freed).toHaveBeenCalledTimes(1);
    expect(inside.skin).toBeNull();
    scene.dispose();
  }, 60_000);

  it("draws the mirrored room again after the driver restarted", async () => {
    const { XrayScene } = await import("./scene");
    const scene = new XrayScene(fake(), palette, true);
    const inside = scene as unknown as Inside;
    const first = rooms.at(-1)!;
    inside.renderer.domElement.fire("webglcontextrestored");
    const second = rooms.at(-1)!;
    expect(second).not.toBe(first);
    expect(first.dispose).toHaveBeenCalled();
    expect(inside.scene.environment).toBe(second.texture);
    scene.dispose();
    expect(second.dispose).toHaveBeenCalled();
  });

  it("asks for WebGL without keeping a context", async () => {
    const { webglAvailable } = await import("./scene");
    const before = lost;
    expect(webglAvailable()).toBe(true);
    expect(lost).toBe(before + 1);
  });
});

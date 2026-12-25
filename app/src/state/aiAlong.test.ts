// The switch shows what the backend says, never what was clicked.
import { beforeEach, expect, it, vi } from "vitest";
import type { AiState } from "../api";

const world = vi.hoisted(() => ({
  answer: (() => Promise.resolve(null)) as (command: string) => Promise<unknown>,
  told: (() => undefined) as (state: unknown) => void,
  toasts: [] as string[],
}));
vi.mock("../api", async (original) => ({
  ...(await original<object>()),
  call: (command: string) => world.answer(command),
  on: (_: string, handler: (state: unknown) => void) => {
    world.told = handler;
    return () => undefined;
  },
}));
vi.mock("../components/Toast", () => ({ toast: (text: string) => world.toasts.push(text) }));

const { aiStore, startAi, switchAi } = await import("./aiAlong");
const on: AiState = { on: true, calls: [] };
const off: AiState = { on: false, calls: [] };

beforeEach(() => {
  aiStore.set({ known: false, open: false, ...off });
  world.toasts.length = 0;
});

it("is not offered on a phone", async () => {
  world.answer = () => Promise.resolve(null);
  startAi();
  await Promise.resolve();
  expect(aiStore.get().known).toBe(false);
});

it("keeps an event that came before the first answer", async () => {
  let answer: (state: AiState) => void = () => undefined;
  world.answer = () => new Promise((resolve) => (answer = resolve));
  startAi();
  world.told(on);
  answer(off);
  await new Promise((resolve) => setTimeout(resolve));
  expect(aiStore.get()).toMatchObject({ known: true, on: true });
});

it("stays off and says why when it cannot be switched on", async () => {
  world.answer = () => Promise.reject("in use");
  await switchAi(true);
  expect(aiStore.get().on).toBe(false);
  expect(world.toasts).toEqual(["in use"]);
});

// The notice about damaged settings stays until it has been read.
import { beforeEach, expect, it, vi } from "vitest";

const state = vi.hoisted(() => ({ calls: [] as string[], file: null as string | null, read: true, asked: 0 }));
vi.mock("../api", async (original) => ({
  ...(await original<object>()),
  call: (command: string) => {
    state.calls.push(command);
    return Promise.resolve(command === "settings_damaged" ? state.file : undefined);
  },
}));
vi.mock("../components/Modal", () => ({
  confirm: () => {
    state.asked += 1;
    return Promise.resolve(state.read);
  },
}));

const { tellDamagedSettings } = await import("./settingsNotice");

beforeEach(() => Object.assign(state, { calls: [], file: "settings.json.damaged", read: true, asked: 0 }));

it("says nothing when the settings are whole", async () => {
  state.file = null;
  await tellDamagedSettings();
  expect(state.asked).toBe(0);
  expect(state.calls).toEqual(["settings_damaged"]);
});

it("tells about the damaged file once", async () => {
  await tellDamagedSettings();
  expect(state.asked).toBe(1);
  expect(state.calls).toEqual(["settings_damaged", "settings_damaged_seen"]);
});

it("tells again when the notice was closed without reading", async () => {
  state.read = false;
  await tellDamagedSettings();
  expect(state.calls).toEqual(["settings_damaged"]);
});

import { beforeEach, describe, expect, it, vi } from "vitest";

const { noteStep } = vi.hoisted(() => ({ noteStep: vi.fn() }));
vi.mock("./noteStep", () => ({ noteStep }));

beforeEach(() => {
  noteStep.mockClear();
  vi.resetModules();
});

function broken(message: string, stack: string): Error {
  const error = new TypeError(message);
  error.stack = stack;
  return error;
}

describe("an error of the interface", () => {
  it("says what and where, without the address", async () => {
    const { noteError } = await import("./uiErrors");
    // Chromium, then WebKit.
    noteError(broken("x is null", "TypeError: x is null\n    at Kp (http://tauri.localhost/assets/index-Bwi_eksZ.js:1:234567)\n    at a (http://tauri.localhost/assets/FaultsPage-D1.js:2:99)"));
    expect(noteStep).toHaveBeenLastCalledWith("interface error: TypeError: x is null at index-Bwi_eksZ.js:1:234_567 < FaultsPage-D1.js:2:99");
    noteError(broken("y", "Kp@tauri://localhost/assets/index-Bwi_eksZ.js:1:1234567"));
    expect(noteStep).toHaveBeenLastCalledWith("interface error: TypeError: y at index-Bwi_eksZ.js:1:1_234_567");
    noteError("not connected");
    expect(noteStep).toHaveBeenLastCalledWith("interface error: not connected");
  });

  it("names what was thrown when it is no error", async () => {
    const { noteError } = await import("./uiErrors");
    noteError({ code: 5, message: "gone", vin: "SECRET" });
    expect(noteStep).toHaveBeenLastCalledWith("interface error: Object: gone {code, message, vin}");
    noteError(Object.create(null));
    expect(noteStep).toHaveBeenLastCalledWith("interface error: Object {}");
    noteError(new Map());
    expect(noteStep).toHaveBeenLastCalledWith("interface error: Map {}");
  });

  it("is told once, and so are only a few of them", async () => {
    const { noteError } = await import("./uiErrors");
    for (let i = 0; i < 100; i++) noteError("the same");
    expect(noteStep).toHaveBeenCalledTimes(1);
    for (let i = 0; i < 100; i++) noteError(`number ${i}`);
    expect(noteStep).toHaveBeenCalledTimes(20);
  });
});

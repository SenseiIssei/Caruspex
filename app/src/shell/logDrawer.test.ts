// What stands in the log window can be posted: the lines of the interface go
// through the backend too, and the button copies what is on screen.
import { afterEach, describe, expect, it, vi } from "vitest";

const { call, toast } = vi.hoisted(() => ({ call: vi.fn(), toast: vi.fn() }));
vi.mock("../components/Toast", async (original) => ({ ...(await original<typeof import("../components/Toast")>()), toast }));
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), call }));

import { appendLog, clearLog, logStore, session } from "../state/session";
import { copyLog } from "./LogDrawer";

afterEach(() => {
  clearLog();
  vi.unstubAllGlobals();
});

describe("the log window", () => {
  it("shows its own lines as the backend gives them back, and copies them", async () => {
    call.mockImplementation((name: string, { line, text }: { line: string; text: string }) =>
      Promise.resolve(name === "log_to_copy" ? text.replace("Ready", "clean") : line.replace("Jakob", "~")),
    );
    appendLog("Log goes to /home/Jakob/car.log");
    appendLog("Ready");
    await vi.waitFor(() => expect(logStore.get().lines).toHaveLength(2));
    const lines = logStore.get().lines;
    expect(lines.map((l) => l.slice(10))).toEqual(["Log goes to /home/~/car.log", "Ready"]);

    const writeText = vi.fn(() => Promise.resolve());
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    await copyLog();
    expect(writeText).toHaveBeenCalledWith(lines.join("\n").replace("Ready", "clean"));

    // The VIN to take out can come from another control unit than the engine.
    session.set({ unitVin: { vin: "ZFA26300009123456", unit: "Body computer", conflict: false, text: "" } });
    await copyLog();
    session.set({ unitVin: null });
    expect(call).toHaveBeenLastCalledWith("log_to_copy", { text: lines.join("\n"), vin: "ZFA26300009123456" });
  });

  it("copies nothing when the lines could not be cleaned, and says what else helps", async () => {
    call.mockImplementation((name: string) => (name === "log_to_copy" ? Promise.reject(new Error("no")) : Promise.resolve("Ready")));
    const writeText = vi.fn(() => Promise.resolve());
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    await copyLog("WAUZZZ8Z01N000417");
    expect(writeText).not.toHaveBeenCalled();
    expect(toast).toHaveBeenLastCalledWith(expect.stringContaining("Problem melden"), "warning", 12000);
  });
});

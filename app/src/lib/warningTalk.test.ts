import { describe, expect, it } from "vitest";
import { CLEAR_MS, HOLD_MS, REPEAT_MS, WarningTalk, type Spoken } from "./warningTalk";

const mil: Spoken = { key: "mil", text: "lamp" };
const volts: Spoken = { key: "low", text: "voltage", measured: true };
const hot: Spoken = { key: "hot", text: "hot", measured: true, repeat: true };

describe("WarningTalk", () => {
  it("keeps quiet about what was on screen when the page was opened", () => {
    const talk = new WarningTalk();
    expect(talk.next([mil], 0)).toEqual([]);
    expect(talk.next([mil, { key: "P0300", text: "misfire" }], 1000)).toEqual(["misfire"]);
    expect(talk.next([mil, { key: "P0300", text: "misfire" }], 2000)).toEqual([]);
  });

  it("says a lamp once, also when its state was missing in between", () => {
    const talk = new WarningTalk();
    talk.next([], 0);
    expect(talk.next([mil], 1)).toEqual(["lamp"]);
    talk.next([], 2);
    expect(talk.next([mil], 2 + 2 * CLEAR_MS)).toEqual([]);
  });

  it("waits until a measured value has stayed bad", () => {
    const talk = new WarningTalk();
    expect(talk.next([volts], 0)).toEqual([]);
    // Back for a moment: the time starts again.
    talk.next([], HOLD_MS - 100);
    expect(talk.next([volts], HOLD_MS)).toEqual([]);
    expect(talk.next([volts], 2 * HOLD_MS - 1)).toEqual([]);
    expect(talk.next([volts], 2 * HOLD_MS)).toEqual(["voltage"]);
    expect(talk.next([volts], 100 * HOLD_MS)).toEqual([]);
  });

  it("does not repeat a value that hovers, but one that was fine for a while", () => {
    const talk = new WarningTalk();
    talk.next([volts], 0);
    expect(talk.next([volts], HOLD_MS)).toEqual(["voltage"]);
    talk.next([], HOLD_MS + 1);
    talk.next([volts], HOLD_MS + 2);
    expect(talk.next([volts], 3 * HOLD_MS)).toEqual([]);
    talk.next([], 3 * HOLD_MS + 1);
    const later = 3 * HOLD_MS + 1 + CLEAR_MS;
    expect(talk.next([volts], later)).toEqual([]);
    expect(talk.next([volts], later + HOLD_MS)).toEqual(["voltage"]);
  });

  it("comes back to an engine that stays too hot", () => {
    const talk = new WarningTalk();
    talk.next([hot], 0);
    expect(talk.next([hot], HOLD_MS)).toEqual(["hot"]);
    expect(talk.next([hot], HOLD_MS + REPEAT_MS - 1)).toEqual([]);
    expect(talk.next([hot], HOLD_MS + REPEAT_MS)).toEqual(["hot"]);
  });
});

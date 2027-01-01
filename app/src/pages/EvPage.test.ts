import { describe, expect, it } from "vitest";
import { withoutStop } from "./EvPage";

describe("electric car battery", () => {
  it("puts the error of the control unit into a sentence without a second full stop", () => {
    expect(withoutStop("Keine Antwort vom Steuergerät (NO DATA).")).toBe("Keine Antwort vom Steuergerät (NO DATA)");
    expect(withoutStop("制御ユニットから応答がありません。")).toBe("制御ユニットから応答がありません");
    expect(withoutStop("Timeout")).toBe("Timeout");
  });
});

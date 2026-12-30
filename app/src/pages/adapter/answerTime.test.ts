import { expect, it } from "vitest";
import { answerTime } from "./answerTime";

it("names no time when nothing was measured", () => {
  expect(answerTime(0)).toBeUndefined();
  expect(answerTime(0.2)).toBe("<1");
  expect(answerTime(21.4)).toBe("21");
});

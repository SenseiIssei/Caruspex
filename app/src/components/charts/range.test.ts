// The legend of the chart writes its numbers like the table below it.
import { afterAll, expect, it } from "vitest";
import { setLanguage } from "../../i18n";
import { rangeText } from "./TimeSeriesChart";

afterAll(() => setLanguage("de"));

it("writes the range of a value in the language of the app", async () => {
  await setLanguage("de");
  // A dot here would read as one thousand six hundred and eighty-two.
  expect(rangeText(1.6824, 3.682)).toBe("[1,682 … 3,682]");
  expect(rangeText(0, 8000)).toBe("[0 … 8.000]");
  expect(rangeText(-40, Number.NaN)).toBe("[-40 … ]");
  await setLanguage("en");
  expect(rangeText(1.6824, 8000)).toBe("[1.682 … 8,000]");
});

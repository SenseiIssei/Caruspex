import { expect, test } from "vitest";
import { endsTyping, halfWidth } from "./typing";
import { wifiAddress } from "../pages/connect/shared";
import { searchText } from "../pages/LexiconPage";
import { findPages } from "../shell/findPages";

const press = (key: string, keyCode: number, isComposing = false) => endsTyping({ key, nativeEvent: { isComposing, keyCode } });

test("Enter sends, but not the one that picks a word of the input method", () => {
  expect(press("Enter", 13)).toBe(true);
  expect(press("Enter", 13, true)).toBe(false);
  expect(press("Enter", 229)).toBe(false);
  expect(press("a", 65)).toBe(false);
});

test("letters and digits in full width count as the usual ones", () => {
  expect(halfWidth("ＡＴＩ　０１００")).toBe("ATI 0100");
  expect(searchText("Ｐ０１７１")).toBe("p0171");
  expect(findPages([{ name: "Wi-Fi" }], "ｗｉ", (p) => ({ name: p.name, group: "" }))).toHaveLength(1);
  expect(wifiAddress("１９２．１６８．０．１０：３５０００")).toEqual(wifiAddress("192.168.0.10:35000"));
});

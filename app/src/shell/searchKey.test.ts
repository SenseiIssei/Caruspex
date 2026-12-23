import { expect, test } from "vitest";
import { searchKey } from "./searchKey";

const press = (key: string, keyCode: number, isComposing = false) => searchKey({ key, keyCode, isComposing });

test("Enter, Escape and the arrows work the search", () => {
  expect(press("Enter", 13)).toBe("open");
  expect(press("Escape", 27)).toBe("close");
  expect(press("ArrowDown", 40)).toBe("down");
  expect(press("ArrowUp", 38)).toBe("up");
  expect(press("a", 65)).toBeNull();
});

test("they belong to the input method while it puts a word together", () => {
  for (const [key, code] of [["Enter", 13], ["Escape", 27], ["ArrowDown", 40], ["ArrowUp", 38], ["Tab", 9]] as const) {
    expect(press(key, code, true)).toBeNull();
    expect(press(key, 229)).toBeNull();
  }
});

import { expect, test } from "vitest";
import type { ConnectHelp } from "../../api";
import { adapterAnswered } from "./parts";

const help = (state: string) => ({ found: [], items: [{ id: "power", state, title: "", text: "" }] }) as unknown as ConnectHelp;

test("the search for all adapters is offered unless the adapter answered", () => {
  expect(adapterAnswered(null)).toBe(false);
  expect(adapterAnswered({ found: [], items: [] })).toBe(false);
  expect(adapterAnswered(help("problem"))).toBe(false);
  expect(adapterAnswered(help("fine"))).toBe(true);
});

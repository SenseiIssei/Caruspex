import { expect, test } from "vitest";
import { call } from "../../api";
import { hasNoSocket, socketGap } from "./shared";

test("a car from before the diagnostic socket is told apart from one with it", async () => {
  const find = async (query: string) => (await call("catalog_search", { query, limit: 1 }))[0]!;
  const old = await find("Trabant 601");
  expect([old.brand, await hasNoSocket(old, old.yearFrom)]).toEqual(["Trabant", true]);
  const golf = await find("Golf 7");
  expect([golf.brand, await hasNoSocket(golf, 2015)]).toEqual(["Volkswagen", false]);
  expect(await hasNoSocket(null, 2015)).toBe(false);
  // Not known is not the same as not there.
  expect(socketGap({ ...old, yearTo: 1976 }, 0)).toBe("none");
  expect(socketGap({ ...old, yearTo: 1977 }, 0)).toBe("unknown");
  expect(socketGap({ ...old, yearTo: 0 }, 0)).toBe("unknown");
  expect(socketGap(golf, 1)).toBeNull();
});

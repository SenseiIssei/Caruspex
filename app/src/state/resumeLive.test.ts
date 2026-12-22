import { beforeEach, expect, test } from "vitest";
import { claimLive, linkClosed, linkOpened, takeResume } from "./resumeLive";

beforeEach(() => {
  claimLive("nobody")();
  linkClosed(false);
});

test("the page that measured goes on once after a lost link came back", () => {
  const stop = claimLive("live");
  linkClosed(true);
  stop(); // the page switches its button off when the link is gone
  linkOpened(true);
  expect(takeResume("gauges")).toBe(false);
  expect(takeResume("live")).toBe(true);
  expect(takeResume("live")).toBe(false);
});

test("only the page that started last goes on", () => {
  const gauges = claimLive("gauges");
  claimLive("drive");
  gauges(); // no longer its own
  linkClosed(true);
  linkOpened(true);
  expect(takeResume("gauges")).toBe(false);
  expect(takeResume("drive")).toBe(true);
});

test("nothing starts after a stop, a wanted disconnect or a connection by hand", () => {
  claimLive("live")();
  linkClosed(true);
  linkOpened(true);
  expect(takeResume("live")).toBe(false);

  claimLive("live");
  linkClosed(false);
  linkOpened(true);
  expect(takeResume("live")).toBe(false);

  linkClosed(true);
  linkOpened(false);
  expect(takeResume("live")).toBe(false);
});

// The report on its way out of the window: WebKit lets a page copy only right
// after a press, so nothing may come before that.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const calls: string[] = [];
const answers: Record<string, (args: never) => Promise<unknown>> = {};
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  call: (name: string, args: { url?: string }) => {
    calls.push(name === "open_url" ? args.url! : name);
    return answers[name]?.(args as never) ?? Promise.resolve(null);
  },
}));

import type { ProblemInput } from "../api";
import { carryLetter } from "./issue";
import { makeDraft, problemIssue, problemMail, type Draft } from "./reportText";

const carry = (to: "github" | "mail", draft: Draft) =>
  carryLetter(to, (copied) => (to === "github" ? problemIssue : problemMail)(draft, copied), draft.text);

const text = JSON.stringify({ kind: "connect", error: "No answer", words: "It hangs", trace: ["x".repeat(9000)] });
const long = { text, packed: "x".repeat(40_000) };
const body = () => new URLSearchParams(calls.at(-1)!.slice(calls.at(-1)!.indexOf("?"))).get("body")!;

const writeText = vi.fn((_: string) => Promise.resolve());
beforeEach(() => vi.stubGlobal("navigator", { clipboard: { writeText } }));
afterEach(() => {
  vi.unstubAllGlobals();
  writeText.mockReset();
  calls.length = 0;
  for (const name of Object.keys(answers)) delete answers[name];
});

describe("the draft", () => {
  const input = {} as ProblemInput;

  it("brings the packed text of just that report", async () => {
    answers.problem_draft = () => Promise.resolve("report");
    answers.problem_packed = ({ text }: { text: string }) => Promise.resolve(`packed ${text}`);
    expect(await makeDraft(input)).toEqual({ text: "report", packed: "packed report" });
  });

  it("is there without a packed text as well", async () => {
    answers.problem_draft = () => Promise.resolve(text);
    answers.problem_packed = () => Promise.reject(new Error("no"));
    const draft = await makeDraft(input);
    expect(draft.text).toBe(text);
    expect(await carry("github", draft)).toBe("copied");
  });
});

describe.each(["github", "mail"] as const)("a report that is too long (%s)", (to) => {
  it("is copied in the press itself, before anything else", async () => {
    const going = carry(to, long);
    // Not awaited yet: this is still the press.
    expect(writeText).toHaveBeenCalledExactlyOnceWith(text);
    expect(calls).toEqual([]);
    expect(await going).toBe("copied");
    expect(calls).toHaveLength(1);
    expect(body()).toContain("it is copied already");
  });

  it.each([
    ["is refused", () => writeText.mockRejectedValueOnce(new Error("NotAllowedError"))],
    ["does not exist", () => vi.stubGlobal("navigator", {})],
  ])("opens all the same when copying %s, and does not claim it", async (_, fail) => {
    fail();
    expect(await carry(to, long)).toBe("not copied");
    expect(calls).toHaveLength(1);
    expect(body()).toContain('[Please press "Copy text" in Caruspex and paste the report here]');
    expect(body()).not.toContain("copied already");
  });
});

it("needs no copy when the whole report fits", async () => {
  expect(await carry("github", { text: JSON.stringify({ kind: "connect", error: "No answer" }), packed: "p" })).toBe("whole");
  expect(writeText).not.toHaveBeenCalled();
  expect(calls).toHaveLength(1);
});

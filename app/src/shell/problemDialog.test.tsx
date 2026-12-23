// The ways out of the report window: the private page for holes in the
// program stands wherever a public issue is offered, and a mail that fits.
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";

// Rendering to text has no live store.
vi.mock("../lib/store", async (original) => ({
  ...(await original<typeof import("../lib/store")>()),
  useStore: (store: { get(): object }, select: (state: object) => unknown) => select(store.get()),
}));

import type { SharedRecording } from "../api";
import { problemStore, reportProblem } from "../state/problem";
import { PRIVATE_PAGE, ShareDialog } from "./ShareRecording";
import { problemMail, ProblemHost } from "./ProblemDialog";

const PRIVATE = "Bitte hier privat melden.";

describe("the private page", () => {
  it("is the one for security advisories", () => {
    expect(PRIVATE_PAGE).toBe("https://github.com/SenseiIssei/Caruspex/security/advisories/new");
  });

  it("stands in every file that leads to a public issue", () => {
    const sources = import.meta.glob<string>("../**/*.tsx", { query: "?raw", import: "default", eager: true });
    const files = Object.entries(sources).filter(([name, text]) => !name.includes(".test.") && /ISSUE_PAGE|issues\/new/.test(text));
    expect(files.map(([name]) => name.split("/").pop()).sort()).toEqual(["KklFirstTestPage.tsx", "ProblemDialog.tsx", "ShareRecording.tsx"]);
    for (const [name, text] of files) expect(text, name).toContain("<SecurityLink />");
  });

  it("stands in the window, after a crash and when sharing a recording", () => {
    reportProblem();
    expect(renderToStaticMarkup(<ProblemHost />)).toContain(PRIVATE);
    reportProblem({ kind: "crash", crash: { path: "x", text: "Message: a" } as never });
    expect(renderToStaticMarkup(<ProblemHost />)).toContain(PRIVATE);
    problemStore.set({ open: null });
    const preview = { vins: [], requests: [], sample: [], bytes: 1, durationSeconds: 1, exchanges: 1 };
    const shared = { file: "", preview } as unknown as SharedRecording;
    expect(renderToStaticMarkup(<ShareDialog path="a.jsonl" shared={shared} version="1" onClose={() => undefined} />)).toContain(PRIVATE);
  });
});

describe("a report by mail", () => {
  const report = (error: string) => JSON.stringify({ kind: "connect", error }, null, 2);
  const parts = (url: string) => new URLSearchParams(url.slice(url.indexOf("?")));

  it("holds the report when it fits", () => {
    const { url, whole } = problemMail(report("No answer & more\nsecond"), 1900);
    expect(whole).toBe(true);
    expect(url.startsWith("mailto:dev@senseiissei.dev?subject=")).toBe(true);
    expect([...parts(url).keys()]).toEqual(["subject", "body"]);
    expect(parts(url).get("subject")).toBe("Caruspex: Problem: No answer & more");
    expect(parts(url).get("body")).toContain(report("No answer & more\nsecond").replace(/\n/g, "\r\n"));
  });

  it("leaves a place for it when it does not", () => {
    for (const error of ["x".repeat(3000), "点".repeat(3000)]) {
      const { url, whole } = problemMail(report(error), 1900);
      expect(whole).toBe(false);
      expect(url.length).toBeLessThanOrEqual(1900);
      expect(parts(url).get("body")).toContain("[Please paste the report here]");
    }
  });
});

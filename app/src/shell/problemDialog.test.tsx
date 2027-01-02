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
import { needsWords, problemIssue, problemMail } from "../lib/reportText";
import ProblemDialog, { toggleLine } from "./ProblemDialog";

const PRIVATE = "Bitte hier privat melden.";

describe("the private page", () => {
  it("is the one for security advisories", () => {
    expect(PRIVATE_PAGE).toBe("https://github.com/SenseiIssei/Caruspex/security/advisories/new");
  });

  // GitHub shows the private way itself on the page where a form is chosen.
  it("stands in every file that leads to a public issue", () => {
    const sources = import.meta.glob<string>("../**/*.tsx", { query: "?raw", import: "default", eager: true });
    const files = Object.entries(sources).filter(([name, text]) => !name.includes(".test.") && /openIssue|sendReport\(|issues\/new(?!\/choose)|makeTestReport/.test(text));
    expect(files.map(([name]) => name.split("/").pop()).sort()).toEqual(["KklFirstTestPage.tsx", "ProblemDialog.tsx", "RepairAnswer.tsx", "ShareRecording.tsx", "TestReportDialog.tsx"]);
    for (const [name, text] of files) {
      expect(text, name).toContain("<SecurityLink />");
      expect(text, name).toContain("<PasteNote />");
    }
  });

  it("stands in the window, after a crash and when sharing a recording", () => {
    reportProblem();
    expect(renderToStaticMarkup(<ProblemDialog problem={problemStore.get().open!} />)).toContain(PRIVATE);
    reportProblem({ kind: "crash", crash: { path: "x", text: "Message: a" } as never });
    expect(renderToStaticMarkup(<ProblemDialog problem={problemStore.get().open!} />)).toContain(PRIVATE);
    problemStore.set({ open: null });
    const preview = { vins: [], requests: [], sample: [], bytes: 1, durationSeconds: 1, exchanges: 1 };
    const shared = { file: "", preview } as unknown as SharedRecording;
    expect(renderToStaticMarkup(<ShareDialog path="a.jsonl" shared={shared} version="1" onClose={() => undefined} />)).toContain(PRIVATE);
  });
});

const report = (error: string, more: object = {}) => JSON.stringify({ kind: "connect", error, ...more }, null, 2);
// What pack_report makes of it; the letters stand for themselves.
const PACKED = "caruspex-report:1:7VZNb9swDP0r";
const parts = (url: string) => new URLSearchParams(url.slice(url.indexOf("?")));

describe("what the user was doing", () => {
  it("is asked with an example and sentences to tap, and holds nothing up", () => {
    reportProblem({ kind: "connect", error: "No answer" });
    const html = renderToStaticMarkup(<ProblemDialog problem={problemStore.get().open!} />);
    expect(html).toContain('placeholder="Zum Beispiel: Ich wollte den Adapter verbinden."');
    for (const s of ["Es war das erste Mal", "Früher ging es", "Es passiert jedes Mal"]) expect(html).toContain(s);
    expect(html).not.toContain("required");
    reportProblem();
    expect(renderToStaticMarkup(<ProblemDialog problem={problemStore.get().open!} />)).toContain('placeholder="Zum Beispiel: Ich wollte den Fehlerspeicher lesen."');
    problemStore.set({ open: null });
  });

  it("is needed only when the report says nothing by itself", () => {
    expect(needsWords(JSON.stringify({ kind: "manual", connected: "no" }))).toBe(true);
    expect(needsWords(JSON.stringify({ kind: "manual", words: "It hangs" }))).toBe(false);
    expect(needsWords(report("No answer"))).toBe(false);
    const tapped = JSON.stringify({ kind: "manual", words: "Every time\nIt used to work" });
    expect(needsWords(tapped, ["Every time", "It used to work"])).toBe(true);
    expect(needsWords(tapped, ["Every time"])).toBe(false);
  });

  it("takes a tapped sentence in and out", () => {
    expect(toggleLine("", "a")).toBe("a");
    expect(toggleLine("I drove. ", "a")).toBe("I drove.\na");
    expect(toggleLine("I drove.\na\nb", "a")).toBe("I drove.\nb");
    expect(toggleLine("I drove.\na\nb", "c", ["a", "b"])).toBe("I drove.\nc");
    expect(toggleLine("a", "c", ["a"])).toBe("c");
  });

  it("stands at its place on GitHub and in a mail", () => {
    const text = report("No answer", { words: "It used to work" });
    expect(parts(problemIssue({ text, packed: PACKED }).url).get("body")).toMatch(/^What I was doing:\nIt used to work\n\nReport/);
    expect(parts(problemMail({ text, packed: PACKED }, true, 1900).url).get("body")).toMatch(/^What I was doing:\r\nIt used to work\r\n/);
  });
});

describe("a report on GitHub", () => {
  it("is whole when it is short", () => {
    const text = report("No answer");
    const { url, whole } = problemIssue({ text, packed: PACKED });
    expect(whole).toBe(true);
    expect(parts(url).get("body")).toContain(text);
    expect(parts(url).get("body")).not.toContain(PACKED);
  });

  it("goes along packed when it is long, with what happened last to read", () => {
    const trace = Array.from({ length: 400 }, (_, i) => `${i}.00 > 01 0C -> 41 0C ${i}`);
    const packed = `caruspex-report:1:${"x".repeat(3000)}`;
    for (const c of ["x", "点", "🚗", "\"", "\n"]) {
      const { url, whole } = problemIssue({ text: report(c.repeat(2000), { words: c.repeat(1000), trace }), packed });
      expect(url.length, c).toBeLessThanOrEqual(7000);
      expect(whole, c).toBe(true);
      expect(parts(url).get("body"), c).toContain(`\n${packed}\n`);
    }
    const body = parts(problemIssue({ text: report("No answer", { words: "It hangs", trace }), packed }).url).get("body")!;
    expect(body).toMatch(/^What I was doing:\nIt hangs\n/);
    expect(body).toContain('"kind": "connect"');
    expect(body).toContain("41 0C 399\n```");
  });

  it("leaves a place for it when even that is too long", () => {
    const { url, whole } = problemIssue({ text: report("No answer", { words: "It hangs", trace: ["x".repeat(9000)] }), packed: "x".repeat(8000) });
    expect(whole).toBe(false);
    expect(parts(url).get("body")).toMatch(/^What I was doing:\nIt hangs\n\n\[Please paste the report here/);
  });
});

describe("a report by mail", () => {
  it("holds the report when it fits", () => {
    const { url, whole } = problemMail({ text: report("No answer & more\nsecond"), packed: PACKED }, true, 1900);
    expect(whole).toBe(true);
    expect(url.startsWith("mailto:dev@senseiissei.dev?subject=")).toBe(true);
    expect([...parts(url).keys()]).toEqual(["subject", "body"]);
    expect(parts(url).get("subject")).toBe("Caruspex: Problem: No answer & more");
    expect(parts(url).get("body")).toContain(report("No answer & more\nsecond").replace(/\n/g, "\r\n"));
  });

  it("leaves a place for it when it does not", () => {
    for (const c of ["x", "点", "🚗"]) {
      const { url, whole } = problemMail({ text: report(c.repeat(3000), { words: c.repeat(1000) }), packed: "x".repeat(2000) }, true, 1900);
      expect(whole).toBe(false);
      expect(url.length).toBeLessThanOrEqual(1900);
      expect(parts(url).get("body")).toContain("[Please paste the report here");
    }
  });
});

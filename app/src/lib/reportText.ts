// A problem report on its way into an issue or a mail. Their addresses take a
// few thousand characters and a report has more: then it goes along packed
// (pack_report in crates/caruspex-record), and whoever opens the issue still
// reads what it is about and what happened last. Nothing is cut without a
// word: what does not fit even so is copied, and there is a place to paste it.
import { call } from "../api";
import type { ProblemInput } from "../api";
import { saysNothing } from "../state/problem";
import { copyText } from "./clipboard";
import { ISSUE_LIMIT, ISSUE_PAGE, MAIL, MAIL_LIMIT, openIssue } from "./issue";

interface Report {
  kind?: string;
  error?: string;
  words?: string;
  trace?: string[];
  details?: string[];
}

// A report and what pack_report makes of it. They come together: WebKit lets
// a page copy only right after a press, so then nothing may be waited for.
export interface Draft {
  text: string;
  packed: string;
}

export async function makeDraft(input: ProblemInput): Promise<Draft> {
  const text = await call("problem_draft", { input });
  // Without the packed text it is too long sooner, and then it is copied.
  return { text, packed: await call("problem_packed", { text }).catch(() => text) };
}

export interface Letter {
  url: string;
  // Whether the whole report is in it.
  whole: boolean;
}

// The title comes from the cleaned report too: the error on screen may name a
// port or an address.
function titleOf({ kind, error = "" }: Report): string {
  const first = Array.from(error.split("\n")[0]!).slice(0, 80).join("");
  return `${kind === "crash" ? "Crash" : "Problem"}: ${first}`.replace(/: $/, "");
}

// A report that says nothing by itself does not leave without a sentence.
export function needsWords(text: string): boolean {
  return saysNothing(text) && !(JSON.parse(text) as Report).words?.trim();
}

const LAST_LINES = 40;

function letter({ text, packed }: Draft, limit: number, copied: boolean, address: (title: string, body: string) => string): Letter {
  const report = JSON.parse(text) as Report;
  const { trace = [], details: _, ...about } = report;
  const make = (...blocks: string[]) => address(titleOf(report), blocks.join("\n\n"));
  const words = `What I was doing:\n${report.words ?? ""}`;
  const whole = `The whole report, packed (\`caruspex_cli read-report\` opens it):\n\n\`\`\`text\n${packed}\n\`\`\``;
  const summary = (last: number) => [
    words,
    `Report, cleaned by Caruspex:\n\n\`\`\`json\n${JSON.stringify(about, null, 2)}\n\`\`\``,
    ...(last > 0 ? [`What happened last:\n\n\`\`\`text\n${trace.slice(-last).join("\n")}\n\`\`\``] : []),
    whole,
  ];
  const fits = (url: string) => url.length <= limit;
  const plain = make(words, `Report, cleaned by Caruspex:\n\n\`\`\`json\n${text}\n\`\`\``);
  if (fits(plain)) return { url: plain, whole: true };
  let last = Math.min(LAST_LINES, trace.length);
  while (last > 0 && !fits(make(...summary(last)))) last--;
  // The words are in the packed report as well.
  for (const url of [make(...summary(last)), make(words, whole), make(whole)]) if (fits(url)) return { url, whole: true };
  const paste = copied ? "[Please paste the report here, it is copied already]\n" : '[Please press "Copy text" in Caruspex and paste the report here]\n';
  const withWords = make(words, paste);
  return { url: fits(withWords) ? withWords : make(paste), whole: false };
}

export function problemIssue(draft: Draft, copied = true, limit = ISSUE_LIMIT): Letter {
  return letter(draft, limit, copied, (title, body) => `${ISSUE_PAGE}?title=${encodeURIComponent(title)}&body=${encodeURIComponent(body)}`);
}

export function problemMail(draft: Draft, copied = true, limit = MAIL_LIMIT): Letter {
  return letter(draft, limit, copied, (title, body) => `mailto:${MAIL}?subject=${encodeURIComponent(`Caruspex: ${title}`)}&body=${encodeURIComponent(body.replace(/\n/g, "\r\n"))}`);
}

// Opens the issue or the mail with the whole report. What is too long is
// copied first; the way opens without that too, and asks for "Copy text".
export async function carry(to: "github" | "mail", draft: Draft): Promise<"whole" | "copied" | "not copied"> {
  const write = to === "github" ? problemIssue : problemMail;
  const { url, whole } = write(draft);
  const copied = !whole && (await copyText(draft.text));
  const address = whole || copied ? url : write(draft, false).url;
  await (to === "github" ? openIssue(address, !whole) : call("open_url", { url: address }));
  return whole ? "whole" : copied ? "copied" : "not copied";
}

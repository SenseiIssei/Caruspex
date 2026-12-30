// The way to a new issue on GitHub and to a mail, for every report. On a
// phone the GitHub app catches the address. It knows no issue forms and takes
// over only title and body (issue 485 arrived without a word), so there a
// test report goes into the body, under the headings of the form.
import { call } from "../api";
import { copyText } from "./clipboard";
import { isMobileApp } from "./platform";

export const ISSUE_PAGE = "https://github.com/SenseiIssei/Caruspex/issues/new";
export const MAIL = "dev@senseiissei.dev";

// GitHub takes about 8000 characters in an address. They count as written
// there, where a Chinese character has nine. Whoever is not signed in goes
// over the sign-in page, which writes the address a second time: from about
// 4600 characters on the text was gone after that, and with 7000 the page
// only showed an error.
export const ISSUE_LIMIT = 4400;

// Windows hands about 2000 characters of an address to the mail program and
// cuts off the rest without a word; phones take much more.
export const MAIL_LIMIT = isMobileApp ? 30_000 : 1900;

// The fields of .github/ISSUE_TEMPLATE/test-report.yml that the app fills in,
// with their headings, and those the form does not let stay empty.
export const FORM_HEADINGS = {
  car: "Car",
  year: "Year",
  engine: "Engine",
  vin: "VIN, shortened",
  interface: "Adapter or interface",
  adapter: "Adapter model",
  system: "Caruspex version and system",
};
const DETAILS = "What did not work, or anything else";
const NEEDED = ["car", "year", "interface", "adapter", "system"];

export type FormFields = Partial<Record<keyof typeof FORM_HEADINGS, string>>;

export interface Letter {
  url: string;
  // Whether the whole report is in it.
  whole: boolean;
}

// Writes the address of an issue or a mail. `copied`: what does not fit is
// on the clipboard.
export type Write = (copied: boolean) => Letter;

// Stands in the issue or the mail where the report belongs.
export const pasteHere = (copied: boolean): string =>
  copied ? "[Please paste the report here, it is copied already]\n" : '[Please press "Copy text" in Caruspex and paste the report here]\n';

// The start of a text that fits into an address, with a note where it was
// cut: at a line, or inside a long one, which may be all the user wrote.
export function fitting(text: string, most: number, note: string): string {
  if (encodeURIComponent(text).length <= most) return text;
  let room = most - encodeURIComponent(`\n${note}`).length;
  let end = 0;
  let line = 0;
  for (const c of text) {
    room -= encodeURIComponent(c).length;
    if (room < 0) break;
    if (c === "\n") line = end;
    end += c.length;
  }
  return `${text.slice(0, line > end / 2 ? line : end)}\n${note}`;
}

export function testReportUrl(title: string, fields: FormFields, details: string, copied = true, phone = isMobileApp): Letter {
  const ids = Object.keys(FORM_HEADINGS) as (keyof typeof FORM_HEADINGS)[];
  let start: string;
  if (phone) {
    const blocks = ids
      .filter((id) => fields[id] || NEEDED.includes(id))
      .map((id) => `### ${FORM_HEADINGS[id]}\n\n${fields[id] || "(please fill in)"}\n\n`);
    start = `${ISSUE_PAGE}?title=${encodeURIComponent(title)}&body=${encodeURIComponent(`${blocks.join("")}### ${DETAILS}\n\n`)}`;
  } else {
    const filled = ids.filter((id) => fields[id]).map((id) => `&${id}=${encodeURIComponent(fields[id]!)}`);
    start = `${ISSUE_PAGE}?template=test-report.yml&title=${encodeURIComponent(title)}${filled.join("")}&details=`;
  }
  const text = fitting(details, ISSUE_LIMIT - start.length, `[Cut off] ${pasteHere(copied)}`);
  return { url: start + encodeURIComponent(text), whole: text === details };
}

// Opens the page. On a phone the text is copied first, in case it gets lost
// on the way; PasteNote says so. Not when the caller copied something better.
export async function openIssue(url: string, copied = false): Promise<void> {
  // If that fails, the page has the text as well.
  if (isMobileApp && !copied) await copyText(new URL(url).searchParams.get("body") ?? "");
  await call("open_url", { url });
}

// A mail with the text, or, when that is too long, with a place to paste it.
export function mailTo(subject: string, body: string, copied = true, limit = MAIL_LIMIT): Letter {
  const make = (text: string) => `mailto:${MAIL}?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(text.replace(/\n/g, "\r\n"))}`;
  const url = make(body);
  return url.length <= limit ? { url, whole: true } : { url: make(pasteHere(copied)), whole: false };
}

// Opens the issue or the mail with a report. What is too long is copied
// first, in the press itself; the way opens without that too, and asks for
// "Copy text".
export async function carryLetter(to: "github" | "mail", write: Write, text: string): Promise<"whole" | "copied" | "not copied"> {
  const { url, whole } = write(true);
  const copied = !whole && (await copyText(text));
  const address = whole || copied ? url : write(false).url;
  await (to === "github" ? openIssue(address, !whole) : call("open_url", { url: address }));
  return whole ? "whole" : copied ? "copied" : "not copied";
}

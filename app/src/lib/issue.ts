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

// The whole lines from the start that fit into an address.
export function fitting(text: string, most: number): string {
  if (encodeURIComponent(text).length <= most) return text;
  const lines = text.split("\n");
  let used = encodeURIComponent("...").length;
  let n = 0;
  for (; n < lines.length; n++) {
    used += encodeURIComponent(`${lines[n]}\n`).length;
    if (used > most) break;
  }
  return [...lines.slice(0, n), "..."].join("\n");
}

export function testReportUrl(title: string, fields: FormFields, details: string, phone = isMobileApp): string {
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
  return start + encodeURIComponent(fitting(details, ISSUE_LIMIT - start.length));
}

// Opens the page. On a phone the text is copied first, in case it gets lost
// on the way; PasteNote says so. Not when the caller copied something better.
export async function openIssue(url: string, copied = false): Promise<void> {
  // If that fails, the page has the text as well.
  if (isMobileApp && !copied) await copyText(new URL(url).searchParams.get("body") ?? "");
  await call("open_url", { url });
}

// A mail with the text, or, when that is too long, with a place to paste it.
export function mailTo(subject: string, body: string, limit = MAIL_LIMIT): { url: string; whole: boolean } {
  const make = (text: string) => `mailto:${MAIL}?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(text.replace(/\n/g, "\r\n"))}`;
  const url = make(body);
  return url.length <= limit ? { url, whole: true } : { url: make("[Please paste the report here]\n"), whole: false };
}

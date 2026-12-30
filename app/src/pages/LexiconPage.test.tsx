import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { LexiconRows, ROWS_AT_ONCE } from "./LexiconPage";

type Hits = Parameters<typeof LexiconRows>[0]["hits"];

const codes = (count: number): Hits =>
  Array.from({ length: count }, (_, i) => ({ code: `P${i}`, family: "", familyLabel: "", text: "", severity: 1, systemName: "", severityLabel: "" }) as Hits[number]);
const built = (hits: Hits) =>
  renderToStaticMarkup(
    <table>
      <LexiconRows hits={hits} shown={hits.length} selected={null} onSelect={() => undefined} />
    </table>,
  ).split("<tr").length - 1;

it("does not build thousands of codes for the few on the screen", () => {
  expect(built(codes(3000))).toBe(ROWS_AT_ONCE);
  expect(built(codes(7))).toBe(7);
});

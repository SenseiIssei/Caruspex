import { localeNumber } from "../../i18n";

// The measured time in whole milliseconds. 0 means that no try was answered,
// which is no time at all.
export function answerTime(ms: number): string | undefined {
  if (ms <= 0) return undefined;
  return ms < 1 ? "<1" : localeNumber(ms, 0);
}

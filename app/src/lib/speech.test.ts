import { expect, test } from "vitest";
import { pickVoice } from "./speech";

const voice = (lang: string, more: { localService?: boolean; default?: boolean } = {}) => ({ lang, localService: true, default: false, ...more });

test("only a voice of the language that needs no internet", () => {
  const online = voice("de-DE", { localService: false });
  const local = voice("de_DE");
  expect(pickVoice([voice("en-US", { default: true }), online, local], "de", "en-US")).toBe(local);
  expect(pickVoice([online, voice("en-US")], "de", "de-DE")).toBeUndefined();
});

test("the region of the system comes first, then the default voice", () => {
  const us = voice("en-US", { default: true });
  const gb = voice("en-GB");
  expect(pickVoice([us, gb], "en", "en-GB")).toBe(gb);
  expect(pickVoice([gb, us], "en", "de-DE")).toBe(us);
});

test("Chinese is read by a Mandarin voice", () => {
  const hk = voice("zh-HK");
  const cn = voice("zh-CN");
  expect(pickVoice([hk, cn], "zh", "zh-HK")).toBe(cn);
  expect(pickVoice([hk], "zh", "zh-HK")).toBeUndefined();
  const tw = voice("zh-TW");
  expect(pickVoice([hk, cn, tw], "zh-Hant", "zh-HK")).toBe(tw);
  expect(pickVoice([hk, cn], "zh-Hant", "zh-TW")).toBe(cn);
});

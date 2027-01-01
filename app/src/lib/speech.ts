// Reads a text aloud with the voices of the system, in the language of the
// interface. Only voices that work without the internet: nothing about the
// car leaves the device. The WebView of Android has no speech output, there
// the app asks the system itself (AdapterPlugin.kt).
import { useEffect, useState } from "react";
import { call, insideTauri } from "../api";
import { language } from "../i18n";
import { isAndroid } from "./platform";

const native = isAndroid && insideTauri;
const engine: SpeechSynthesis | undefined = !native && typeof window !== "undefined" ? window.speechSynthesis : undefined;

type Voice = Pick<SpeechSynthesisVoice, "lang" | "localService" | "default">;

// "de_DE" on some systems, "de-DE" on others.
const parts = (tag: string) => tag.toLowerCase().split(/[-_]/);

// The best local voice for a language: the one the user chose in the system,
// then the region of the system. Chinese texts are Mandarin.
export function pickVoice<V extends Voice>(voices: readonly V[], code: string, system: string): V | undefined {
  const [base] = parts(code);
  const region = base === "zh" ? (code === "zh" ? "cn" : "tw") : parts(system)[0] === base ? parts(system).at(-1) : undefined;
  const fits = voices.filter((v) => v.localService && parts(v.lang)[0] === base);
  const near = fits.filter((v) => parts(v.lang).at(-1) === region);
  const from = near.length > 0 ? near : base === "zh" ? fits.filter((v) => !/hk|yue/i.test(v.lang)) : fits;
  return from.find((v) => v.default) ?? from[0];
}

const voice = () => (engine ? pickVoice(engine.getVoices(), language(), navigator.language) : undefined);

export function say(text: string): void {
  if (native) {
    void call("speak", { language: language(), text }).catch(() => undefined);
    return;
  }
  const found = voice();
  if (!engine || !found) return;
  const words = new SpeechSynthesisUtterance(text);
  words.voice = found;
  words.lang = found.lang;
  engine.speak(words);
}

// Whether there is a voice for the language of the interface; null until the
// system has said so. While `on`, the speech output of Android stays open.
export function useSpeech(on: boolean): boolean | null {
  const [ready, setReady] = useState<boolean | null>(null);
  const code = language();
  useEffect(() => {
    if (!on) return;
    let gone = false;
    if (native) {
      void call("speak", { language: code, text: "" }).then(
        (found) => !gone && setReady(found),
        () => !gone && setReady(false),
      );
      return () => {
        gone = true;
        void call("stop_speaking").catch(() => undefined);
      };
    }
    if (!engine) {
      setReady(false);
      return;
    }
    // The list of voices comes later on some systems.
    const look = () => setReady(voice() ? true : engine.getVoices().length > 0 ? false : null);
    look();
    engine.addEventListener?.("voiceschanged", look);
    // iOS lets a page speak only after a touch: this one opens the way.
    const open = () => engine.speak(new SpeechSynthesisUtterance(""));
    window.addEventListener("pointerup", open, { once: true });
    return () => {
      engine.removeEventListener?.("voiceschanged", look);
      window.removeEventListener("pointerup", open);
      engine.cancel();
    };
  }, [on, code]);
  return ready;
}

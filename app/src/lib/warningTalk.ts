// Which warnings of the driving mode are worth saying aloud, and when: each
// once when it appears, never the ones that were already on screen when the
// page was opened, and a measured value only once it has stayed bad.
export interface Spoken {
  key: string;
  text: string;
  // From a measured value: the voltage dips while the engine starts.
  measured?: boolean;
  // Said again while it lasts, because going on driving does harm.
  repeat?: boolean;
}

export const HOLD_MS = 5_000;
export const REPEAT_MS = 120_000;
// A value that was fine for this long may be reported once more.
export const CLEAR_MS = 60_000;

interface State {
  since: number;
  told: number | null;
  gone: number | null;
}

export class WarningTalk {
  private states = new Map<string, State>();
  private opened = false;

  next(list: readonly Spoken[], now: number): string[] {
    const say: string[] = [];
    const here = new Set(list.map((w) => w.key));
    for (const [key, s] of this.states) {
      if (here.has(key)) continue;
      if (s.told === null) this.states.delete(key);
      else s.gone ??= now;
    }
    for (const w of list) {
      let s = this.states.get(w.key);
      if (s?.gone != null) {
        if (w.measured && now - s.gone >= CLEAR_MS) s = undefined;
        else s.gone = null;
      }
      if (!s) {
        s = { since: now, told: !this.opened && !w.measured ? now : null, gone: null };
        this.states.set(w.key, s);
      }
      const due = s.told === null ? !w.measured || now - s.since >= HOLD_MS : w.repeat && now - s.told >= REPEAT_MS;
      if (!due) continue;
      s.told = now;
      say.push(w.text);
    }
    this.opened = true;
    return say;
  }
}

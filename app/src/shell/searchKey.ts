// What a key does in the page search, or null when it is not for the search.
// While an input method (Chinese, Japanese, Korean) puts a word together,
// Enter, Escape and the arrows belong to it. Some web views leave
// isComposing out for the key that ends the word; its code is 229 then.
export type SearchKey = "close" | "open" | "down" | "up" | "stay";
const KEYS: Partial<Record<string, SearchKey>> = { Escape: "close", Enter: "open", ArrowDown: "down", ArrowUp: "up", Tab: "stay" };

export function searchKey(e: { key: string; keyCode: number; isComposing: boolean }): SearchKey | null {
  if (e.isComposing || e.keyCode === 229) return null;
  return KEYS[e.key] ?? null;
}

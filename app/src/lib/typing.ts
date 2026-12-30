// Typing with an input method (Chinese, Japanese, Korean): Enter first picks
// the word it offers. Such an Enter must not connect or send anything. Some
// web views leave isComposing out for the key that ends the word; its code
// is 229 then.
export function endsTyping(e: { key: string; nativeEvent: { isComposing: boolean; keyCode: number } }): boolean {
  return e.key === "Enter" && !e.nativeEvent.isComposing && e.nativeEvent.keyCode !== 229;
}

// The same input methods type Latin letters and digits in full width
// ("Ｐ０１７１"). For codes, addresses and searches they mean the usual ones.
export const halfWidth = (text: string): string => text.normalize("NFKC");

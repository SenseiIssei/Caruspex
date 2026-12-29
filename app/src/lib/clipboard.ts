// The only way to the clipboard. WebKit (iPhone, Mac) lets a page copy only
// right after a press: a text that still has to be made, such as one the
// backend cleans first, goes there as a promise instead of being waited for.
export async function copyText(text: string | Promise<string>): Promise<boolean> {
  try {
    if (typeof text !== "string" && typeof ClipboardItem !== "undefined") {
      const blob = text.then((made) => new Blob([made], { type: "text/plain" }));
      // Whoever takes no promise may never look at it.
      blob.catch(() => undefined);
      try {
        await navigator.clipboard.write([new ClipboardItem({ "text/plain": blob })]);
        return true;
      } catch {
        // Not every WebView takes a promise.
      }
    }
    await navigator.clipboard.writeText(typeof text === "string" ? text : await text);
    return true;
  } catch {
    return false;
  }
}

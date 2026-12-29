// WebKit copies only right after a press, so what is not made yet goes to the
// clipboard as a promise. Nothing raw may get there instead.
import { afterEach, describe, expect, it, vi } from "vitest";
import { copyText } from "./clipboard";

class Item {
  constructor(public data: Record<string, Promise<Blob>>) {}
}
const write = vi.fn((_: Item[]) => Promise.resolve());
const writeText = vi.fn((_: string) => Promise.resolve());

function webView({ promises }: { promises: boolean }): void {
  if (promises) vi.stubGlobal("ClipboardItem", Item);
  vi.stubGlobal("navigator", { clipboard: promises ? { write, writeText } : { writeText } });
}

afterEach(() => {
  vi.unstubAllGlobals();
  write.mockReset();
  writeText.mockReset();
});

describe("a text that is there", () => {
  it("is copied in the press itself", async () => {
    webView({ promises: true });
    const copying = copyText("clean");
    expect(writeText).toHaveBeenCalledExactlyOnceWith("clean");
    expect(await copying).toBe(true);
    expect(write).not.toHaveBeenCalled();
  });

  it("says so when it could not be copied", async () => {
    webView({ promises: true });
    writeText.mockRejectedValueOnce(new Error("NotAllowedError"));
    expect(await copyText("clean")).toBe(false);
    vi.stubGlobal("navigator", {});
    expect(await copyText("clean")).toBe(false);
  });
});

describe("a text that is still made", () => {
  it("goes there in the press itself, as a promise", async () => {
    webView({ promises: true });
    let made: (text: string) => void = () => undefined;
    const copying = copyText(new Promise<string>((resolve) => (made = resolve)));
    // The press is over with the next await; nothing is made by then.
    expect(write).toHaveBeenCalledOnce();
    made("clean");
    expect(await copying).toBe(true);
    expect(await (await write.mock.calls[0]![0][0]!.data["text/plain"]!).text()).toBe("clean");
    expect(writeText).not.toHaveBeenCalled();
  });

  it("is waited for where promises are not taken", async () => {
    webView({ promises: false });
    expect(await copyText(Promise.resolve("clean"))).toBe(true);
    webView({ promises: true });
    write.mockRejectedValueOnce(new Error("DataError"));
    expect(await copyText(Promise.resolve("clean"))).toBe(true);
    expect(writeText.mock.calls).toEqual([["clean"], ["clean"]]);
  });

  it.each([true, false])("copies nothing when it could not be made (promises: %s)", async (promises) => {
    webView({ promises });
    write.mockImplementation(async ([item]) => void (await item!.data["text/plain"]));
    expect(await copyText(Promise.reject(new Error("no")))).toBe(false);
    expect(writeText).not.toHaveBeenCalled();
  });
});

it("is the only way to the clipboard", () => {
  const sources = import.meta.glob<string>("../**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
  const files = Object.entries(sources).filter(([name, text]) => !name.includes(".test.") && /navigator\.clipboard|execCommand/.test(text));
  expect(files.map(([name]) => name)).toEqual(["./clipboard.ts"]);
});

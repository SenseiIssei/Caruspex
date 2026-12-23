"""Pictures of the X-ray scene alone, from the development server.

For work on app/src/xray: one headless browser takes many pictures in one
run, without building the app and without a window on the screen.

    npm --prefix app run dev                      (or --url for another port)
    py tools/xray_bench.py golf --out target/xray-bench
    py tools/xray_bench.py --shots shots.json --out DIR

shots.json is a list of {"name": ..., "car": "Brand|Model|Generation", "az",
"el", "dist", "at", "theme", "only", "hide", "explode", "section", "zones"},
the fields of Shot in app/bench/xray.ts. Needs Playwright with its Chromium.
--gpu renders on the graphics card; the default is the software renderer, so
a game running next to it is left alone.
"""

from __future__ import annotations

import argparse
import atexit
import json
import os
import sys
import time

GOLF = "Volkswagen|Golf|VII"
SETS = {
    "golf": [
        {"name": "front", "car": GOLF, "az": 42, "el": 16},
        {"name": "rear", "car": GOLF, "az": 138, "el": 16},
        {"name": "side", "car": GOLF, "az": 90, "el": 3},
        {"name": "top", "car": GOLF, "az": 60, "el": 50},
        {"name": "nose", "car": GOLF, "az": 0, "el": 6},
        {"name": "light", "car": GOLF, "az": 42, "el": 16, "theme": "light"},
    ],
}


def one_at_a_time(path: str = "target/xray-bench.lock"):
    """Waits until no other run is drawing: one browser at a time is enough."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    while True:
        try:
            os.close(os.open(path, os.O_CREAT | os.O_EXCL))
            break
        except FileExistsError:
            try:
                if time.time() - os.path.getmtime(path) > 90:
                    os.remove(path)
            except FileNotFoundError:
                pass
            time.sleep(0.5)
    atexit.register(lambda: os.path.exists(path) and os.remove(path))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("set", nargs="?", default="golf", choices=sorted(SETS))
    parser.add_argument("--shots")
    parser.add_argument("--only", help="names of the set, separated by commas")
    parser.add_argument("--out", default="target/xray-bench")
    parser.add_argument("--url", default="http://localhost:5287")
    parser.add_argument("--size", default="1280x800")
    parser.add_argument("--page", default="xray", choices=["xray", "clay", "parts"], help="clay: the body panels alone, opaque; parts: single parts by their ids")
    parser.add_argument("--sheet", action="store_true", help="also one picture with all of them, two in a row")
    parser.add_argument("--car", help="another car for the whole set: Brand|Model|Generation")
    parser.add_argument("--gpu", action="store_true")
    parser.add_argument("--measure", type=int, default=0, help="milliseconds of drawing without a pause after the last picture")
    args = parser.parse_args()
    from playwright.sync_api import sync_playwright

    shots = json.load(open(args.shots, encoding="utf-8")) if args.shots else SETS[args.set]
    if args.only:
        shots = [s for s in shots if s["name"] in args.only.split(",")]
    if args.car:
        shots = [{**s, "car": args.car} for s in shots]
    os.makedirs(args.out, exist_ok=True)
    one_at_a_time()
    width, height = (int(n) for n in args.size.split("x"))
    flags = ["--ignore-gpu-blocklist", *(["--use-angle=d3d11"] if args.gpu else ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])]
    with sync_playwright() as p:
        browser = p.chromium.launch(args=flags)
        page = browser.new_page(viewport={"width": width, "height": height})
        page.on("console", lambda m: print("  console:", m.text[:400]) if m.type in ("error", "warning") else None)
        page.on("pageerror", lambda e: print("  page error:", str(e)[:600]))
        page.set_default_timeout(25000)
        # The dev server must not reload the page when a file is saved meanwhile.
        page.route_web_socket(lambda _url: True, lambda _ws: None)

        def load():
            page.goto(f"{args.url}/bench/{args.page}.html")
            page.wait_for_function("window.bench", timeout=25000)

        load()
        for shot in shots:
            t0 = time.time()
            for attempt in range(3):
                # A file saved meanwhile reloads the page: load it again.
                try:
                    info = page.evaluate("(s) => window.bench.show(s)", {k: v for k, v in shot.items() if k != "name"})
                    page.screenshot(path=os.path.join(args.out, f"{shot['name']}.png"))
                    break
                except Exception as e:  # noqa: BLE001 (Playwright's errors have no common base worth naming)
                    if attempt == 2:
                        raise
                    print("  again:", str(e).splitlines()[0][:160])
                    load()
            print(f"{shot['name']:14} {info} {time.time() - t0:.1f} s", flush=True)
        if args.measure:
            print("measure", page.evaluate("(ms) => window.bench.measure(ms)", args.measure))
        if args.sheet:
            from PIL import Image

            pictures = [Image.open(os.path.join(args.out, f"{s['name']}.png")).convert("RGB") for s in shots]
            sheet = Image.new("RGB", (width * 2, height * ((len(pictures) + 1) // 2)))
            for i, picture in enumerate(pictures):
                sheet.paste(picture, (width * (i % 2), height * (i // 2)))
            sheet.save(os.path.join(args.out, "sheet.png"))
        browser.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())

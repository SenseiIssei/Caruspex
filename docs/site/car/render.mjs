// Makes the pictures of the glass car on the start page of the website:
//
//   node docs/site/car/render.mjs
//
// One WebP with a clear ground per layer (wheels, body, drivetrain, cooling,
// energy, electrics, network) into docs/site/car/ and
// car.json with their size and the spots of the labels, drawn by the X-ray view of the
// app itself. Run it again after the car in app/src/xray changed. Needs
// npm --prefix app ci and Chrome or Edge (CHROME names another one); the
// browser stays hidden, has a profile of its own and is closed at the end.
//
// --turn, --up, --distance move the camera, --out DIR writes elsewhere,
// --modules DIR takes the packages of another checkout.
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, rmSync, writeFileSync, mkdirSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../../..");
const option = (name, value) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : value;
};
const modules = resolve(option("modules", join(root, "app", "node_modules")));
const out = resolve(option("out", here));
const view = { turn: Number(option("turn", 50)), up: Number(option("up", 11)), distance: Number(option("distance", 5.6)) };
const [width, height] = [2000, 1000];

const chrome = [
  process.env.CHROME,
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
].find((path) => path && existsSync(path));
if (!chrome) throw new Error("no Chrome or Edge found, name one in CHROME");

const work = mkdtempSync(join(tmpdir(), "caruspex-car-"));
let browser;
let close = () => browser.kill();
try {
  const vite = await import(pathToFileURL(createRequire(join(modules, "_.js")).resolve("vite")).href);
  await vite.build({
    configFile: false,
    root: here,
    logLevel: "error",
    define: { "process.env.NODE_ENV": '"production"' },
    resolve: { alias: [{ find: /^three(?=\/|$)/, replacement: join(modules, "three").replaceAll("\\", "/") }] },
    build: { outDir: work, emptyOutDir: false, copyPublicDir: false, lib: { entry: join(here, "render.ts"), formats: ["iife"], name: "car", fileName: () => "car.js" } },
  });
  writeFileSync(join(work, "car.html"), '<!doctype html><meta charset="utf-8"><body style="margin:0"><script src="car.js"></script>');

  browser = spawn(chrome, [
    "--headless=new", "--remote-debugging-port=0", `--user-data-dir=${join(work, "profile")}`, "--no-first-run",
    "--force-device-scale-factor=1", `--window-size=${width},${height}`, "--allow-file-access-from-files",
    pathToFileURL(join(work, "car.html")).href,
  ], { stdio: ["ignore", "ignore", "pipe"] });
  const port = await new Promise((done, failed) => {
    let text = "";
    browser.stderr.on("data", (part) => {
      text += part;
      const found = text.match(/ws:\/\/127\.0\.0\.1:(\d+)/);
      if (found) done(found[1]);
    });
    browser.on("exit", () => failed(new Error(`the browser ended:\n${text}`)));
  });
  const pages = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
  const socket = new WebSocket(pages.find((p) => p.type === "page").webSocketDebuggerUrl);
  await new Promise((done) => socket.addEventListener("open", done, { once: true }));
  const ask = (method, params) => new Promise((done) => {
    socket.addEventListener("message", (event) => done(JSON.parse(event.data)), { once: true });
    socket.send(JSON.stringify({ id: 1, method, params }));
  });
  close = () => ask("Browser.close");
  const evaluate = (expression) => ask("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
  // The page may still be loading (at most five seconds).
  for (let i = 0; i < 50 && (await evaluate("typeof carLayers")).result.result.value !== "function"; i++) await new Promise((done) => setTimeout(done, 100));
  const answer = await evaluate(`carLayers(${width}, ${height}, 0.6, ${JSON.stringify(view)})`);
  if (answer.result?.exceptionDetails) throw new Error(JSON.stringify(answer.result.exceptionDetails, null, 1));
  const { pictures, about } = answer.result.result.value;
  mkdirSync(out, { recursive: true });
  for (const [layer, url] of Object.entries(pictures)) {
    const file = join(out, `${layer}.webp`);
    writeFileSync(file, Buffer.from(url.split(",")[1], "base64"));
    console.log(`${layer}.webp ${Math.round(statSync(file).size / 1024)} KB`);
  }
  writeFileSync(join(out, "car.json"), JSON.stringify(about, null, 1) + "\n");
  console.log(`${about.width} x ${about.height}`);
} finally {
  if (browser && browser.exitCode === null) {
    browser.removeAllListeners("exit");
    const ended = new Promise((done) => browser.on("exit", done));
    close();
    await Promise.race([ended, new Promise((done) => setTimeout(done, 5000))]);
    // Now and then it does not follow: then it has to.
    if (browser.exitCode === null) browser.kill("SIGKILL");
  }
  try {
    rmSync(work, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
  } catch {
    console.error(`left behind: ${work}`);
  }
}
process.exit();

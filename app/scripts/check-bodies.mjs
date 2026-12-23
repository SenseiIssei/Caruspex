// Builds the X-ray body of every row of data/shapes and lists what goes
// wrong (app/bench/bodies.ts). Not part of the CI: it takes minutes.
//
//     node app/scripts/check-bodies.mjs [parts next to each other] [cell in metres, 0 without the mesh] ["Brand|Model"]
import { spawn } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "vite";

const app = dirname(dirname(fileURLToPath(import.meta.url)));
const out = join(app, "..", "target", "check-bodies");
await build({ root: app, configFile: false, logLevel: "warn", publicDir: false, ssr: { noExternal: true }, build: { ssr: "bench/bodies.ts", outDir: out, emptyOutDir: true, target: "node22" } });
const parts = Number(process.argv[2] ?? 2);
const codes = await Promise.all(
  Array.from({ length: parts }, (_, i) =>
    new Promise((done) => {
      spawn(process.execPath, [join(out, "bodies.js"), `${i}/${parts}`, process.argv[3] ?? "0.05", process.argv[4] ?? ""], { stdio: "inherit", windowsHide: true }).on("exit", done);
    }),
  ),
);
process.exit(codes.some((c) => c !== 0) ? 1 : 0);

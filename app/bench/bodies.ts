// Builds the body of every row of data/shapes and reports the ones that go
// wrong: a panel missing or outside the size of the car, a number that is
// none, or a row whose glass does not fit the car and was bent to fit, a wheel that
// comes through the wing. Run
// it with app/scripts/check-bodies.mjs, in parts next to each other.
import catalog from "../src/api/mock/data/catalog.json";
import { BodyType } from "../src/api/types";
import { bodyVariants } from "../src/xray/shape";
import { buildLayout } from "../src/xray/layout";
import { bodyInput } from "../src/xray/body/input";
import { buildBody, P } from "../src/xray/body/panels";
import { anatomyAt } from "./car";

const degrees = (rise: number, run: number) => (Math.atan2(rise, Math.max(1e-6, run)) * 180) / Math.PI;

export function check(part: number, parts: number, cell: number, only: string): { cars: number; bad: string[] } {
  const count = (catalog as unknown as { generations: unknown[] }).generations.length;
  const bad: string[] = [];
  let cars = 0;
  for (let i = part; i < count; i += parts) {
    const { anatomy, body } = anatomyAt(i, 0);
    if (body === BodyType.Motorcycle || body === BodyType.Truck) continue;
    const name = `${anatomy.brand}|${anatomy.model}|${anatomy.generation}`;
    if (only && !name.startsWith(only)) continue;
    if ((anatomy.shapes ?? []).length === 0) continue;
    for (const variant of bodyVariants(anatomy, body)) {
      const say = (text: string) => bad.push(`${name}${variant === body ? "" : `|${BodyType[variant]!.toLowerCase()}`}: ${text}`);
      cars++;
      try {
        const layout = buildLayout({ anatomy, body, variant, ecus: [], kline: false, turbo: true });
        const { hull, shape } = layout;
        const p = hull.profile;
        // What the glass became next to what the row asks for.
        const screen = degrees(hull.top(p.roofFront) - hull.belt, hull.xAt(p.cowl) - hull.xAt(p.roofFront));
        if (Math.abs(screen - shape.windscreen) > 5) say(`windscreen ${shape.windscreen} became ${screen.toFixed(0)}`);
        if (shape.style === "notchback" || shape.style === "fastback") {
          const rear = degrees(hull.top(p.roofRear) - hull.top(p.tail), hull.xAt(p.roofRear) - hull.xAt(p.tail));
          if (Math.abs(rear - shape.rearWindow) > 6) say(`rear window ${shape.rearWindow} became ${rear.toFixed(0)}`);
        }
        const cowl = layout.frontAxle - hull.xAt(p.cowl);
        if (Math.abs(cowl - shape.cowl) > 0.06) say(`cowl ${shape.cowl} became ${cowl.toFixed(2)}`);
        // Ends too round for the car push the wheels together.
        for (const [w, end] of [[layout.wheels[0]!, "front"], [layout.wheels[2]!, "rear"]] as const) {
          const track = 2 * Math.abs(w.center[2]);
          if (track < Math.max(0.9, (layout.size.trackMm / 1000) * 0.8)) say(`${end} track ${track.toFixed(2)} of ${(layout.size.trackMm / 1000).toFixed(2)}`);
        }
        // Cell 0: only the lines, without the slow mesh.
        if (cell === 0) continue;
        const found = new Set<number>();
        let far = 0;
        // The highest point of the wing above each front and rear wheel.
        const wheels = [layout.wheels[0]!, layout.wheels[2]!];
        const wing = [0, 0];
        for (const panel of buildBody(bodyInput(layout), cell).panels) {
          found.add(panel.label);
          const q = panel.position;
          for (let k = 0; k < q.length; k += 3) {
            const [x, y, z] = [q[k]!, q[k + 1]!, q[k + 2]!];
            const over = Math.max(hull.rear - x, x - hull.front, y - hull.height, z - hull.width / 2, 0.02 - y);
            // NaN counts as far outside.
            if (!(over <= far)) far = Number.isFinite(over) ? over : 99;
            wheels.forEach((w, n) => {
              if (Math.abs(x - w.center[0]) < 0.08 && Math.abs(Math.abs(z) - Math.abs(w.center[2])) < w.width / 2) wing[n] = Math.max(wing[n]!, y);
            });
          }
        }
        if (far > 0.045) say(`${Math.round(far * 1000)} mm outside its size`);
        wheels.forEach((w, n) => {
          const top = w.center[1] + w.radius;
          if (shape.style !== "pickup" && wing[n]! < top + 0.015) say(`${n ? "rear" : "front"} wheel ${Math.round((top - wing[n]!) * 1000)} mm above the body`);
        });
        const wanted: (keyof typeof P)[] = ["Bonnet", "DoorFront", "Screen", "HeadLamp", "BumperFront"];
        if (shape.style !== "roadster") wanted.push("Roof", "RearGlass", "SideGlass");
        if (shape.style !== "pickup") wanted.push("TailLamp");
        // A lamp that lies on the tailgate alone has the name of its inner half.
        if (found.has(P.TailLampInner)) found.add(P.TailLamp);
        const missing = wanted.filter((l) => !found.has(P[l]));
        if (missing.length > 0) say(`without ${missing.join(", ")}`);
      } catch (e) {
        say(String(e).slice(0, 160));
      }
    }
  }
  return { cars, bad };
}

const [part, parts] = (process.argv[2] ?? "0/1").split("/").map(Number) as [number, number];
const { cars, bad } = check(part, parts, Number(process.argv[3] ?? 0.05), process.argv[4] ?? "");
for (const line of bad) console.log(line);
console.log(`part ${part} of ${parts}: ${cars} bodies, ${bad.length} remarks`);
// The preview's backend sets timers of its own in a browser.
process.exit(0);

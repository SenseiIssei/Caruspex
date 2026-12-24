// Demo answers for writing on the demo car: the checks, the preview, the
// result and the way back, as worker/writes.rs sends them.
import type { CarWriteRecord, CarWrites, ServiceValue } from "../../types";
import { L } from "../core";
import { emit, link, log, wait, type PartialHandlers } from "../runtime";

const KEY = "demo-service-reminder";
const NEW: ServiceValue = { km: 15000, days: 365 };
let value: ServiceValue = { km: 1200, days: 21 };
let engineOff = false;
let records: CarWriteRecord[] = [];
let preview: CarWrites["preview"] = null;
let lastNumber = 0;

function send(message = "", checks: CarWrites["checks"] = []): void {
  emit("car_writes", { available: link.connected, engineOff, checks, preview, message, records, damaged: 0 });
}

async function look(target: ServiceValue, undoes: number | null): Promise<void> {
  preview = null;
  emit("busy", { active: true });
  await wait(700);
  emit("busy", { active: false });
  const checks: CarWrites["checks"] = [
    { kind: "car", ok: true, text: L("Demo-Auto", "Demo car") },
    { kind: "adapter", ok: true, text: L("Lehnt einen erfundenen Befehl ab, so wie es sein soll.", "Refuses a command that does not exist, as it should.") },
    { kind: "engine", ok: engineOff, text: engineOff ? "0 1/min" : "820 1/min" },
    { kind: "standing", ok: true, text: "0 km/h" },
    { kind: "battery", ok: true, text: engineOff ? "12.6 V" : "14.1 V" },
    { kind: "unit", ok: true, text: "CX9 000 001 S" },
    { kind: "link", ok: true, text: L("20 gleiche Antworten", "20 equal answers") },
  ];
  if (!engineOff) {
    send(L("Nichts geschrieben: Nicht alle Prüfungen sind bestanden.", "Nothing written: not every check was passed."), checks);
    return;
  }
  preview = { number: ++lastNumber, operation: KEY, before: value, target, undoes, seconds: 30 };
  send("", checks);
}

export const writeHandlers: PartialHandlers = {
  write_state: () => {
    preview = null;
    send();
  },
  write_demo_engine: ({ off }) => {
    engineOff = off;
    preview = null;
    send();
  },
  write_prepare: () => void look(NEW, null),
  write_undo: ({ record }) => {
    const old = records.find((r) => r.id === record);
    if (old) void look(old.before, record);
  },
  write_confirm: ({ preview: number }) => {
    const p = preview;
    preview = null;
    if (!p || p.number !== number) {
      send(L("Nichts geschrieben: Diese Vorschau gilt nicht mehr. Bitte neu prüfen.", "Nothing written: this preview is no longer valid. Please check again."));
      return;
    }
    value = p.target;
    records = records.map((r) => (r.id === p.undoes ? { ...r, state: "put-back" } : r));
    const id = Math.max(Math.floor(Date.now() / 1000), (records[0]?.id ?? 0) + 1);
    records = [{ id, operation: KEY, before: p.before, target: p.target, after: p.target, newFaults: [], state: "done", undoes: p.undoes }, ...records];
    const message = L("Geschrieben und zurückgelesen: Im Steuergerät steht der neue Wert.", "Written and read back: the control unit holds the new value.");
    log(message);
    send(message);
  },
};

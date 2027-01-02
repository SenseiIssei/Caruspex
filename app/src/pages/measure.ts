// Small helpers shared by the measure pages (live values, statistics).
import { call, type FileFilter } from "../api";
import { toast } from "../components/Toast";
import { translator } from "../i18n";
import type { Readings } from "../lib/lookBack";
import { NO_NUMBER } from "../lib/ownText";

const tr = translator("caruspex::LivePage");

// A text in the CSV, quoted so that separators and quotes in it do not break the file.
const csvText = (text: string) => '"' + text.replace(/"/g, '""') + '"';

// Readings as the CSV of the live values page, one line each.
export async function saveReadings(readings: Readings): Promise<void> {
  if (readings.length === 0) return;
  const lines = [tr("Sekunde;PID;Messwert;Wert;Einheit")];
  for (let i = 0; i < readings.length; i++) {
    const s = readings.at(i);
    const pid = `0x${s.pid.toString(16).padStart(2, "0")}`.toUpperCase();
    lines.push(`${s.seconds.toFixed(2)};${pid};${s.name};${s.text !== undefined ? csvText(s.text) : Number.isNaN(s.value) ? NO_NUMBER : s.value.toFixed(3)};${s.unit}`);
  }
  try {
    await call("save_text_file", {
      title: tr("Aufzeichnung speichern"),
      suggestedName: tr("messung_%1.csv", stamp()),
      filters: qtFilters(tr("CSV (*.csv)")),
      content: `${lines.join("\n")}\n`,
    });
  } catch {
    toast(`${tr("Fehler")}: ${tr("Datei lässt sich nicht schreiben.")}`, "error", 6000);
  }
}

// "Torque-CSV (*.csv);;Alle Dateien (*)" as dialog filters.
export function qtFilters(text: string): FileFilter[] {
  return text.split(";;").map((part) => {
    const m = part.match(/^(.*?)\s*\(([^)]*)\)\s*$/);
    const name = m ? m[1]!.trim() || part : part;
    const patterns = m ? m[2]!.split(/\s+/).filter(Boolean) : ["*"];
    return { name, extensions: patterns.map((p) => p.replace(/^\*\.?/, "") || "*") };
  });
}

// QDateTime::toString("yyyy-MM-dd_HH-mm")
export function stamp(date = new Date()): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${date.getFullYear()}-${p(date.getMonth() + 1)}-${p(date.getDate())}_${p(date.getHours())}-${p(date.getMinutes())}`;
}


// The service dates of a car as a calendar file (iCalendar, RFC 5545). Every
// calendar app reads it, and it needs no account and no permission.
import { localeDate, translator } from "../i18n";
import type { GarageCar } from "../api";
import { isoDate, serviceStatus } from "../state/garage";
import { distance } from "./units";

const tr = translator("caruspex::GaragePage");

const plain = (text: string) => text.replace(/\\/g, "\\\\").replace(/([;,])/g, "\\$1").replace(/\r\n|\r|\n/g, "\\n");

// At most 75 bytes a line, and never through the middle of a character.
function folded(line: string): string {
  let out = "";
  let bytes = 0;
  for (const char of line) {
    const code = char.codePointAt(0)!;
    const size = code < 0x80 ? 1 : code < 0x800 ? 2 : code < 0x10000 ? 3 : 4;
    if (bytes + size > 75) {
      out += "\r\n ";
      bytes = 1;
    }
    out += char;
    bytes += size;
  }
  return out;
}

const compact = (date: Date) => isoDate(date).replace(/-/g, "");

// Only services with a date: nobody knows on which day a car reaches a
// mileage. What is overdue lands on today. The VIN stays out, because
// calendars are often shared and kept on servers.
export function serviceCalendar(car: GarageCar, name: string, now = new Date()): { dates: number; text: string } {
  const stamp = now.toISOString().replace(/[-:]|\.\d+/g, "");
  const lines = ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//Caruspex//Service//EN", "CALSCALE:GREGORIAN"];
  let dates = 0;
  for (const { service, state, daysLeft } of serviceStatus(car, -1, now)) {
    if (state === "unknown") continue;
    dates++;
    const day = (offset: number) => new Date(now.getFullYear(), now.getMonth(), now.getDate() + offset);
    const start = Math.max(0, daysLeft);
    const notes = [tr("Fällig am %1", localeDate(day(daysLeft), { dateStyle: "long" }))];
    if (service.intervalKm > 0 && service.lastKm >= 0) notes.push(tr("Oder früher, bei Kilometerstand %1", distance(service.lastKm + service.intervalKm)));
    if (service.note) notes.push(service.note);
    const title = plain(name ? `${service.title}: ${name}` : service.title);
    lines.push(
      "BEGIN:VEVENT",
      // The same service keeps its id, so a calendar can move the old entry.
      `UID:${service.id}@caruspex`,
      `DTSTAMP:${stamp}`,
      `DTSTART;VALUE=DATE:${compact(day(start))}`,
      `DTEND;VALUE=DATE:${compact(day(start + 1))}`,
      `SUMMARY:${title}`,
      `DESCRIPTION:${plain(notes.join("\n"))}`,
      "TRANSP:TRANSPARENT",
      // Two weeks before, at nine in the morning: time for an appointment.
      "BEGIN:VALARM",
      "ACTION:DISPLAY",
      `DESCRIPTION:${title}`,
      "TRIGGER:-P13DT15H",
      "END:VALARM",
      "END:VEVENT",
    );
  }
  lines.push("END:VCALENDAR");
  return { dates, text: `${lines.map(folded).join("\r\n")}\r\n` };
}

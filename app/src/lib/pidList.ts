// The mode 01 values a car offers as a CSV list: to compare two cars, or to
// send along with a question. Without VIN, so it can be shared as it is.
import type { PidInfo } from "../api";

const cell = (text: string) => (/[;"\r\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text);

// One line per value; a PID can carry several. A PID the table does not know
// keeps its line with the word for it.
export function pidListCsv(header: string, supported: Iterable<number>, table: readonly PidInfo[], unknown: string): string {
  const byPid = new Map<number, PidInfo[]>();
  for (const info of table) byPid.set(info.pid, [...(byPid.get(info.pid) ?? []), info]);
  const lines = [header];
  for (const pid of [...supported].sort((a, b) => a - b)) {
    const number = `0x${pid.toString(16).toUpperCase().padStart(2, "0")}`;
    const values = byPid.get(pid);
    if (!values) lines.push(`${number};;${cell(unknown)};`);
    for (const v of values ?? []) lines.push([number, v.categoryName, v.name, v.unit].map(cell).join(";"));
  }
  return `${lines.join("\n")}\n`;
}

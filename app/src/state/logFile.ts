// The log file of the settings. Ticking the box alone used to write nothing
// and say nothing as long as no file was chosen, so the box now asks for one
// and counts as ticked only when there is a file to write to.
import type { AppSettings } from "../api";

type LogFile = Pick<AppSettings, "logToFile" | "logPath">;

export const writesLogFile = (values: LogFile): boolean => values.logToFile && values.logPath.trim() !== "";

// What a click on the box changes, null for nothing. `pick` asks for a file
// and gives null when it was cancelled; a phone gives its own folder at once.
export async function tickLogFile(on: boolean, values: LogFile, pick: () => Promise<string | null>): Promise<LogFile | null> {
  if (!on || values.logPath.trim() !== "") return { logToFile: on, logPath: values.logPath };
  const path = await pick();
  return path ? { logToFile: true, logPath: path } : null;
}

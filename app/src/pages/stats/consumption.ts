// The fuel use the statistics page shows. The figures come from the trip
// computer of the backend (Statistics in app/src-tauri/src/measure.rs).
import type { StatsSummary } from "../../api";
import { consumptionText, quantity } from "../../lib/units";

export function consumptionOf(totals: StatsSummary | null): string {
  if (!totals || totals.fuelLitres <= 0) return "--";
  if (totals.averageLitresPer100Km > 0) return consumptionText(totals.averageLitresPer100Km);
  // When stationary there is no distance, so the flow rate is what matters.
  return totals.litresPerHour > 0 ? quantity(totals.litresPerHour, "l/h", 2) : "--";
}

// Apply, restore and delete a calibration curve: the interface saves the
// garage, and a table edited by hand is replaced only when the user agrees.
import { call, type CalibrationTableApproval, type CalibrationTableChange } from "../../api";
import { confirm } from "../../components/Modal";
import { translator } from "../../i18n";
import { cancelText } from "./shared";
import { CalibrationTableChanged, calibrationCar, saveCalibrationTable } from "../../state/garage";

const tr = translator("caruspex::CalibrationTab");

export type CalibrationTableAction = "apply" | "restore" | "delete";

// One change of tables at a time, also across cards.
let queue: Promise<unknown> = Promise.resolve();

async function run(action: CalibrationTableAction, carId: string, curveName: string): Promise<boolean> {
  const prepare = async (approved: CalibrationTableApproval | null): Promise<CalibrationTableChange> => {
    const car = calibrationCar(carId);
    if (action === "delete") {
      return call("calibration_delete_curve", { carId, ...(car ? { car } : {}), curveName, approved });
    }
    if (!car) throw new CalibrationTableChanged();
    return action === "apply"
      ? call("calibration_apply_proposal", { carId, car, curveName, approved })
      : call("calibration_rollback_table", { carId, car, curveName, approved });
  };
  try {
    let change = await prepare(null);
    if (change.conflict) {
      const ok = await confirm({
        title: tr("Von Hand geänderte Tabelle ersetzen?"),
        text: tr(
          'Die Tabelle "%1" wurde von Hand geändert, nachdem diese Kurve verwendet wurde. Wenn du fortfährst, wird sie ersetzt. Deine geänderte Tabelle bleibt unter einem eigenen Namen in der Garage erhalten.',
          curveName,
        ),
        confirm: tr("Ersetzen und Kopie behalten"),
        cancel: cancelText(),
        danger: true,
      });
      if (!ok) return false;
      change = await prepare({ table: change.before ?? null });
      if (change.conflict) throw new CalibrationTableChanged();
    }
    if (!change.id) return true;
    await saveCalibrationTable(carId, curveName, change, { carId, curveName, id: change.id });
    return true;
  } catch (error) {
    if (error instanceof CalibrationTableChanged) {
      throw new Error(tr('Die Tabelle "%1" wurde inzwischen geändert. Es wurde nichts ersetzt. Versuche es erneut.', curveName));
    }
    throw error;
  }
}

/** False when the user kept the table edited by hand. */
export function changeCalibrationTable(
  action: CalibrationTableAction,
  carId: string,
  curveName: string,
): Promise<boolean> {
  const next = queue.then(() => run(action, carId, curveName));
  queue = next.catch(() => undefined);
  return next;
}

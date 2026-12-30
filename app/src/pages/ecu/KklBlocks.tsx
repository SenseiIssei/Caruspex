// The measuring blocks of one control unit over the KKL cable of the
// connection, e.g. the ESP sensors of the brake electronics. Reads only. The
// cable goes to that unit meanwhile and back to the engine afterwards.
import { useEffect, useRef, useState } from "react";
import { call, type LiveRow, type UdsEcuRow } from "../../api";
import { Button, NumberInput } from "../../components/ui";
import { localeNumber, translator } from "../../i18n";
import { useBackendEvent, usePageActive } from "../../lib/hooks";
import { kkl } from "../../state/kLine";
import { useSession } from "../../state/session";
import { KklMessage } from "../WorkshopShared";

const tr = translator("caruspex::ThrottlePage");
const tu = translator("caruspex::Usability");

export default function KklBlocks({ unit, disabled }: { unit: UdsEcuRow; disabled: boolean }) {
  const device = useSession((s) => s.route?.device ?? "");
  const active = usePageActive();
  const [group, setGroup] = useState(1);
  const [running, setRunning] = useState(false);
  const [error, setError] = useState("");
  const [values, setValues] = useState<LiveRow[]>([]);
  // This card opened the unit: the workshop pages use the same events.
  const mine = useRef(false);

  const stop = () => {
    if (!mine.current) return;
    mine.current = false;
    setRunning(false);
    void call("close_kkl");
  };
  const start = () => {
    mine.current = true;
    setRunning(true);
    setError("");
    setValues([]);
    void call("open_kkl", { device, ecuAddress: unit.request });
  };

  useBackendEvent("kkl_connected", ({ connected }) => {
    // The worker closes what was open before it opens the unit.
    if (mine.current && connected) void call("watch_measuring_group", { group });
  });
  useBackendEvent("kkl_message", ({ message, isError }) => {
    if (!mine.current || !isError) return;
    setError(message);
    // The unit may have answered but not know this block.
    stop();
  });
  useBackendEvent("basic_setting_values", ({ values: rows }) => {
    if (mine.current) setValues(rows);
  });

  // The engine values of the other pages wait for the cable.
  useEffect(() => {
    if (!active || disabled) stop();
  }, [active, disabled]);
  useEffect(() => stop, []);

  return (
    <div className="col">
      <div className="ws-bar">
        <span className="ws-caption">{tu("Messwertblock")}</span>
        <NumberInput label={tu("Messwertblock")} value={group} min={1} max={255} disabled={running} onChange={(v) => setGroup(Math.min(255, Math.max(1, Math.round(v))))} />
        <Button icon={running ? "stop" : "search"} disabled={disabled} onClick={running ? stop : start}>
          {running ? tr("Anhalten") : tr("Ansehen")}
        </Button>
      </div>
      <div className="hint wrap">{kkl("Liest nur. Solange dieser Block läuft, pausieren die Werte des Motors.")}</div>
      <KklMessage text={error} error />
      {values.length > 0 ? (
        <div className="table-wrap">
          <table className="table ws-values">
            <thead>
              <tr>
                <th>{tr("Feld")}</th>
                <th className="value">{tr("Wert")}</th>
                <th>{tr("Einheit")}</th>
              </tr>
            </thead>
            <tbody>
              {values.map((v) => (
                <tr key={v.pid}>
                  <td>{v.name}</td>
                  <td className="value ltr">{localeNumber(v.value, 2)}</td>
                  <td className="ltr">{v.unit}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : null}
    </div>
  );
}

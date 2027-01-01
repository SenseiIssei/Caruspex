// Over a KKL cable: the measuring block of the engine unit a value was read
// from, under its name. Nothing over any other connection.
import { kkl } from "../state/kLine";
import { useSession } from "../state/session";
import "./KklSource.css";

export function KklSource({ pid }: { pid: number | undefined }) {
  const source = useSession((s) => (pid === undefined ? undefined : s.kklSources[pid]));
  if (!source) return null;
  const block = String(source.block).padStart(3, "0");
  const text = source.standard ? kkl("aus Messwertblock %1", block) : kkl("aus Messwertblock %1, nicht der OBD-Wert", block);
  return (
    <div className={source.standard ? "kkl-source" : "kkl-source whole"} title={text}>
      {text}
    </div>
  );
}

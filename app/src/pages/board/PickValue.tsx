// The list to pick a value for the board from.
import { useMemo, useState } from "react";
import { createPortal } from "react-dom";
import { Modal } from "../../components/Modal";
import { TextInput } from "../../components/ui";
import { t, translator } from "../../i18n";
import { shownUnit } from "../../lib/units";
import type { BoardValue } from "./values";

const tr = translator("caruspex::BoardPage");
// The packs of some cars have hundreds of values; past these the search is
// quicker than scrolling.
const SHOWN = 150;

export function PickValue({
  values,
  has,
  onPick,
  onClose,
}: {
  values: Map<string, BoardValue>;
  // Whether the car answers this value.
  has: (value: BoardValue) => boolean;
  onPick: (value: BoardValue) => void;
  onClose: () => void;
}) {
  const [search, setSearch] = useState("");
  const needle = search.trim().toLowerCase();
  const { groups, more } = useMemo(() => {
    const hits = [...values.values()].filter((v) => !needle || v.name.toLowerCase().includes(needle) || v.group.toLowerCase().includes(needle));
    const usable = hits.filter(has);
    const list = usable.slice(0, SHOWN);
    const groups = new Map<string, BoardValue[]>();
    for (const v of list) groups.set(v.group, [...(groups.get(v.group) ?? []), v]);
    return { groups: [...groups], more: usable.length - list.length };
  }, [values, needle, has]);
  const placeholder = t("caruspex::LivePage", "Messwert suchen, z.B. Öl oder Lambda");
  // Outside the page: its slot is transformed, which would move the dialog.
  return createPortal(
    <Modal title={tr("Wert hinzufügen")} icon="activity" onClose={onClose}>
      <TextInput className="board-search" type="search" value={search} onChange={setSearch} placeholder={placeholder} aria-label={placeholder} />
      <div className="board-pick">
        {groups.map(([group, list]) => (
          <section key={group}>
            <h3>{group}</h3>
            {list[0]!.note ? <p className="hint">{list[0]!.note}</p> : null}
            {list.map((v) => (
              <button key={v.ref} type="button" onClick={() => onPick(v)}>
                <span>{v.name}</span>
                <span className="muted ltr">{shownUnit(v.unit, v.name)}</span>
              </button>
            ))}
          </section>
        ))}
        {groups.length === 0 ? <p className="hint">{tr("Kein Wert gefunden")}</p> : null}
        {more > 0 ? <p className="hint">{tr("%1 weitere, bitte suchen", more)}</p> : null}
      </div>
    </Modal>,
    document.body,
  );
}

import { useEffect, useState } from "react";
import { Button, Select, TextInput } from "../../components/ui";
import { language, translator } from "../../i18n";
import { call } from "../../api";
import { copyText } from "../../lib/clipboard";
import { demoPackChoice } from "./demoPackChoice";

const tr = translator("caruspex::ConnectPage");

export default function DemoPackPicker() {
  const [packs, setPacks] = useState<{ id: string; name: string; protocol: string }[]>([]);
  const [pack, setPack] = useState(demoPackChoice.pack);
  const [seed, setSeed] = useState(demoPackChoice.seed);
  const [resolved, setResolved] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    call("list_demo_packs", { language: language() }).then(setPacks, (reason: unknown) => setError(String(reason)));
    call("demo_resolved_seed").then(setResolved, (reason: unknown) => setError(String(reason)));
  }, []);
  return (
    <div className="connect-line">
      <Select
        aria-label={tr("Fahrzeug")}
        value={pack}
        options={[
          { value: "", label: tr("Demo-Auto (eingebaut)") },
          ...packs.map((item) => ({ value: item.id, label: item.name })),
        ]}
        onChange={(value) => {
          setPack(value);
          demoPackChoice.pack = value;
        }}
      />
      {pack !== "" ? (
        <label className="connect-line">
          <span>{tr("Startwert")}</span>
          <TextInput
            className="connect-field ltr"
            aria-label={tr("Startwert")}
            placeholder={tr("Startwert")}
            value={seed}
            onChange={(value) => {
              setSeed(value);
              demoPackChoice.seed = value.trim();
            }}
          />
        </label>
      ) : null}
      {pack !== "" && resolved ? (
        <Button
          onClick={() => {
            void copyText(resolved);
          }}
        >
          {tr("Startwert")} {resolved}
        </Button>
      ) : null}
      {error ? <span className="hint">{error}</span> : null}
    </div>
  );
}

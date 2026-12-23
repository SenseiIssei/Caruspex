// The catalog knows of no diagnostic socket for the chosen car: says so right
// above the button, instead of letting someone look for an adapter that fits
// nowhere.
import { useEffect, useRef } from "react";
import { Note } from "../../components/ui";
import { translator } from "../../i18n";
import type { SocketGap } from "./shared";

const tr = translator("caruspex::ConnectPage");

export const noSocketTitle = (gap: SocketGap) =>
  gap === "none" ? tr("Dieses Auto hat keine Diagnosebuchse") : tr("Für dieses Auto ist keine Diagnosebuchse bekannt");
const noSocketText = (gap: SocketGap) =>
  gap === "none"
    ? tr("Caruspex kann es deshalb nicht auslesen. Ist es ein anderes Auto, wähle es oben neu.")
    : tr("Vielleicht lässt es sich nicht auslesen. Findest du eine Buchse, in die dein Adapter passt, versuch es.");

export function NoSocketNote({ gap, phone }: { gap: SocketGap; phone: boolean }) {
  // The card is longer than the screen of a phone.
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (phone) box.current?.scrollIntoView({ block: "nearest" });
  }, [phone]);
  return (
    <div className="connect-no-socket fade-in" role="status" ref={box}>
      <Note icon="info" title={noSocketTitle(gap)}>
        {noSocketText(gap)}
      </Note>
    </div>
  );
}

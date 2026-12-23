// The chosen car has no diagnostic socket (catalog): says so right above the
// button, instead of letting someone look for an adapter that fits nowhere.
import { useEffect, useRef } from "react";
import { Note } from "../../components/ui";
import { translator } from "../../i18n";

const tr = translator("caruspex::ConnectPage");

export const noSocketTitle = () => tr("Dieses Auto hat keine Diagnosebuchse");
export const noSocketText = () => tr("Caruspex kann es deshalb nicht auslesen. Ist es ein anderes Auto, wähle es oben neu.");

export function NoSocketNote({ phone }: { phone: boolean }) {
  // The card is longer than the screen of a phone.
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (phone) box.current?.scrollIntoView({ block: "nearest" });
  }, [phone]);
  return (
    <div className="connect-no-socket fade-in" role="status" ref={box}>
      <Note icon="info" title={noSocketTitle()}>
        {noSocketText()}
      </Note>
    </div>
  );
}

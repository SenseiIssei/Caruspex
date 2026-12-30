// The buttons "GitHub" and "mail" of every window with a report: opens the
// issue or the mail and says what is left to do. A computer or phone without
// a mail program says so in its own words, or nothing at all, so the user
// always hears where the text can go by hand.
import { toast } from "../components/Toast";
import { translator } from "../i18n";
import { copyText } from "../lib/clipboard";
import { carryLetter, MAIL, type Write } from "../lib/issue";

const tr = translator("caruspex::Problem");

// Whether the way opened, as far as the system tells.
export async function sendReport(to: "github" | "mail", write: Write, text: string): Promise<boolean> {
  const byHand = () => tr("Ging kein Mailprogramm auf? Dann kopier den Text und schick ihn an %1.", MAIL);
  try {
    const how = await carryLetter(to, write, text);
    if (how === "not copied") toast(tr("Das Kopieren ging nicht. Bitte drück hier auf „Text kopieren“ und füge den Bericht dort ein."), "warning", 12000);
    else if (how === "copied") toast(to === "github" ? tr("Der ganze Bericht ist kopiert. Bitte füge ihn auf GitHub ein.") : tr("Der ganze Bericht ist kopiert. Bitte füge ihn in die Mail ein."), "info", 12000);
    if (to === "mail") toast(byHand(), "info", 12000);
    return true;
  } catch (e) {
    if (to === "github") toast(String(e), "warning");
    else if (await copyText(text)) toast(tr("Es ließ sich kein Mailprogramm öffnen. Der Bericht ist kopiert, schick ihn bitte an %1.", MAIL), "warning", 12000);
    else toast(byHand(), "warning", 12000);
    return false;
  }
}

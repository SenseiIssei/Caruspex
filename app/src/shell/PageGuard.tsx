// Around every page: all of them stay mounted, so one with an error took the
// whole window with it, and with it the button to report that.
import { Component, type ReactNode } from "react";
import { Button, Note } from "../components/ui";
import { translator } from "../i18n";
import { describeError } from "../state/uiErrors";
import { ReportButton } from "./ProblemHost";

const tr = translator("caruspex::Problem");

export class PageGuard extends Component<{ children: ReactNode }, { error: string }> {
  override state = { error: "" };

  static getDerivedStateFromError(error: unknown) {
    return { error: describeError(error) || "?" };
  }

  override render() {
    const { error } = this.state;
    if (!error) return this.props.children;
    return (
      <div className="page page-inner">
        <Note tone="var(--warn)" icon="alert" title={tr("Diese Seite hat einen Fehler")}>
          <p>{tr("Alles andere geht weiter, auch die Verbindung zum Auto.")}</p>
          <div className="row">
            <Button small onClick={() => this.setState({ error: "" })}>
              {tr("Seite neu laden")}
            </Button>
            <ReportButton kind="page" error={error} />
          </div>
        </Note>
      </div>
    );
  }
}

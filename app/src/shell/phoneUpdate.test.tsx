// A phone does not install an update itself: TestFlight or Android does, and
// the window says what comes next.
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

const on = vi.hoisted(() => ({ ios: false, mobile: false, connected: false }));
vi.mock("../lib/platform", async (original) => ({
  ...(await original<object>()),
  get isIos() {
    return on.ios;
  },
  get isMobileApp() {
    return on.mobile;
  },
}));
// Text rendering has no store of the session.
vi.mock("../state/session", () => ({
  appendLog: () => undefined,
  useSession: (pick: (s: object) => unknown) => pick({ connected: on.connected }),
}));
// The window itself goes into a portal, which text rendering has none of.
vi.mock("../components/Modal", () => ({
  Modal: ({ children, footer }: { children: React.ReactNode; footer: React.ReactNode }) => (
    <div>
      {children}
      {footer}
    </div>
  ),
}));

import { UpdateDialog } from "./UpdateDialog";

const shown = (canInstall = false) =>
  renderToStaticMarkup(
    <UpdateDialog
      update={{ version: "9.9.9", url: "https://testflight.apple.com/join/x", notes: "", date: "", canInstall }}
      autoStart={false}
      onClose={() => undefined}
    />,
  );

beforeEach(() => Object.assign(on, { ios: false, mobile: false, connected: false }));

it("sends an iPhone to TestFlight", () => {
  Object.assign(on, { ios: true, mobile: true });
  expect(shown()).toContain("TestFlight");
  expect(shown()).toContain("Jetzt aktualisieren");
});

it("tells Android to open the loaded file", () => {
  on.mobile = true;
  expect(shown()).toContain("Der Browser lädt die neue Version.");
  expect(shown()).toContain("Jetzt aktualisieren");
});

it("lets Android ask, and not while a car is connected", () => {
  on.mobile = true;
  expect(shown(true)).toContain("Dann fragt Android");
  expect(shown(true)).not.toContain("disabled");
  on.connected = true;
  expect(shown(true)).toContain("Bitte zuerst die Verbindung zum Auto trennen.");
  expect(shown(true)).toContain("disabled");
});

it("keeps the download page for a .deb", () => {
  expect(shown()).toContain("Zur Downloadseite");
  expect(shown()).not.toContain("TestFlight");
});

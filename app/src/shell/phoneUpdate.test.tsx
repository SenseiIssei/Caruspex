// A phone does not install an update itself: the button leads to TestFlight or
// to the APK, and the window says what comes next.
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

const on = vi.hoisted(() => ({ ios: false, mobile: false }));
vi.mock("../lib/platform", async (original) => ({
  ...(await original<object>()),
  get isIos() {
    return on.ios;
  },
  get isMobileApp() {
    return on.mobile;
  },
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

const shown = () =>
  renderToStaticMarkup(
    <UpdateDialog
      update={{ version: "9.9.9", url: "https://testflight.apple.com/join/x", notes: "", date: "", canInstall: false }}
      autoStart={false}
      onClose={() => undefined}
    />,
  );

beforeEach(() => Object.assign(on, { ios: false, mobile: false }));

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

it("keeps the download page for a .deb", () => {
  expect(shown()).toContain("Zur Downloadseite");
  expect(shown()).not.toContain("TestFlight");
});

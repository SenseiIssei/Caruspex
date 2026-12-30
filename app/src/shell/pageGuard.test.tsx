// A page with an error leaves the window standing, and can be reported.
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import app from "./App.tsx?raw";
import { PageGuard } from "./PageGuard";

describe("a page with an error", () => {
  it("shows itself while nothing is wrong", () => {
    expect(renderToStaticMarkup(<PageGuard>all well</PageGuard>)).toBe("all well");
  });

  it("says so, offers the report and comes back", () => {
    const guard = new PageGuard({ children: "all well" });
    guard.state = PageGuard.getDerivedStateFromError(new TypeError("x is null"));
    const shown = renderToStaticMarkup(guard.render());
    expect(shown).toContain("Diese Seite hat einen Fehler");
    expect(shown).toContain("Problem melden");
    expect(shown).not.toContain("all well");
    guard.setState = vi.fn((next) => void (guard.state = next as typeof guard.state)) as never;
    guard.setState({ error: "" });
    expect(guard.render()).toBe("all well");
  });

  it("is around every page", () => {
    expect(app).toMatch(/<PageGuard>\s*<Suspense fallback=\{null\}>\s*<Component \/>/);
  });
});

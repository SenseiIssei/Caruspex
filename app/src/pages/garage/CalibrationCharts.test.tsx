import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { CalibrationCharts } from "./CalibrationCharts";

describe("CalibrationCharts", () => {
  it("renders curve, -35%..+10% deviation axis, and optional reference curve overlay", () => {
    const html = renderToStaticMarkup(
      <CalibrationCharts
        activeTable={[[0, 0], [100, 100]]}
        proposal={{
          methodUsed: "integrated_rate",
          table: [[0, 0], [50, 30], [95, 95], [100, 100]],
          curvePoints: [
            { x: 0, y: 0, sdY: 0, visited: true },
            { x: 50, y: 30, sdY: 1, visited: true },
            { x: 95, y: 95, sdY: 0.5, visited: true },
            { x: 100, y: 100, sdY: 0, visited: false },
          ],
          reliability: {
            score: 82,
            coverageFactor: 0.9,
            precisionFactor: 0.9,
            repeatFactor: 0.95,
            visitedFraction: 0.92,
            bottomGap: 0.01,
            topGap: 0.01,
            largestInteriorGap: 0.02,
            uncertainty: 0.03,
            repeatedFraction: 0.85,
            fillChains: 4,
          },
          visited: [[5, 94]],
          trustedRange: [0, 95],
          sameUnit: true,
          warnings: [],
          observationCount: 20,
        }}
        referenceCurve={[[0, 0], [50, 25], [95, 95], [100, 100]]}
        xUnit="%"
        yUnit="%"
      />,
    );
    expect(html).toContain("+10%");
    expect(html).toContain("-35%");
    expect(html).toContain("#2563eb");
    expect(html).toContain("82/100");
  });
});

# Support period and end of support

Status: 25 December 2026, Caruspex 0.33.

## What users can expect today

- **Only the newest release gets fixes.** A security fix is published as a new release, which the built-in
  updater offers to every installation of Windows, Linux (AppImage) and macOS. The .deb package and the Android app
  open the releases page, the iPhone app is updated by Apple. Older versions do not get separate
  fixes; updating to the newest release is free and needs nothing else on the computer.
- **No support promise.** Caruspex is a free, non-commercial project maintained in spare time, on a best effort
  basis. There is no contract, no guaranteed support period and no guaranteed response time. Vulnerabilities are
  handled as described in [SECURITY.md](../../SECURITY.md), as spare time allows, for as long as the project is
  maintained.
- **End of maintenance.** If the project stops being maintained, the repository will be archived and say so; the
  releases, the SBOMs and the advisories stay available on GitHub.
- **Old releases** remain downloadable on the releases page for reference. They are unsupported: they may contain
  known vulnerabilities (CRA Article 13(11) asks to say exactly this when old versions stay available).

## What the CRA would require

Caruspex is outside the scope of the CRA ([scope.md](scope.md)). If it were placed on the market, the manufacturer
would have to:

- set the support period to the time the product is expected to be in use, at least five years unless it is used
  for a shorter time (Article 13(8)); for a diagnostics program for cars that are kept for many years, five years
  is the minimum that would be defensible;
- state the end of the support period, at least month and year, clearly at the time of download, and show a
  notice in the app when it is reached where technically feasible (Article 13(19));
- keep each security update available for at least 10 years after it was issued or for the rest of the support
  period, whichever is longer (Article 13(9));
- may handle vulnerabilities only in the newest version if users of older versions can update to it free of
  charge and without new hardware or software costs (Article 13(10)), which matches the practice above.

## Information used for this statement (Annex VII point 4)

- Cars and adapters are kept for many years; the program is expected to be used as long as people own OBD-II
  cars.
- The program depends on the operating systems' web views (WebView2, WebKitGTK, WKWebView) and on tauri; their
  support ends would limit how long a release can be supported.
- The project has no income and one maintainer, so it does not promise a period it cannot guarantee.

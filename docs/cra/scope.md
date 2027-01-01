# Cyber Resilience Act: scope assessment

Status: 31 December 2026, Caruspex 0.41. This is the project's own reading of the law, not legal advice. Sources, read on
23 December 2026:

- Regulation (EU) 2024/2847 (Cyber Resilience Act, "CRA"), OJ L, 20.11.2024,
  [ELI](http://data.europa.eu/eli/reg/2024/2847/oj). Article and recital numbers below refer to it. The one
  amendment so far (Regulation (EU) 2025/327, Articles 13(4), 31(3) and 32(5a), from 26 March 2027) concerns
  electronic health record systems.
- Commission guidance on the application of the CRA, C/2026/6013, OJ C, 17.11.2026,
  [ELI](http://data.europa.eu/eli/C/2026/6013/oj), section 3 (not binding, point 8 of the guidance).
- Commission CRA FAQ, first published 3 December 2025, updated 4 September 2026
  ([page](https://digital-strategy.ec.europa.eu/en/library/cyber-resilience-act-implementation-frequently-asked-questions)),
  and its page on [reporting](https://digital-strategy.ec.europa.eu/en/policies/cra-reporting), 23 November 2026.
- ENISA, [questions about the single reporting platform](https://www.enisa.europa.eu/topics/product-security/single-reporting-platform-srp/frequently-asked-questions),
  17 November 2026.
- The German implementing act of 20 November 2026,
  [BGBl. 2026 I Nr. 355](https://www.recht.bund.de/bgbl/1/2026/355/regelungstext.pdf?__blob=publicationFile&v=1).
- Directive (EU) 2024/2853 on liability for defective products ("PLD"), OJ L, 18.11.2024,
  [ELI](http://data.europa.eu/eli/dir/2024/2853/oj).

## Result

Caruspex is free and open-source software that is not monetised. As published today it is **not placed on
the market** in the sense of the CRA, so the obligations of manufacturers (Articles 13 and 14) do not apply to
it. The project is run by a natural person, so it is **not an open-source software steward** either (only a
legal person can be one, Article 3(14)).

The project still follows the manufacturer requirements where that is cheap and useful (SBOM, vulnerability
handling, signed updates, user information), so that a company integrating Caruspex can do its due diligence
(Article 13(5)) and so that little is missing if the situation below ever changes.

| | |
|---|---|
| **Mandatory today** | Nothing from the CRA. |
| **Voluntary** | Everything in this folder, SBOMs, signed updates, the disclosure policy, reports to a CSIRT (Article 15). |
| **Not claimed** | Conformity with the CRA. There is no EU declaration of conformity and no CE marking. |
| **Open** | The points under [What is not settled](#what-is-not-settled). |

## Why

1. **Caruspex is a product with digital elements.** It is software (Article 3(1)) whose intended use includes
   data connections to a device or network: the OBD adapter over USB, Bluetooth, Wi-Fi or Ethernet, and the
   update check (Article 2(1), Article 3(8) and (9)). The exclusions of Article 2(2) to (7) do not fit:
   Regulation (EU) 2019/2144 (Article 2(2)(c)) covers the type approval of vehicles and their systems, not a
   separate diagnostics program that the owner installs on a computer.
2. **The CRA only covers products "made available on the market"**, which means supplied "in the course of a
   commercial activity, whether in return for payment or free of charge" (Article 2(1), Article 3(22),
   recital 15).
3. **Free and open-source software that its manufacturer does not monetise is not supplied in the course of a
   commercial activity** (recital 18; guidance points 42 and 50 to 62). Caruspex is MIT licensed with its source
   code public on GitHub, so it is FOSS in the sense of Article 3(48) (guidance points 44 to 46).
4. **Caruspex is not monetised** in any of the ways recital 15 and the guidance name:
   - no price for the program, the binaries or the updates (guidance point 51, examples 21 and 22);
   - no paid support, no paid edition, no platform through which other services are sold (guidance points 54
     to 57, examples 14, 15, 17);
   - no processing of personal data as a condition for use: there is no account, no telemetry, and the only
     automatic network requests are the update check and, for whoever picks a country for the fuel price (after
     0.41), one file with the average prices of all countries. Both send nothing about the user or the car and can
     be switched off ([privacy page](../site/content/en/privacy.md), `app/src-tauri/src/update.rs`,
     `app/src-tauri/src/fuel_prices.rs`, guidance point 54, example 16);
   - donations are voluntary. The app, the README, the website and GitHub link to PayPal, GitHub Sponsors and a Ko-fi page, without
     tiers that give anything in return; the website thanks public sponsors by name. A link to a donation platform is not
     an intention to make a profit, even when more comes in than the costs (guidance point 61); an individual
     developer with a donation link has no obligations under the CRA (guidance example 27). The limit is point
     62: downloads, updates, fixes, functions or other advantages must never depend on a donation.
5. **Regular releases, a release workflow and contributions from others do not make it commercial** (recital 18:
   "the mere presence of regular releases should not in itself lead to the conclusion..."; guidance example 13
   for contributors). Hosting on GitHub and package managers is not making available on the market
   (recital 20). For a phone app from a store the same question decides: it is a product with digital elements,
   and in scope only where it is placed on the market in the course of a commercial activity (guidance example
   3). The Android app is a file on GitHub, the iPhone app a free test through TestFlight; neither has a price,
   purchases or advertising.
6. **A natural person publishing a free version is outside the CRA** (guidance point 53; example 27 for an
   individual developer whose software companies integrate).

## Dates that would matter if Caruspex were in scope

| What | From | Where |
|---|---|---|
| Reporting of actively exploited vulnerabilities and severe incidents (24 h, 72 h, final report) via ENISA's single reporting platform | 11 September 2026 | Article 14, Article 71(2) second subparagraph |
| Article 14 also for products placed on the market before 11 December 2027 | 11 September 2026 | Article 69(3) |
| Conformity assessment bodies (Chapter IV) | 11 June 2026 | Article 71(2) |
| Everything else: essential requirements, technical documentation, conformity assessment, CE marking, obligations of stewards | 11 December 2027 | Article 71(2) first subparagraph |

The Commission FAQ ("When does the CRA start applying?") and its reporting page confirm these dates. Stewards
report from 11 December 2027 on. The single reporting platform has been operating since 11 September 2026, but
takes only the mandatory reports of manufacturers so far; voluntary reports go to the national CSIRT directly
(ENISA, questions 27 and 30).

In Germany the Federal Office for Information Security (BSI) receives the reports as CSIRT. It becomes the market
surveillance authority and imposes the fines from 11 December 2027 (Sections 65, 69 and 70 of the BSI Act as
amended by the implementing act, Article 4(2) of that act). The act adds no duties for makers of software.

## What would change it

Caruspex would become a product placed on the market, and whoever publishes it a **manufacturer** (Article
3(13)), as soon as one of these happens:

- a price for the program, for prebuilt packages, for updates or for "pro" features;
- a paid edition or paid support that is bundled with access to the software (guidance points 56 and 57);
- the app is used to sell other services (a shop, paid cloud functions, advertising) or requires personal data
  beyond security and compatibility (recital 15);
- downloads, updates or fixes only for donors (guidance point 62);
- a company takes over the project and supplies it as part of its business.

**Anonymous problem reports** (received by a small program on the maintainer's own server) do not change it
as long as they stay voluntary, cost nothing and serve only to repair Caruspex. Each goes out only on a press. A server is a part of a product, it
does not place one on the market. Requiring personal data as a condition for use, for other reasons than security, compatibility or
interoperability, would (guidance point 54, example 16). A receiver run by the project raises questions of data
protection law (GDPR) of its own; they are not answered here.

A company that **integrates** Caruspex into its own monetised product is the manufacturer of that product, not
of Caruspex. It must exercise due diligence on Caruspex as a component (Article 13(5); guidance points 86 to 88)
and report vulnerabilities it finds in Caruspex to this project (Article 13(6)). The SBOMs, the vulnerability
process in [SECURITY.md](../../SECURITY.md) and these documents are meant to make that easy. A company that
substantially modifies Caruspex and makes it available on the market becomes the manufacturer of the modified
version (Article 22).

If Caruspex became a product on the market, it would be in the default category: its core functionality is
vehicle diagnostics, none of the categories of Annex III or Annex IV, and the embedded web view of the interface
does not change that (Article 7(1), second sentence). The manufacturer would have to:

- meet the essential requirements of Annex I part I and the vulnerability handling of Annex I part II (Article
  13(1), (8)); the gaps are listed in [requirements.md](requirements.md);
- keep the cybersecurity risk assessment documented and current ([risk-assessment.md](risk-assessment.md),
  Article 13(2) to (4));
- set a support period of at least five years unless the product is used for a shorter time, and state its end
  (month and year) at the time of download (Article 13(8), (19)); see [support.md](support.md);
- keep each security update available for at least 10 years (Article 13(9));
- draw up the technical documentation of Annex VII (Article 31), carry out the internal control procedure of
  Annex VIII module A (Article 32(1)(a)), draw up the EU declaration of conformity (Article 28, Annex V) and
  affix the CE marking on the declaration or the download website (Article 30(1));
- name the manufacturer with a postal or e-mail address and a single point of contact that does not rely only
  on automated tools (Article 13(16), (17));
- ship the user information of Annex II ([user-information.md](user-information.md), Article 13(18));
- report actively exploited vulnerabilities and severe incidents within 24 hours, 72 hours and with a final
  report (Article 14); the checklist is in [SECURITY.md](../../SECURITY.md).

Fines for breaches of Annex I, Article 13 or Article 14 reach up to EUR 15 million or 2.5 % of the worldwide
annual turnover (Article 64(2)); stewards are exempt from fines (Article 64(10)(b)).

## What is not settled

- **App stores.** The guidance has no example of a free, unmonetised open-source app in the App Store or on Google
  Play. The reading above applies the general test. Whether the stores act as distributors is a question for them.
  What the stores ask on the basis of other laws (such as the trader status) was not examined.
- **The receiver for problem reports.** If Caruspex were in scope, would it be remote data processing (Article 3(2))
  and so part of the product? Two questions decide (guidance points 188 and 202). The project writes the program
  itself, so the first is a yes; who runs the computer does not matter (points 195 and 196). Would the app lack a
  function without it? For a button that sends a report and shows its number rather yes, also when there are other
  ways to report (points 189 and 191); for reports sent by themselves rather no, they are close to telemetry for
  development (point 192). The project treats the receiver as part of the product. The rented server under it is a
  component of somebody else (points 200 and 201).
- **Changes to the reporting rules.** The proposal for a "Digital Omnibus" (2025/0360(COD)) wants one entry point
  for incident reports. On EUR-Lex the procedure is still ongoing.
- **Case law.** There is none yet on where a donation becomes a price; the guidance is not binding.

## Product liability (Directive (EU) 2024/2853)

The new Product Liability Directive applies to products placed on the market or put into service after
9 December 2026 and treats software as a product (Article 2(1), Article 4(1)). It does **not** apply to "free and
open-source software that is developed or supplied outside the course of a commercial activity" (Article 2(2),
recital 14). Recital 15 adds that when such software is integrated as a component into a product placed on the
market, the integrating manufacturer can be held liable, not the developer of the free software. The same test as
in the CRA therefore decides: as long as Caruspex is not monetised, the PLD does not apply to its developers. The
Commission FAQ notes that under the PLD a manufacturer stays liable for defects introduced by an update or caused
by a missing update, which is one more reason for signed, timely updates. The liability notices of the MIT
licence are a separate matter.

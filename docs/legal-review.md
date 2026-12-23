# Legal review

Date: 2026-11-21. Scope: the public repository, its full git history and the published programs (Windows, Linux,
macOS, Android). This is a technical review against the licence texts and sources named below, not legal advice.

## What was checked

| Area | How | Result |
|---|---|---|
| Rust dependencies | `cargo metadata` for Cargo.lock; 495 crates reach the shipped programs (caruspex-app, caruspex-cli, caruspex-j2534) as normal dependencies | All permissive. 8 under MPL-2.0 (serialport, cssparser, cssparser-macros, selectors, dtoa-short, option-ext): file based copyleft, used unchanged, source on crates.io. Choices with GPL/LGPL (unescaper `MIT OR GPL-3.0-only`, r-efi `... OR LGPL-2.1-or-later`) are used under MIT. No crate without a licence field. No GPL, AGPL, SSPL or non-commercial licence. |
| npm packages | `app/package-lock.json` and `app/node_modules/*/package.json` | Shipped: @tauri-apps/api, react, react-dom, scheduler, three (MIT or Apache-2.0), plus helper code of vite and rolldown (MIT). Dev tools include MPL-2.0 packages, not shipped. |
| Android libraries | `app/src-tauri/gen/android/app/build.gradle.kts`, POM files in the Gradle cache | AndroidX, Material Components, Kotlin and kotlinx: Apache-2.0. usb-serial-for-android: MIT. |
| Native libraries | `-sys` crates | Linked against the system's GTK, WebKitGTK, D-Bus, udev (Linux), WebView2 (Windows), WebKit (macOS); none of them is shipped in the packages. The Windows installer carries Microsoft's WebView2 bootstrapper. |
| Data in `data/` | Header comments, `tools/gen_*.py`, upstream licences (checked with the GitHub API on 2026-11-20) | See the findings below. OBDb and engine codes (CC BY-SA 4.0) have their licence files; opendbc and model3dbc (MIT) too; Wikidata is CC0. Added on 2026-12-10: the open data of the Dutch vehicle register (RDW, data sets m9d7-ebf2 and 8ys7-d773, CC0 by their metadata) for dimensions and first registrations, where only counts are asked for and no number plate is kept, and the model years in the fuel economy data of the US EPA (US government work). |
| Instructions for the service reminder (added 2026-12-23) | Every entry of `app/src/pages/service/guides.ts` against the document it names | Owner's manuals on the makers' own sites and service sheets filed with NHTSA. These documents are copyrighted. Taken were only facts: the button, the order, the time, the menu names as printed, and the years. No sentence, table or picture was copied. No workshop manuals, forums or reset collections. Sites that refuse automated access (Toyota, Tesla) were left out. |
| Fonts, icons, images | `resources/`, `app/public`, `docs/*.png`, git history of image files | Fonts: JetBrains Mono, Inter, Plus Jakarta Sans under OFL 1.1, licence files present and shipped next to the fonts in the app. Icons: own line drawings. Images: screenshots of the app and renders of its own procedural 3D view. No car photos, brand logos, map tiles or third party 3D models or textures. |
| Code provenance | Search of the tree and the full history for "ported from", "taken from", "copied", "based on", GPL project names | No copied code found. EdiabasLib (GPL) is named as protocol knowledge in `bmw_kline.rs` and `enet.rs`, with no tables taken over; "ported from" refers to the project's own earlier C++ version. |
| Trademarks | README, docs, app, packaging | Makes, adapters and programs are named only to say what works with what. No logos. No wording that suggests endorsement. |
| Safety | LICENSE, README, docs, app, CONTRIBUTING | MIT warranty disclaimer present. Writing actions sit behind a confirmation (CONTRIBUTING rules). Nothing found that encourages odometer, emissions, immobiliser or tachograph tampering. |
| Privacy | `update.rs`, `crash.rs`, `commands.rs`, AndroidManifest, CSP in `tauri.conf.json`, docs privacy page | No telemetry. Network: the update check and update download (GitHub, official builds only, can be switched off), adapters on the local network, and browser links the user clicks. Problem and crash reports are made locally (`crates/caruspex-record/src/report.rs` cleans them), shown in full and leave only by the user's own action; sending them needs a receiver, which does not exist yet ([problem-reports.md](problem-reports.md)). The interface loads nothing from outside (CSP). |
| Secrets and personal data | `git log -p --all` (428 commits) searched for keys, tokens, passwords, private keys, e-mail addresses, IP addresses, host names, home paths, VIN-like strings | No secret found. VINs are test or demo values. Personal data only in commit metadata, see below. |
| Packaging | `packaging/` templates | Licence fields were MIT only; descriptions claimed "only reads, sends nothing". Fixed. |

## What was fixed

- `THIRD_PARTY_NOTICES.md` (new, 478 KiB): every shipped Rust crate, npm package and Android library with licence and
  source, the full licence texts (deduplicated), the data and fonts with their licences. Written by
  `tools/gen_notices.py` (standard library only, reads `cargo metadata`, the lock file and `node_modules`); the CI job
  Checks fails when it is out of date or a dependency has a licence outside the allowed list.
- The notices and LICENSE ship with every package: next to LICENSE in the Windows zip, the installer and the CLI
  archives (`tools/package.sh`), and inside the app interface (`app/public/legal`), where Settings shows them
  with the font licences under "Show the licences of the components". This covers the deb, AppImage, dmg and APK too.
- README in all 18 languages: one managed block (`tools/readme_blocks.json`, `tools/readme_languages.py`) with
  safety and liability, a trademark notice, and licence and data credits (OBDb, opendbc, model3dbc, Wikipedia,
  Wikibooks, Wikidata, fonts). The same text is a new page of the documentation website ("legal", 18 languages).
- App: Settings has the data credits, a trademark note, the licence viewer and a "Safety and liability" group; the
  setup assistant, which opens on the first start, says never to operate the app while driving.
- CONTRIBUTING: an explicit rule against odometer, emissions control, immobiliser and tachograph tampering; data from
  GPL, non-commercial or unlicensed projects is not accepted; new dependencies need an allowed licence and a run of
  `tools/gen_notices.py`.
- Privacy page (18 languages): the KKL test reports and where they are stored, that only official builds check for
  updates, that GitHub sees the IP address and version on update requests, the Android location permission (only
  up to Android 11, only for the Bluetooth LE search).
- Packaging: `project_license` and the snap licence are now `MIT AND CC-BY-SA-4.0`; the
  descriptions say what the app writes to the car instead of "only reads, sends nothing"; a short
  non-affiliation and safety note was added.
- Attribution notes in `crates/caruspex-vehicles/src/vin.rs` (Wikibooks WMI list, CC BY-SA 4.0) and
  `crates/caruspex-record/tests/custom_pids.rs` (OBDb test cases, CC BY-SA 4.0).
- A first name in PLAN.md and in two test strings was replaced.

## Open points for the owner, by risk

1. **Hand-written PID packs: resolved (2026-11-20).** Every value now rests on OBDb (CC BY-SA 4.0), the Open
   Vehicle Monitoring System or evDash (both MIT), named per value with the file and commit in each pack.
   CanZE, EVNotify and JejuSoul are no longer sources; `tools/gen_pids.py` refuses source lines that name them
   (and DDT4all, pyren, python-OBD). The four packs that adapt OBDb (`hyundai-ioniq-28`, `hyundai-kona-niro-ev`,
   `nissan-leaf-ze0-aze0`, `renault-zoe-ph1`) carry `#@ licence: CC BY-SA 4.0`, with `data/pids/ATTRIBUTION.md`,
   the licence text and the MIT notices of OVMS and evDash next to them; the generator checks that an OBDb
   source has that line. Kept: all 29 Ioniq and 33 Kona/e-Niro values, all 7 Leaf values, 22 of 24 Zoe values.
   Dropped (no permissive source): Zoe state of health of the EVC (22 3206) and average battery temperature
   (21 04 byte BV). The Zoe cell voltage maximum and minimum are now taken as MAX and MIN of the two fields,
   because evDash and the older definition disagree on which field is which. Remaining risk: OVMS and evDash
   name CanZE as where their Renault knowledge came from; only their own code (not the CanZE field lines OVMS
   quotes in comments or in `docs/PIDs_Renault_Zoe.txt`) is used. The OVMS BMW i3 address files are
   GPL-3.0 (derived from EdiabasLib) and were not used.
2. **Control unit address lists: resolved (2026-11-20).** Every row of `data/ecus/*.csv` names its sources in
   the note column: the ISO 15765-4 convention for 7E0/7E8 and 7E1/7E9, opendbc, OVMS and evDash (MIT), and
   OBDb (CC BY-SA 4.0, used only to confirm single addresses, which are facts). The GPL lists (bmw-f, DDT4all,
   CanZE, arduino-psa-diag) and the scan logs of commercial tools are no longer sources. Kept 72 of 105 rows.
   Dropped 33 rows that no permissive or public source confirms: BMW 19 (01 ACSM, 10 gateway, 67 ZBE, 61 ATM,
   37 AMP, 3F ASD, 72 REM, 17 EKPM, 1C ICM, 76 VDC, 0F GHAS, 5D KAFAS, 06 TRSVC, 41 to 44 lights, 6D and 6E
   seats), Ford 8 (737 airbag, 716 gateway, 724 SCCM, 733 HVAC, 736 PAM, 740 and 741 doors, 727 audio), Hyundai
   7D2 airbag, Nissan 745 BCM, PSA 6AD brakes and 772 airbag, VAG 70C steering column and 70A parking aid. The
   BMW address sweep and the generic 700 to 7F7 sweep still find these units, by address instead of by name.
   No own observation was available, so no row is marked as observed.
   Added 2026-12-10: 229 rows and 11 families from the same sources (303 rows in 21 families now). OBDb is the
   only source of 131 rows, so it no longer only confirms. Taken is the bare fact that a unit of a model answers
   on an address; the choice, the names and the grouping by brand are own work, and no signal definition, text or
   file of OBDb is in `data/ecus`. What was left out is in [code-sources.md](code-sources.md#control-unit-addresses).
3. **WMI codes: resolved (2026-11-20).** The table in `vin.rs` now holds only codes that NHTSA vPIC (public
   domain) or Wikidata (P6793, CC0) confirm: 285 checked codes plus 66 three character codes from vPIC that
   replace the two character ranges 1G, 2G, 3G, KL, 1F, 2F, 3F, 1L, 5L and JN (vPIC shows other makers inside
   those ranges); JT stays a range because every JT code in vPIC is Toyota. 124 codes that only the Wikibooks
   list has (mostly makers that do not sell in the USA, such as TMB, VSS, VF7, VR3, XTA, UU1) moved to
   `data/wmi/wmi.csv` under CC BY-SA 4.0 with `LICENSE` and `ATTRIBUTION.md` (revision 4682957); `tools/gen_wmi.py`
   writes them into a generated file that `vin.rs` includes. Dropped: TMC (vPIC assigns it to another maker),
   JHG and MRX (in no source). The Wikibooks attribution stays, now pointing at `data/wmi`.
   **Rest of the world (2026-12-23).** 351 more codes after revisions 4686143 and 4687782 (and 91 that vPIC confirms, in `vin.rs`), for factories in Asia, Eastern Europe,
   South America and Africa. Which brands a factory builds was checked against the vehicle register of Ukraine
   (data.gov.ua, Creative Commons Attribution); only counts per code, brand and year were taken, no VIN.
   **Spanish vehicle register (looked up 2026-12-23): allowed.** Five codes (UA8, ZSN, LX4, VGP, ZD6) and the second brand of VSC come from the
   MATRABA microdata of the Dirección General de Tráfico (DGT). The entries of both data sets in the national
   catalogue name CC BY 4.0 as the terms of use: https://datos.gob.es/es/catalogo/e00003801-microdatos-de-matriculaciones-de-vehiculos-mensual
   and https://datos.gob.es/es/catalogo/e00003801-microdatos-de-transferencias-de-vehiculos-mensual. The law behind it,
   Ley 37/2007 (https://www.boe.es/buscar/act.php?id=BOE-A-2007-19814), allows commercial reuse; its article 8 lets
   the authority ask to name the source and the last update, not to distort the meaning and not to undo the
   anonymisation. Named as "Origen de los datos: Dirección General de Tráfico (DGT)" in `data/wmi/ATTRIBUTION.md` and
   the notices. The register blacks out the VIN from position 11 on. Only which brand belongs to a code was taken,
   no row of a single car. Nothing was read from dgt.es for this review.
   **Second round (2026-12-22).** 132 more codes confirmed by vPIC DecodeWMI and 7 only on Wikibooks (revision
   4686143, in `data/wmi/wmi.csv`). New kind of evidence: the consumer complaints of NHTSA
   (https://static.nhtsa.gov/odi/ffdd/cmpl/, US government work, public domain). Only counts were taken from
   them: how often make, model, model year and the VIN positions 1 to 8 and 10 occur together. No complaint
   text, place or serial number is kept. They back the brand by position 4, the exception to the position 7
   rule and the US model codes of Volkswagen, Audi and Porsche; the European ones follow the "type" of the
   approvals in the RDW register (CC0).
   **Third round (2026-12-23).** The open vehicle registers of New Zealand (NZTA Waka Kotahi, Motor Vehicle
   Register) and Finland (Traficom, Ajoneuvojen avoin data), both CC BY 4.0 with the source named, show per maker
   whether and where the VIN holds the model year. They have the first 10 or 11 characters of the VIN with make,
   model and year, never a whole VIN; only counts and the rule were taken.
   **Fourth round (2026-12-23).** `data/vin/models.csv` names the model behind the positions after the maker code
   for Ford, Lincoln, Mercury, Nissan, Infiniti, Peugeot, Citroën, DS, Opel, Renault, Dacia, BMW, Mini, Rolls-Royce,
   Mercedes-Benz, Smart, Hyundai, Kia, Genesis and, for North America, Volvo and Polestar. The sources are the NHTSA
   complaints and vPIC, the RDW register (type and variant of the approvals, CC0) and the two registers above. Again
   only patterns and counts were taken, no VIN; rows counted in one source only are marked. The Wikibooks list only
   confirmed Mercedes codes, no row rests on it.
   **Fifth round (2026-12-23).** The same table for all other makers. Two registers of the rounds above are used for
   models as well: that of Ukraine (data.gov.ua, Creative Commons Attribution) and that of Spain (MATRABA through
   datos.gob.es, CC BY 4.0, the VIN is blacked out from position 11 on). Again only counts of patterns, no VIN, no row
   of a single car. Both are named in the head of `data/vin/models.csv` and in the notices.
4. **Manufacturer fault code texts: resolved as own compilation (2026-11-20).** No freely licensed data set of
   manufacturer codes exists (OBDb and Wikidata hold none; the open source scan tools with code lists are GPL).
   All 298 codes are kept as Caruspex's own compilation of facts (code number and meaning) in its own words;
   `tools/dtc/brands.py` says so in `SOURCES`, which `tools/gen_dtc.py` writes into the head of
   `dtc_brands.rs`. The generic tables (`tools/dtc/generic.py`) state the SAE J2012 / ISO 15031-6 numbering
   and that nothing is taken from GPL scan tools. Owner to confirm: that the brand texts were indeed written
   without copying a list (this review could not check the history before 2026-11-09), and whether the English
   generic texts, which use the standard's short fault names, are acceptable as they are.
   **Generic expansion done (2026-11-20).** The generic table grew from 1381 to 3368 codes: 1989 new codes in
   `tools/dtc/extended.csv` (P0A00 to P0FFF 10 to 517, P2A00 to P2FFF 3 to 131, U0 86 to 219, U3 0 to 18,
   C0 7 to 143, B0 6 to 23, P0000 to P09FF 887 to 1404, P2000 to P29FF 316 to 847). A code is listed only
   when two independent sources agree on its meaning: the obdex data set (https://github.com/foerbsnavi/OBDex,
   data CC0-1.0, data of 2026-11-07, checked 2026-11-20) and a manufacturer document, either the GM OBD
   descriptions (https://gsi.ext.gm.com/gmspo/mode6/pdf/, 117 documents, published by GM for the emission
   rules) or a bulletin or investigation document in the public NHTSA archive (https://static.nhtsa.gov/odi/,
   2171 documents). From the manufacturer documents only the fact (code and meaning) is taken, no wording.
   The texts are Caruspex's own, composed from 810 phrases (`tools/dtc/phrases.py`, German and English, the
   other 16 languages in `translations/*/core_dtc38.json`). `tools/dtc/extended.py` holds the source
   statement, which `tools/gen_dtc.py` writes into the head of the generated tables. Not used: SAE J2012 and
   ISO 15031-6 themselves, GPL lists, unlicensed lists; Ford's OBD summaries refused the download. 6160 obdex
   codes without a second source, and the disputed C0040 and C0045 (removed) and C0035 (kept, owner to
   decide), are listed in `data/dtc/uncertain.md`; they show the group meaning of their range. Remaining
   risk: obdex names GM and NHTSA documents among its own sources, so for some codes the two sources are not
   fully independent; the C01xx to C04xx codes in the table follow GM's use.
   **Second pass (2026-11-20): two tiers.** The generic table now holds 9415 codes: 1379 written out, 2027
   "confirmed" (the 1989 above plus 38 found by a second, more careful check that reads abbreviations and
   synonyms) and 6009 "single source", which only obdex defines; the app (fault page and lexicon) and both
   reports (PDF/HTML of the app and of the command line) show "Meaning from one source" next to them, in all 18
   languages. Codes whose obdex description itself says the title is absent from the public J2012 lists or
   unverified (102) are left out, as are 13 whose composed text would read wrong; `data/dtc/uncertain.md` lists
   the tiers per block and every code left out. obdex is CC0, so the single tier carries no licence risk; the
   texts are still Caruspex's own phrases. Manufacturer codes: obdex holds none (it leaves P1, B1, C1 and U1 to
   the makers), and no other freely licensed list was found; the GM OBD documents name GM's own codes, but only
   in fragments of table cells, so no brand table was extended. Ford's OBD summaries refuse automated
   downloads and were not fetched again.
   **Manufacturer codes from NHTSA bulletins (2026-11-21).** 424 manufacturer codes in 12 families, in
   `tools/dtc/brand_codes.csv` (loader and source statement in `tools/dtc/brand_ext.py`, written into the head
   of `dtc_brands.rs`). Source: the manufacturer communications (technical service bulletins) that NHTSA
   publishes as a data set, https://static.nhtsa.gov/odi/ffdd/tsbs/ (TSBS_RECEIVED_1995-1999 to
   TSBS_RECEIVED_2020-2024, retrieved 2026-11-21; data.gov labels the data set as public domain, US government
   data). From the summary of a bulletin only the fact is taken: which code it names and which part and fault
   the code stands for. The texts are composed from Caruspex's own phrases (293 new parts and 6 fault types,
   German and English in `tools/dtc/phrases.py`, the other 16 languages in `translations/*/core_dtcmfr.json`).
   Every row names up to four NHTSA ids of its bulletins. Tier "confirmed" (274 codes): at least two bulletins
   with their own number, issued in different months, give the same meaning; the same text filed once per
   brand or model line counts once. Tier "single" (150): one bulletin; the app and the reports say "Meaning
   from one source". Per family: Chrysler/Dodge/Jeep/Ram 239 (a new family), Fiat/Alfa Romeo 47, Nissan 37,
   Honda 30, Ford 29, Hyundai/Kia 10, Toyota 10, Subaru 8, VAG 7, Mazda 3, Mercedes 2, Mitsubishi 2.
   Remaining risks: the bulletins are written by the makers for the US market, so a code may mean something
   else on a car for another market (said in the source statement); the bulletin summaries themselves are
   the makers' text, of which nothing is copied. Still open, because no acceptable source exists: BMW and
   Mini (their bulletins name BMW's own fault memory numbers such as 20A508, not P, B, C or U codes), Volvo
   cars (the Volvo entries with such codes are Volvo trucks; the car bulletins use Volvo's module codes such
   as ECM-130A), Opel (only the Ampera, whose GM Voltec codes do not hold for other Opel models), Renault and
   PSA (not sold in the USA, no bulletins). Searched without a usable result: obdex (CC0, generic codes only),
   OBDb (no fault codes in its signal sets), Wikidata (no property for fault codes), the full bulletin PDFs (the data set has no links to them and the API addresses tried did not answer, so
   only the summaries were used). The EU type approval rules contain no manufacturer
   codes either: Regulation (EU) 2017/1151, Annex XI, Appendix 1, paragraph 6.5.3.5 asks for ISO/SAE controlled
   codes from ISO 15031-6 or SAE J2012 and allows manufacturer controlled codes "according to the same standard",
   without listing their meanings (read 2026-11-22 in the text published in the Official Journal in 2017; later
   consolidations up to 2026-08-13 were not read).
   Not used: GPL lists, unlicensed lists, forums, paid databases.
   **More manufacturer codes (2026-12-10).** `brand_codes.csv` grew from 424 to 1,964 codes in 14 families
   (Volvo cars and GM are new in this table); 595 confirmed, 1,369 from one source. Three sources: the same
   NHTSA data set, now with the file TSBS_RECEIVED_2025-2026; the full bulletins on the same server
   (https://static.nhtsa.gov/odi/tsbs/, 648 PDFs read), for codes the summary names without a meaning; and
   GM's OBD documents (https://gsi.ext.gm.com/gmspo/mode6/, 16 read), which GM publishes for the emission
   rules. The full bulletins and GM's documents are the makers' text under their copyright, so only the fact is
   taken from them: the code, the part and the fault, in Caruspex's own phrases (308 new texts in 18 languages,
   area dtcmfr2 of the translations). The names in GM's documents were mapped to phrases by rules and by hand;
   285 that did not fit cleanly were left out. All GM documents count as one source, so 854 GM codes stay
   "single" and 11 are confirmed by a bulletin. A bulletin and its later revisions now count once, also across
   the dates of the copies; 20 codes with one bulletin before have a second one and are confirmed. The
   two Nissan codes for the side cameras no longer name a side, because two bulletins contradict each other.
   The VAG family also uses bulletins of Bentley, Lamborghini and Porsche. `docs/code-sources.md` lists every
   source with terms, years and verdict. Requests: one at a time, cached, neutral user agent; Ford's server
   refuses downloads and was left alone. 31 generic codes moved from "single" to "confirmed" because a bulletin
   names them too (list in `data/dtc/uncertain.md`). Nothing was checked on a car.
   **Porsche and Jaguar/Land Rover (2026-12-10).** Two new families with 150 codes (Porsche 91, Jaguar/Land
   Rover 59), 23 confirmed and 127 from one source, so `brand_codes.csv` has 2,114 codes in 16 families. Same
   two sources as above: the NHTSA data set and the full bulletins on its server (444 more PDFs read). Only
   codes whose part or fault a bulletin states are in; about 85 that a bulletin merely names were left out. A
   Porsche bulletin and its later versions ("2104.2", "2104.5") count once. 68 new texts in 18 languages, area
   dtcmfr3 of the translations, in Caruspex's own words. Nothing was checked on a car.
   **Fourth import (2026-12-10).** The full bulletins of the known makes were read for the codes the summaries
   only name (1,635 PDFs from the same server, one request at a time, cached, neutral user agent; 166 were not
   there), and Suzuki, Saab and Isuzu are new families. `brand_codes.csv` has 2,905 codes in 19 families now,
   759 confirmed and 2,146 from one source. No new source and no new licence: the same data set and the same
   server as above. Only the code, the part and the fault are taken; a code whose bulletin names no meaning
   stays out, also when the repair would hint at it. 32 codes that counted as confirmed rested on versions of
   one bulletin or on bulletins of the same month and are "single" now. 487 new texts in 18 languages, area
   dtcmfr4 of the translations, in Caruspex's own words. Nothing was checked on a car.
   **Fifth import (2026-12-10).** 172 more files of GM's public OBD documents (same server and same terms as
   above, one request at a time, cached, neutral user agent) bring 1,443 codes for GM and 94 for Saab, whose own
   engines are described in six of them. `brand_codes.csv` has 4,442 codes in 19 families now, 766 confirmed
   and 3,676 from one source. Only the code, the part and the fault are taken, in Caruspex's own phrases (261
   new texts in 18 languages, area dtcmfr5 of the translations). All GM documents still count as one source;
   seven codes are confirmed because a bulletin gives the same meaning. 94 codes of GM and 6 of Saab stay
   out because the tables do not tell clearly what they mean or contradict each other. Nothing was checked
   on a car.
   **Sixth import (2026-12-11).** No new kind of source for codes: more bulletins of the same NHTSA server, read
   make by make. 150 more codes, so `brand_codes.csv` has 4,592 codes in 20 families, 779 confirmed and 3,813
   from one source. New is a table of BMW's own six digit fault numbers, `tools/dtc/bmw_numbers.csv`: 399
   numbers from 218 bulletins, 89 confirmed and 310 from one source. As before only the fact is taken, the
   number and what it stands for, in Caruspex's own phrases (area dtcmfr6 of the translations). Two codes of
   the Opel Ampera rest on a bulletin that names that car itself; nothing else was carried over from GM to Opel.
   Nothing was checked on a car.
   **Seventh import (2026-12-11).** No new kind of source: more bulletins of the NHTSA server and one more of
   GM's OBD documents, on a gearbox of the Saab 9-3. 82 more codes (Porsche 37, Subaru 25, Mitsubishi 18, Saab
   2), so `brand_codes.csv` has 4,674 codes in 20 families, 786 confirmed and 3,888 from one source. Only the
   fact is taken, the code and what it stands for, in Caruspex's own phrases (area dtcmfr7 of the
   translations). Nothing was checked on a car.
   **Eighth import (2026-12-22).** No new kind of source: more full bulletins of the NHTSA server. 247 more codes
   (Volkswagen group 171, Porsche 76), and 478 of GM from 35 more of its public OBD documents (same server and
   same terms as before) and from bulletins, so `brand_codes.csv` has 5,430 codes in 20 families, 922 confirmed
   and 4,508 from one source, and 745 more fault numbers of BMW, now 1,144 from 542 bulletins. Only the fact is taken,
   the code and what it stands for, in Caruspex's own phrases (areas dtcbmw50, dtcvag50, dtcpor50 and dtcgm50 of the
   translations). Nothing was checked on a car.
   **Ninth import (2026-12-22).** 295 more codes of twelve families (Hyundai 115, Volvo 38, Subaru 27, Mercedes 26,
   Toyota 23, Chrysler 13, Honda 12, Mazda 12, Ford 10, Nissan 10, Jaguar Land Rover 6, Fiat 3), so `brand_codes.csv`
   has 5,725 codes in 20 families, 965 confirmed and 4,760 from one source. Nearly all come from bulletins of the
   same NHTSA server. Five rest on papers of recalls and one investigation there (US government site, public);
   as before only the fact is taken, in Caruspex's own phrases (areas dtcwva50 to dtcwvd50 of the translations).
   Nothing was checked on a car.
   **Tenth import (2026-12-22).** 490 codes of Mitsubishi from the same server, so the table has 6,215 codes, 974
   confirmed and 5,216 from one source (areas dtclines50 and dtcmi50 of the translations). `scopes.csv` names the
   cars such a code was read for; models and years are facts from the entries of the bulletins.
   **Eleventh import (2026-12-23).** 190 more codes of Ford, and 45 codes that had no source so far (Ford 43,
   VAG 2), so `brand_codes.csv` has 6,452 codes with the two of Toyota from the airbag correction, 991
   confirmed and 5,461 from one source. New is what kind of
   paper most of them rest on: lists of codes that Ford itself gave to NHTSA in investigations (PE13-003, EA10-001,
   PE12-017, PE24-002 and a paper of recall 19V-904), published by the authority on the same server as the
   bulletins. The papers are Ford's work, so the rule is the same as for bulletins: only the fact is taken, the
   code and what it stands for, in Caruspex's own phrases (area dtcford62 of the translations). The lists are not
   copied: codes that were left out are the ones whose meaning is unclear or that the generic tables already
   have. Ford's own server refuses automated downloads and was left alone. Nothing was checked on a car.
   **OBD socket spots (2026-11-21).** The 209 car rows of `data/obd_sockets.csv` from before stay an own
   compilation; no free source was found to check them (Wikidata has no property for it, OBDb no location
   data). Eight Ford and Lincoln generations were added with a source: Ford's special service messages SSM
   46022, 46118, 47070, 47489 and 47635 in the same NHTSA data set say the data link connector sits on the
   driver side under the steering column. The file names the messages above these rows. Mondeo Mk5 and
   Transit Mk8 keep their old spot (left of the column) although the messages say under the column for the
   US Fusion and Transit; to be checked at a real car.
5. **Default-on update check** (low). Resolved: asks first since 0.18. On every installation Caruspex asks once
   "Look for updates?"; only after a yes do official builds ask GitHub (a US service) for `latest.json`, at start and
   every six hours, which shows the IP address. No request goes out without a yes. It is disclosed on the privacy
   page and can be changed in the settings.
6. **Documentation website** (low). It runs on GitHub Pages. Whether it needs a provider identification
   (Impressum, section 5 DDG) and a privacy note for the hosting depends on whether it counts as a business-like
   service; not decided here.
   **Owner's decision:** no imprint. The site stays purely private and non-commercial (no ads, no paid offers).
7. **Personal data in the git history** (low, owner's own data). 9 early commits carry a second personal e-mail
   address as author and committer; 37 merge commits made in the GitHub web interface carry a first name as author
   name. Nothing else personal was found. Rewriting public history breaks the existing fork and clones; leaving it
   is an option.
   **Owner's decision:** remove the extra e-mail address and the first name from the history (being done
   separately).
8. **Release secrets** (low). The release workflow passes the literal `none` as the updater key password, so the
   key is effectively unprotected by a password; it only exists as a repository secret. No secret is in the
   repository or its history.
9. **Not reviewed**: the licence terms of the WebView2 bootstrapper that the installer carries (Microsoft documents it
   for distribution with apps); a trademark search for the name "Caruspex"; the built packages themselves
   (`tools/package.sh` was not run, so the files in the packages were checked in the script only).
10. **Workflow note**: dependency update pull requests (Dependabot) will fail the new notices check until
    `python tools/gen_notices.py` is run on their branch.
11. **Own signals for Tesla Model S and X, BYD, Xpeng, NIO and VAG diesels (2026-11-21).** Searched: every
    repository of OBDb (github.com/OBDb, 897 on 2026-11-21, CC BY-SA 4.0), opendbc (commaai/opendbc, MIT, at the
    pinned commit c81a2155976b and on master 79ddcc7bb72d), the vehicle modules of OVMS 3 (MIT, commit
    7470869a2db5) and the car modules of evDash (MIT). Taken:
    - **BYD Atto 3**: 68 values (battery state of charge, pack and cell voltages, current, temperatures, wheel
      speeds, 12 V battery). OBDb's own Atto 3 set is empty; the values come from OBDb's merged BYD set (commit
      c154169b7527, made from the Sealion 6), and only for the commands and signals that the Atto 3's recorded
      answers in its OBDb repository (commit 2019ba775df9) confirm with the same value. Such a make fallback is
      used only for models listed in `FALLBACK` in `tools/gen_obdb.py` after a check by hand (the merged sets of
      large makes read one identifier in different ways; for the Skoda Octavia it would have shown a high
      voltage battery). For the Atto 3 the recorded values agree with each other and with the car, and OVMS's
      `vehicle_byd_atto3.cpp` (MIT, (C) 2023 Alan Harper, added to `data/pids/LICENSE-OVMS`) reads the same
      addresses with the same layout; only the sign of its current was taken from there, as a fact. One signal
      without a matching recorded value was left out. Listening (opendbc `byd_atto3.dbc`, MIT, pinned commit): 7
      values, new pack `opendbc-byd-atto3`.
    - **BYD Seal U**: OBDb's Sealion 6 set (174 values, already imported) now reaches the Seal U through
      `data/obdb_aliases.csv`; OBDb's own `generations.yaml` of the Sealion 6 says it is sold in Europe as the
      Seal U.
    - **Tesla Model X with HW4 (2024)**: 6 listening values from opendbc `tesla_model3_party.dbc` (its
      `values.py` puts this car on that bus), new pack `opendbc-tesla-model-x-hw4`. **Model S and X up to 2020**:
      one more value (outside temperature, `tesla_can.dbc` BODY_R1) in `opendbc-tesla-s-x`, now 8.
    - **VAG diesels**: no new source was needed. The OBDb packs already hold, from each model's own set, soot
      mass (27 VAG models), regeneration values (45) and the oil level (62), 1672 values on 63 VAG models in
      all; recorded answers of the Audi Q7, VW Transporter and VW Passat are now test fixtures.
    - OBDb's attribution (`data/obdb/ATTRIBUTION.md`) now names the commit of every repository read, as
      `tools/gen_notices.py` already claimed.

    Left open, and why:
    - **Tesla Model S and X battery values**: OBDb's Tesla-Model-S and Tesla-Model-X repositories and its Tesla
      make set are empty, opendbc has no battery messages for these cars. OVMS's `vehicle_teslamodels` (MIT) reads
      voltage (0x102) and state of charge (0x302) on the powertrain bus, but its documentation calls that support
      experimental, and no second source confirms it. Not taken; it can come with a recording of a real car.
    - **Xpeng and NIO**: no repository in OBDb, no DBC or platform in opendbc, no module in OVMS or evDash.
      Nothing freely licensed was found; forum posts and scan tool lists are not acceptable.
    - **Other BYD models (Dolphin, Seal, Han, Dolphin Surf)**: OBDb has only an empty BYD-Dolphin-Mini without
      recorded answers; nothing else.
    - **VAG diesel: measured soot mass, distance and time since the last regeneration, regeneration duration**:
      OBDb has them for many models, but only behind the extended diagnostic session (10 03, `din` in OBDb):
      340 such signals on 50 VAG models. Caruspex does not switch sessions for custom values, so the converter
      leaves them out ("session"). Whether the live values may change the control unit's session is a decision
      for the owner, not a data question.
      **Owner's decision (2026-11-21): allowed, strictly read only.** The converter now takes OBDb's extended
      session commands (din 03) of Volkswagen group engines at 7E0 (1860 values on 58 models, same CC BY-SA 4.0
      data and attribution as the rest); everything else with din/dout stays out. In pro mode, with the
      setting on (default), the live view switches only the engine into that session while such a value is
      polled and leaves it with 10 01; on that path `session_request_allowed` in `caruspex-protocols` lets only
      10 01, 10 03, 3E and 22 through. Not tested on a real car.
    - The make fallback for the 16 other OBDb models with empty sets and recorded answers (among them Skoda
      Octavia and Enyaq, Mitsubishi Lancer, Mazda CX-7, Volvo V70) stays off until each is checked by hand.
12. **Counts of how common a car is (2026-12-10).** `data/popularity.csv` (written by `tools/coverage.py`, only used to
    sort the gap list in `docs/coverage.md`, not shipped with the programs) is counted from four open sources, each
    read through its official download or interface: Open Data RDW, "Gekentekende voertuigen" (Dutch vehicle
    authority; the data set's own page names CC0), the table VEH0124 of the British Department for Transport and DVLA
    (Open Government Licence v3.0, the attribution sentence is in the head of the file and in the report), NHTSA's
    Crash Report Sampling System and the vehicle list of fueleconomy.gov (EPA and Department of Energy), both US
    government data in the public domain. Only sums per model generation are kept, no number plates, no single cars
    and no crash records. Not used: the EU agency's CO2 data (CC BY 4.0), because its servers were down that day,
    and the statistics of the German KBA, for which no free licence was found.
    **Frame numbers of cars built for Japan (looked up 2026-12-23): allowed.** 70 codes of Honda and
    some of Subaru and Mazda in `data/vin/frames.csv` come from the fuel economy lists of the Ministry of Land, Infrastructure, Transport and
    Tourism (https://www.mlit.go.jp/jidosha/). Its terms (https://www.mlit.go.jp/link.html) are the Public Data
    License 1.0 (https://www.digital.go.jp/resources/open_data/public_data_license_v1.0): commercial use is allowed,
    the source must be named, and that the content was edited; the licence calls itself compatible with CC BY 4.0
    and says that plain numbers are free anyway. Source and note stand in the head of the file and in the notices.
    All other codes were counted in the register of New Zealand (CC BY 4.0).
13. **OBDb values with extended addressing and null bounds (2026-12-10).** No new source: the same signal sets of
    OBDb (github.com/OBDb, CC BY-SA 4.0), 855 repositories at the commits named in `data/obdb/ATTRIBUTION.md`. New
    are the values behind an address byte (BMW, Mini, the Toyota GR Supra and the tire units of Toyota, Lexus,
    Subaru and Mazda) and those with a bound that means "no value"; 185,166 signals now, 169,238 before. They
    stay apart from the MIT code in `data/obdb/` with their licence, as before; `obdb-packs.z` has a new
    compressed layout, its content is still the adaptation described in ATTRIBUTION.md. The recorded answers in
    `crates/caruspex-record/tests/fixtures/obdb_signals.json` come from the same repositories. Only reading
    services are in the data (01, 21 and 22), a test checks that.
14. **More control unit addresses (2026-12-11).** `data/ecus` has 396 addresses, 303 before. Three sources are new,
    and from all of them only the name of a unit and its request and answer id are taken, as facts, not the layout
    or the wording: open-ariya (github.com/natwilson/open-ariya, CC BY-SA 4.0), etnga-obd
    (github.com/kezarjg/etnga-obd, documentation CC BY 4.0) and id3esp32obd2 (github.com/codingABI/id3esp32obd2,
    BSD-2-Clause). They are named with their commit in the head of the file. The address files of the BMW i3 in
    OVMS were not used, because their own README puts them under GPL-3.0 (see above); the new BMW rows rest on
    OBDb signals alone. No values were taken from the new sources.
    Later the same day 15 more rows from OBDb and OVMS, the sources already named above: 411 addresses, with
    short lists for Suzuki, Saab, BYD and Maxus. Again only the address and the name of the unit are taken.
15. **More live values from OVMS and OBDb (2026-12-11).** No new source. Six packs in `data/pids` rest on vehicle
    modules of OVMS (MIT): Mitsubishi i-MiEV with Peugeot iOn and Citroën C-Zero, Jaguar I-PACE, MG4, MG5 and the
    two Maxus eDeliver 3. Each file used carries the MIT text in its own header; the copyright lines are in
    `data/pids/LICENSE-OVMS`. The pack of the Subaru Solterra adapts three signals of OBDb and is under CC BY-SA
    4.0 like the other packs of that kind. The 571 signals of OBDb that are asked at the broadcast address stay in
    `data/obdb/` with its licence. Where Caruspex differs from OBDb on purpose, `data/obdb/ATTRIBUTION.md` names
    the signals, as CC BY-SA asks for changes.
16. **Control unit addresses (2026-12-22).** 42 more addresses. As before only the address and the name of the unit
    are taken, as facts, not the layout or the wording. New sources: etron-gt-obd-reference
    (github.com/anohman77-hub/etron-gt-obd-reference, CC BY 4.0), garagediag, idrive7_dpf_app, owis, hacs_gm_ultium
    and saab-j2534-sniffer (all MIT). `docs/code-sources.md` names them with their commit. A list for BMW without a
    licence that GitHub recognises (bmwGxx) was looked at and not used. No values were taken from these sources.
17. **Control unit addresses (2026-12-23).** 60 more addresses. As before only the address and the name of the unit
    are taken, not the layout or the wording; for the Saab 9-3 also which identifier of service 1A holds which
    entry. New sources: 27 repositories on the Saab 9-3 by John Sanderson (github.com/jbsanderson92), which had no
    licence at first and are under MIT since 2026-12-22, after we asked in an issue there; nothing was taken before
    that. Nine of them were used, each LICENSE file was read at the commit named in `docs/code-sources.md`. Also
    mme-record and sprinter-wwh-obd (MIT), x290-body-can (map and recording CC BY 4.0) and the car files of the
    Esco EV OBD Scanner by Esa Pelttari (CC BY 4.0, named in `data/ecus/opel.csv` and `docs/code-sources.md`).
18. **Recalls per model generation (2026-12-23).** `data/recalls` rests on two official sources. RDW, the Dutch vehicle
    authority: five data sets, all named as CC0 1.0 on data.overheid.nl. NHTSA: the flat files of all recalls; the
    same data is published as "Recalls Data" on data.transportation.gov with the licence "Public Domain U.S.
    Government", its fields include the summary of the defect, of which the app shows an excerpt. Naming the source
    is not asked for, the app does it anyway. To find the years of a Dutch recall, the generator asks the register
    for make, trade name and year of a sample of the cars concerned. The number plates stay in the memory of the
    generator while it runs; only counts are written, and neither they nor any plate are in the repository. Not used:
    the recall pages of the German KBA, of the EU (Safety Gate) and of the British DVSA, for which no free licence
    for the data was found, and NHTSA's complaints for this purpose.

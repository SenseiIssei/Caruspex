# Sources for fault codes, control units and live values

Date of the last look: 2026-12-28. This page lists every source that was looked at for manufacturer codes (P1, P30 to P33, C1, C2, B1, B2, U1, U2), generic codes, control unit addresses and live value packs: what it holds, under which terms, and whether Caruspex uses it. The binding rules are in [legal-review.md](legal-review.md).

## Rules

- Only free sources: public domain, CC0, CC BY, CC BY-SA (kept apart, with licence and origin) and MIT. No GPL lists, no paid databases, no text from forums, workshop manuals or standards.
- From a source comes only the fact: which code stands for which part and fault. The texts are Caruspex's own, put together from phrases in all 18 languages.
- A code is **confirmed** when two independent sources give the same meaning: two bulletins with their own number from different months, or a bulletin and one of GM's OBD documents. A revision of a bulletin, or the same bulletin filed once per brand, counts once. Everything else is **single**, and the app says "Meaning from one source".
- Nothing here was tried on a car. The bulletins and documents are for the US market; on a car for another market a maker may use a code differently.

## Used

| Source | Terms | Content and years | Used for |
|---|---|---|---|
| [NHTSA manufacturer communications](https://static.nhtsa.gov/odi/ffdd/tsbs/TSBS_RECEIVED_2025-2026.zip), data set `TSBS_RECEIVED_*` | US government data, public domain | About 262,000 bulletins from 1995 to 2026, new ones every day. Summary, make, model, model year, number, date. New since the last import: the file 2025 to 2026 | Manufacturer codes of 20 families, fault numbers of BMW and Mini |
| [NHTSA, full bulletins](https://static.nhtsa.gov/odi/tsbs/) (PDF) | Published by the authority, written by the makers. Facts only, no wording | One PDF per bulletin, mostly from 2013 on. 1,092 were read in the first three imports and 1,635 in the fourth (some of them a second time), where the summary names a code without its meaning. 325 were not found at the address the pattern gives | Manufacturer codes, meaning and failure type |
| [GM OBD documents](https://gsi.ext.gm.com/gmspo/mode6/) (PDF) | Published by GM for the emission rules, free to read, copyright GM. Facts only, no wording | Model years 1995 to 2025, one document per engine, gearbox or hybrid group. Read: 16 in the third import, 172 files of the years 2002, 2006, 2012, 2015, 2018, 2020, 2021, 2023 and 2024 in the fifth (some of them a second time). Six files of 2006 are about Saab's own engines and gearboxes, a seventh (2006TRANS3A) about the automatic gearbox of the 9-3 2.8 V6. The document "Toyota Prizm/Vibe" (model years 1996 to 2003, written by Toyota for the Toyota built Chevrolet Prizm and Pontiac Vibe) was read in 2026-12: its table of codes and its list of monitors | Manufacturer codes of GM, Saab and Toyota (19 codes from the Prizm/Vibe document), and what the tests 01 to 06 of an oxygen sensor are ("GM CAN mode $06 data", rev1). All documents together count as one source |
| [NHTSA, papers of recalls and investigations](https://static.nhtsa.gov/odi/inv/) (PDF) | Published by the authority, written by the makers for it. Facts only, no wording | A maker's answer to an investigation can hold its own list of codes. The largest one is Ford's in PE13-003 (`INRD-PE13003-57065P.PDF`), a list of about 900 codes of engine and gearbox. Others of Ford: airbag codes (EA10-001), power steering (PE12-017), 12 V battery (PE24-002), brakes (19V-904), overheated gearbox (PE18-007) | Manufacturer codes of Ford, and single codes of Chrysler, GM, Honda and Fiat |
| [OBDex](https://github.com/foerbsnavi/OBDex) | CC0 1.0 | Generic codes only, no manufacturer codes. Unchanged since the last import (commit 9ba1ffa, 2026-11-07) | Generic codes (SAE J2012 numbering) |
| [OBDb](https://github.com/OBDb) | CC BY-SA 4.0, kept apart with its licence | Control unit addresses and live values per model, no fault codes | Control units (addresses as facts), value packs |
| Californian rules for OBD (13 CCR 2195 ff., table 4) and [zeloscloud/zelos-extension-obd](https://github.com/zeloscloud/zelos-extension-obd) | Law; MIT | Freeze frames and test counters of cars that send emission data over UDS only (SAE J1979-2): the requests from the law, the layout of the answers from the project | Facts only. The layout has one source, and that is a simulation: an answer that does not add up byte by byte is not shown. The list of codes with counters (19 1A) follows a test of [driftregion/iso14229](https://github.com/driftregion/iso14229) (MIT) |
| UN Regulation 49, annex 9B (OJ L 171, 24.6.2013), [sprinter-wwh-obd](https://github.com/CzarofAK/sprinter-wwh-obd) and [python-udsoncan](https://github.com/pylessard/python-udsoncan) | Law; MIT; MIT | The fault classes A, B1, B2 and C of WWH-OBD and what they mean (law), where severity and failure type stand in the list of codes (Sprinter, udsoncan), which bit is which class (udsoncan) | Facts only, sentences written here. The bits have one source. A car that answers `22 F810` with 01 speaks SAE J1979-2: there the Californian rules ask for all codes with the bit of class A, so no class is shown |
| [OBDb/SAEJ1979](https://github.com/OBDb/SAEJ1979) and [JiapengLi/dbc](https://github.com/JiapengLi/dbc) | CC BY-SA 4.0; MIT | Position and scale of the battery values of electric cars, PIDs B2 to D2; the bits that announce a value | Facts only, where both agree. PID B5 (battery current) is left out: they differ by 1600 A. D2 is not in JiapengLi/dbc; [eigger/espcomponents](https://github.com/eigger/espcomponents) (MIT) has it, and Regulation (EU) 2025/1707 gives the same resolution. Both lists copy the same standard, so they rule out slips, not a wrong reading of it: no recorded answer of a car was found except for B2. The whole table was compared with both lists on 2026-12-29: PIDs 70 and 71 announce the three values of turbocharger A before those of B, 9B announces its level in bit 3, and OBDb names FFFF as "no value" for the NOx sensors (83, A1) |
| [opendbc](https://github.com/commaai/opendbc) | MIT | CAN signals per make | Control units, value packs |
| [OVMS](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3), [evDash](https://github.com/nickn17/evDash) | MIT | Battery values of electric cars | Value packs, control units. Not the BMW i3 files of OVMS: by their own README they come from a GPL-3.0 project |
| [open-ariya](https://github.com/natwilson/open-ariya) | CC BY-SA 4.0 | The control units of a 2024 Nissan Ariya with their answer ids, and what they can be asked; since commit 58aa0ccce1 also the rear inverter of a 2023 one with all-wheel drive | Control units (names and addresses as facts) |
| [Rogue-t33-obd-decode](https://github.com/Bronzorg/Rogue-t33-obd-decode) (c1b4042d67), [pdk-3000-tool](https://github.com/brstic/pdk-3000-tool) (a21b4e29) | MIT | The control units of one Nissan Rogue of 2026, read on the car; the ids of the PDK gearbox in the Porsche Panamera 970 | Control units |
| [renault-5-e-tech-obd](https://github.com/bchaintreuil/renault-5-e-tech-obd) (33f8546bb096) | Data CC BY-SA 4.0, scripts MIT | The control units of one Renault 5 E-Tech of 2026, read by the author | Control units (addresses and what they are, as facts) |
| [ObdGraphsGiulia](https://github.com/simieng/ObdGraphsGiulia) (7500499), a fork of [ObdGraphs](https://github.com/tzebrowski/ObdGraphs) | Apache 2.0, no NOTICE file | A profile for the Alfa Romeo Giulia and Stelvio Quadrifoglio | Control units (one address and its name as a fact, no code) |
| [car-whisperer](https://github.com/ryancoxrbc/car-whisperer) (0f072e79) | MIT | A Fiat Grande Punto 1.4 read by its owner: which 29-bit addresses answer | Control units (one address as a fact, no code) |
| [Volvo, description of the diagnosis for Mode 06](https://cdn.volvotechinfo.com/resources/mode06/MY05-07B5254T-S40V50C70C30.pdf) (PDF) | Published by Volvo, free to read, copyright Volvo. Facts only, no wording | S40, V50, C30 and C70 with the engine B5254T, model years 2005 to 2007 | One code (P1646) |
| [polestar4-doip](https://github.com/kylegordon/polestar4-doip) (34bbb2d), [ex-30-driver-display](https://github.com/ifmeidan/ex-30-driver-display) (880b195), [volvo-v60-can](https://github.com/samuelviklund/volvo-v60-can) (87808cb), [volvo-sensus-lab](https://github.com/sanchoo1/volvo-sensus-lab) (d774f7f); [polestar-diag](https://github.com/martti/polestar-diag) (3d8bfb0) | MIT; polestar-diag MPL-2.0 | The control units of one Polestar 4 and one Polestar 2, the ids of an EX30, the two CAN buses of a V60 of 2012 | Control units (addresses, what they are and on which bus, as facts; no code, no text) |
| [etnga-obd](https://github.com/kezarjg/etnga-obd) | Documentation CC BY 4.0, scripts MIT | The control units of the Toyota bZ4X and Subaru Solterra | Control units (names and addresses as facts) |
| [CAN_DBC_6thGenMazda](https://github.com/berumiya/CAN_DBC_6thGenMazda) (3f54198ed2d2), [mx5-can-analysis](https://github.com/mainbrain-mk/mx5-can-analysis) (862b04acee4c) | CC BY 4.0 | The CAN messages of the Mazda MX-5 ND, among them the diagnosis of its control units, and its second CAN on pins 3 and 11. The list of community values in the second one is not used: a part of it has no licence | Control units (addresses and short names as facts) |
| [mitsu](https://github.com/kuldar/mitsu) (51f2f129a791), [openpilot-mitsubishi](https://github.com/esperancija/openpilot-mitsubishi) (bdc26fc168f2) | MIT | The body unit of a petrol Mitsubishi Outlander of 2014/2015; which CAN ids an Outlander of 2016 sends by itself | One control unit address and two ids the search leaves out, as facts, no code |
| [mitsubishi-outlander-phev-can-logs](https://github.com/projectgus/mitsubishi-outlander-phev-can-logs) (6ec74e0987df) | CC0 1.0 | Recordings of the CAN on the diagnostic socket of a Mitsubishi Outlander PHEV of 2019 | The same two ids and how often they are sent. The recordings are not in the program |
| [Pleiades](https://github.com/briancorbin/pleiades) (87b82ff3) | MIT | The control units of one Subaru Forester Wilderness of 2022, read by its owner | Control units (addresses and the names the units give themselves, as facts, no code). Its fault code list was not used |
| [etron-gt-obd-reference](https://github.com/anohman77-hub/etron-gt-obd-reference), commit 42d95bb | CC BY 4.0 | The control units of one Audi e-tron GT of 2022, read by its author | Control units (addresses and what they are, as facts) |
| [garagediag](https://github.com/tooming/garagediag) (1f824bc0d9), [idrive7_dpf_app](https://github.com/sas46/idrive7_dpf_app) (b3d6bb3f9e), [f10-dashboard](https://github.com/Vladimir3261/f10-dashboard) (3e911e740f), [owis](https://github.com/brstic/owis) (f67827f2), [hacs_gm_ultium](https://github.com/Coldarn/hacs_gm_ultium), [saab-j2534-sniffer](https://github.com/oamne/saab-j2534-sniffer) (abbfb83) | MIT | BMW E39 and E87 on the K-line, BMW units by address, a recorded scan of a Panamera 970, GM Ultium, a recording of a Saab 9-3 | Control units |
| John Sanderson's reference for the Saab 9-3: [openLAN93ng](https://github.com/jbsanderson92/openLAN93ng) (8d74b22), [openCIM](https://github.com/jbsanderson92/openCIM) (9dcd439), [openTCM](https://github.com/jbsanderson92/openTCM) (820ac2d), [openTCS](https://github.com/jbsanderson92/openTCS) (4666728), [openEHPS](https://github.com/jbsanderson92/openEHPS) (ee8c634), [openAHL](https://github.com/jbsanderson92/openAHL) (3d0bcf2), [openRDCM](https://github.com/jbsanderson92/openRDCM) (d0f16a8), [openEHU](https://github.com/jbsanderson92/openEHU) (191f850), [openICM2](https://github.com/jbsanderson92/openICM2) (f6c92da), [openSTC](https://github.com/jbsanderson92/openSTC) (2c81787) | MIT, Copyright (c) 2026 John Sanderson. He put all 27 repositories under MIT on 2026-12-22, after we asked | Every bus and control unit of the Saab 9-3 of 2003 to 2011, from recordings and from the firmware of the units | Control units (addresses and names) and the identifiers of service 1A |
| [saab-j2534-nano-probe](https://github.com/Antonie-w/saab-j2534-nano-probe) (684dbc7) | MIT, Copyright (c) 2026 Antonie-w | A Saab 9-3 asked over pin 1 | That the column module answers there (241 and 641) |
| [EscoEvObdScanner](https://github.com/EsaHub/EscoEvObdScanner) (722f12c203): "Esco EV OBD Scanner car files by Esa Pelttari"; [x290-body-can](https://github.com/rene-o/x290-body-can) (9b29fb6694e4) | CC BY 4.0 (the car files, the map and the recording) | A Mokka-e of 2023; a Citroën Jumper of 2018 | Control units (five addresses) |
| [mme-record](https://github.com/sillygoose/mme-record) (3bfad3763d59), [nepeat](https://github.com/nepeat/nepeat) (4ba16b7c434a), [sprinter-wwh-obd](https://github.com/CzarofAK/sprinter-wwh-obd) (0973dd783121) | MIT | The control units of a Ford Mustang Mach-E; those of a Ford Fusion Energi of 2018 and on which pair of the socket they sit; a Mercedes Sprinter W907 | Control units |
| [nomad-dash](https://github.com/Fosinator/nomad-dash) (baff971030fa), [w246-diagnostics](https://github.com/dev1bms/w246-diagnostics) (b6fdc4c8e4ba) | Apache 2.0; MIT | A Mercedes Sprinter W906 of 2015: six units answered between 700 and 7FF, four of them one id above the request (784 on 785, 788 on 789, 792 on 793, 796 on 797), and nothing below 700 may be asked; a B-Class W246 of 2018: the fuel pump on 7EB | Control units, and the sweep that hears any answer. Facts only, no code |
| [id3esp32obd2](https://github.com/codingABI/id3esp32obd2) | BSD-2-Clause | What a small display asks a VW ID.3 | Control units (two addresses) |
| [model3dbc](https://github.com/joshwardell/model3dbc) | MIT | Tesla Model 3 and Y | Value pack |
| [TeslaCanBusInspector](https://github.com/hanswolff/TeslaCanBusInspector) (fa5f0d02af04), [PiCanScanMyTesla](https://github.com/jetpax/PiCanScanMyTesla) (4e7f0e79fcdf) | MIT | Battery messages of the Tesla Model S and X, the second read from a battery on the bench | Value pack for listening, together with OVMS |
| [ssm-logger](https://github.com/kieranwood/ssm-logger) (7413739a) | MIT | Signals one Subaru Forester of 2012 sends at the OBD socket, worked out by the author on the car | Value pack for listening. Only `can/forester-2012.dbc`; the value lists of the program itself come from elsewhere and were not used |
| [esp32-jimny](https://github.com/mcdzim/esp32-jimny) (ec006b4b) | MIT | Values of one Suzuki Jimny with automatic gearbox (made in India), worked out by its owner on the car | Value pack: voltage, engine speed, road speed, coolant and gear. What the source itself calls preliminary was left out |
| [ev-obd-pids](https://github.com/Iternio-Planning-AB/ev-obd-pids) | Apache 2.0 | A Mazda 6e of 2026, measured by the author of the profile, and the Honda e:Ny1 | Value packs |
| [GiuliaAndStelvioDPFMonitor](https://github.com/dixtone/GiuliaAndStelvioDPFMonitor) | MIT | Engine, tires and service of the Alfa Romeo Giulia and Stelvio | Two value packs |
| [Esco EV OBD Scanner](https://github.com/EsaHub/EscoEvObdScanner) | Car files CC BY 4.0, program MIT | Battery, motor and charger of an Opel Mokka-e of 2023, measured by the author | Value pack |
| [Audi e-tron GT OBD reference](https://github.com/anohman77-hub/etron-gt-obd-reference) | CC BY 4.0 | Battery and suspension of an Audi e-tron GT of 2022, measured by the author | Value pack |
| A user's measurement on one car, [Caruspex issue 119](https://github.com/SenseiIssei/Caruspex/issues/119) | Facts measured by the reporter on their own car and given to the project in the issue | A BMW i4 G26 on 2026-12-13: values of the high voltage battery (E54D, E5C7, E545, E553, E554, DDC0, AC93, A860) and the odometer (2540 of the KOMBI), checked against what the car showed. Not confirmed on any other car. E5CE (not the state of charge the car shows) and E561 (scale unclear) are left out | Value pack bmw-gen5-i4 |
| Vehicle register of Spain, MATRABA microdata of the Dirección General de Tráfico: [new registrations](https://datos.gob.es/es/catalogo/e00003801-microdatos-de-matriculaciones-de-vehiculos-mensual), [changes of owner](https://datos.gob.es/es/catalogo/e00003801-microdatos-de-transferencias-de-vehiculos-mensual) | CC BY 4.0 by both entries, looked up 2026-12-23. "Origen de los datos: Dirección General de Tráfico (DGT)" | 1.75 million entries: new registrations of eight months from March 2025 to October 2026, changes of owner of October 2026. Brand and the first ten characters of the VIN | Which brand belongs to five maker codes, no rows of single cars |
| [obfcm](https://github.com/Anush-aj/obfcm) (3f1ab87), [telemetry-obd](https://github.com/thatlarrypearson/telemetry-obd) (450671b) and [Subaru bulletin 09-79-21](https://static.nhtsa.gov/odi/tsbs/2021/MC-10201791-0001.pdf) | MIT, MIT, facts only | Service 09 InfoType 17, distance and fuel since the car was new: a recording of a 2020 Ford E-350 with what the scan tool showed, a second decoder with the same order and width, the scaling. The number of items in front was added to the recording by the author of obfcm, so both forms are read. The values obfcm copied from a forum are not used | Lifetime values, shown as unconfirmed: one car, not from the EU |

## Usable, not used yet

| Source | Terms | What is in it | What is missing |
|---|---|---|---|
| NHTSA bulletins, what is left | as above | Codes that a bulletin only names, without a meaning: about 320 with Ford (the bulletins give symptoms and build dates), about 75 with Jaguar and Land Rover, 18 with Saab, 22 with Isuzu, 8 with Suzuki | A source that says what they mean. The bulletins at hand were read and do not. GM bulletins that also list Saab, Isuzu or Suzuki stay with GM |
| GM OBD documents, the other years | as above | The server lists 853 files; about 660 were not read: 1995 to 2001, 2003 to 2005, 2007 to 2011, 2013, 2014, 2016, 2017, 2019 and most of 2025. (The "about 100" this page named before was wrong.) Every year read brought some codes that only it has, between 28 and 313 | Reading the tables of those years. The nine files of 2022 that were tried are scans without text |
| GM and Saab codes left out | as above | 94 codes of GM the documents name: the table cells do not show which code belongs to which name, the name is missing, or two documents contradict each other (P1431 to P1433, P1514, P1780, P1791 to P1797, P1831 to P1834, P1A07, U250F) | A document that says it clearly |
| Values of the Nissan Ariya in open-ariya | CC BY-SA 4.0 | 88 values that OBDb does not have, with scale and how sure the author is | How many bytes a value has. The source gives that for a handful only, and a formula on a guessed length is worse than none |
| Values of the Toyota bZ4X in OVMS and etnga-obd | MIT, CC BY 4.0 | 10 values OBDb does not have: 8 states (shift position, drive mode, charging) and 2 temperatures | Packs that can show a state as text |
| [NHTSA complaints](https://static.nhtsa.gov/odi/ffdd/cmpl/) | US government data, public domain | What owners report: make, model, year, component, free text | Planned as PLAN 24.1. Counting only, no text, place or VIN is taken over |
| Subaru bulletin 09-79-21, service 09 InfoTypes 16, 18 and 19 | Facts only | What they hold: ignition cycles and run times, energy, driving times | Where each value stands in the answer. A recording next to what a scan tool shows would settle it; `caruspex_cli lifetime` prints the bytes. For the values of plug-in hybrids (electric distance, grid energy) no free source even gives the InfoType |

## Not usable

| Source | Why |
|---|---|
| Ford OBD summaries (fordservicecontent.com) | The server refuses automated downloads (403). That is respected, no detour. Many of their codes are in the papers Ford gave to NHTSA, see above |
| GPL scan tools and their code lists | Licence does not fit |
| Battery-Emulator | GPL: not used as a source for the BMW values, also not for their layout |
| Code lists on GitHub without a licence | No right to use them |
| Forums, workshop manuals, paid code databases | Copyright or database right |
| SAE J2012, ISO 15031-6, SAE J1979-2, ISO 27145 | Paid standards, their text is protected |
| Wikidata | No property for fault codes |
| EU type approval rules (Regulation (EU) 2017/1151) | Ask for codes in the standard format, but list no meanings |
| Volvo bulletins at NHTSA | Mostly trucks; the few codes of cars are in, trucks are left out |
| Opel, Renault, Dacia, Peugeot, Citroën | No free source found. Not sold in the USA, so there are no bulletins; GM's documents do not hold for Opel cars. The only exception are two codes of the Ampera, which a bulletin names together with the Chevrolet Volt |

## BMW and Mini

BMW does not print P, B, C or U codes in its bulletins, but the six digit numbers of its own fault memory, such as 20A508. Newer cars report exactly these numbers over UDS, so they have a table of their own: [bmw_numbers.csv](../tools/dtc/bmw_numbers.csv), 1,262 numbers from 586 bulletins at NHTSA, 172 confirmed and 1,090 from one source. Every number was found in the bulletin it names and read against its wording. 745 of them came in on 2026-12-22, 26 on 2026-12-28, 92 on 2026-12-31 from a full text search of 1,755 older bulletins (2017 to 2024). The files of 2012 to 2016 have names that cannot be derived, so those bulletins were not read.

- They hold for control units that speak UDS, roughly from the F series on. The units of the older E series on the K-line use other numbers, those are not looked up here.
- A bulletin for BMW and the same one for Mini count as one source. Fourteen numbers are "single" for that reason.
- No bulletin gives one number two meanings, so the number alone finds its row. The table also names the control unit where the bulletin does, for checking.
- A number that is not in the table still says that the workshop software ISTA describes it.

## Five digit numbers of older VW, Audi, Seat and Skoda

Older units report numbers such as 00955 instead of P codes. Their texts are in `crates/caruspex-data/src/vag_faults.rs`. On 2026-12-30 the summaries of all NHTSA bulletins for Volkswagen, Audi and Bentley (1995 to 2026) were searched for numbers without a text; thirteen came in, each from one bulletin:

| Number | Bulletin | Number | Bulletin |
|---|---|---|---|
| 00165 | 10122802 | 00956 | 10239399 |
| 00166 | 10123911 | 01315 | 10121289 |
| 00194 | 10238598 | 02543 | 10122626 |
| 00297 | 606769 | 02660 | 10239399 |
| 00456 | 10120042 | 03073 | 10124514 |
| 00955 | 10239399 | 03159 | 10122419 |
| | | 03703 | 10123933 |

No bulletin for these makes explains 00493, 01826, P1588, P3007, P3101 or P3103. 00493 and 01826 of the brake unit are shown with their commonly known meaning and the note "Unconfirmed: no source found", the four others without a meaning. Numbers a bulletin names without a meaning stay out, and so do those of headlights, suspension and driver assistance.

## Causes by the kind of fault

A code without help of its own gets the usual causes of its kind of fault: a short circuit to ground, a silent control unit, a value that makes no sense, and so on. The kind comes from the words of the description or from the failure type (SAE J2012-DA) or FMI (SAE J1939-73) sent along. These lines are written for Caruspex, hold for any car and are in `crates/caruspex-data/src/dtc/help.rs`. They say nothing about one code, and the app says so below them.

## Where each row is checked again

Every row of [brand_codes.csv](../tools/dtc/brand_codes.csv) and of [bmw_numbers.csv](../tools/dtc/bmw_numbers.csv) names up to four sources in its last column: the NHTSA number of a bulletin, or `GM-` and the number of the OBD document (the files of 2002 and 2006 have no number, there it is the year and the file name, such as `GM-2006FILE7`), or the number of a paper of a recall or an investigation. One code of Volvo names `VOLVO-` and the document in the table above. The bulletin behind a number is at `https://static.nhtsa.gov/odi/tsbs/<year>/MC-<number>-0001.pdf` or `-9999.pdf`; the year in the address is mostly the one the authority received it in. For bulletins handed in years later it is the year on the bulletin (10158293 of 2017, received in 2019).

Two things to know when checking:

- A bulletin often writes a body, chassis or network code with a failure type byte, such as B1560-13. Caruspex reads that byte from the car and shows it apart, so the row names only the part.
- The VAG family also rests on bulletins from Bentley, Lamborghini and Porsche, whose cars share control units with Audi and Volkswagen. Porsche also has a family of its own. A Porsche car only gets what a Porsche bulletin names, nothing is taken over from VAG.

## Numbers

Manufacturer codes per family: before 2026-12-10, after the first three imports (release 0.26.0) and now, after the fourth one, which read the full bulletins of the known makes and added Suzuki, Saab and Isuzu, the fifth one, which read more of GM's OBD documents, the sixth and seventh ones of 2026-12-11, which went through the makes one by one, and the eighth of 2026-12-14, the second round of that check. The numbers of BMW are counted apart, see above. "Own" are the codes written out in `tools/dtc/brands.py`.

| Family | Before | 0.26.0 | Now | Own | Confirmed in 0.26.0 | Confirmed now | Single now |
|---|---|---|---|---|---|---|---|
| VAG (VW, Audi, Seat, Skoda) | 64 | 235 | 668 | 53 | 57 | 134 | 481 |
| BMW/Mini | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Mercedes-Benz/Smart | 3 | 59 | 166 | 1 | 12 | 17 | 148 |
| Ford | 109 | 122 | 340 | 37 | 18 | 32 | 271 |
| Mazda | 4 | 37 | 78 | 1 | 22 | 34 | 43 |
| GM | 39 | 904 | 2858 | 39 | 11 | 41 | 2778 |
| Opel/Vauxhall | 0 | 0 | 2 | 0 | 0 | 0 | 2 |
| Toyota/Lexus | 38 | 95 | 169 | 28 | 33 | 37 | 104 |
| Honda/Acura | 58 | 68 | 91 | 26 | 17 | 18 | 47 |
| Nissan/Infiniti | 81 | 132 | 245 | 44 | 17 | 40 | 161 |
| Hyundai/Kia | 17 | 58 | 252 | 7 | 28 | 83 | 162 |
| Renault/Dacia | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Peugeot/Citroën | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Fiat/Alfa Romeo | 47 | 74 | 103 | 0 | 39 | 41 | 62 |
| Chrysler/Dodge/Jeep/Ram | 239 | 425 | 668 | 0 | 335 | 368 | 300 |
| Volvo | 0 | 4 | 104 | 0 | 1 | 0 | 104 |
| Subaru | 16 | 35 | 87 | 8 | 4 | 14 | 65 |
| Mitsubishi | 7 | 14 | 529 | 5 | 1 | 12 | 512 |
| Porsche | 0 | 91 | 206 | 0 | 9 | 31 | 175 |
| Jaguar/Land Rover | 0 | 59 | 66 | 0 | 14 | 16 | 50 |
| Suzuki | 0 | 0 | 8 | 0 | 0 | 0 | 8 |
| Saab | 0 | 0 | 101 | 0 | 0 | 0 | 101 |
| Isuzu | 0 | 0 | 10 | 0 | 0 | 0 | 10 |
| Maserati | 0 | 0 | 60 | 0 | 0 | 2 | 58 |
| **Total** | **722** | **2412** | **6811** | **249** | **618** | **920** | **5642** |

Maserati is new since 2026-12-23: 60 codes from 34 bulletins about the Ghibli, Levante, Quattroporte, Grecale, GranTurismo and MC20. The codes of Chrysler, Dodge, Jeep and Ram do not count for it as a whole, because some differ: C10D0 is the control unit of the parking brake at Maserati and the switched off parking brake at Chrysler. P2A18 and P2A19 have a general meaning that the bulletins contradict; there the Maserati text comes first. B0100, B0114 and B0115 are airbag faults, where the general table only says that they may be. The three airbag codes and the two of the limited slip differential were read for the MC20 only.

### Marked as unconfirmed

Nothing that is only without a source is removed. The app, the reports and the command line mark it instead:

- 119 of the 249 written-out codes of `tools/dtc/brands.py` say "Unconfirmed: no source found" (VAG 41, Nissan 26, Honda 18, Ford 9, Subaru 7, Hyundai 6, Mitsubishi 5, Toyota 3, GM 2, Mazda 1, Mercedes 1). On 2026-12-23 45 codes left the list: 43 of Ford and 2 of VAG got a source, see [below](#new-codes-of-ford-and-codes-that-had-no-source-2026-12-23). Each was searched in the bulletins of its makes, in GM's documents and in the free lists above; lists without a stated origin did not count. The list is `tools/dtc/unconfirmed.csv`. A code leaves it when a source is found or goes when one shows it wrong.
- 4 addresses of BMW's E series on the K-line say "address unconfirmed": 32, A4, 00 and 72 of DS2. The other eight of DS2 and the four of KWP2000 (01, 00, 72, 64) answered the author of [garagediag](https://github.com/tooming/garagediag) (MIT) on a 523i E39 of 1998 and an E87 of 2005. The same author calls 63 of the E87 the steering column module, Caruspex the head unit; which one is right on which car is open.
- 139 of 1,280 OBDb packs say that OBDb has no recorded answer of a car of their model years. The mark goes by the years of OBDb's test cases; a pack whose years have test cases can still have values that no recording shows.
- Hyundai C1606 names the front camera now, as its two bulletins do; the earlier text (software of the steering unit) had no source.


### Codes whose meaning depends on the model line

Some makers use one number for different faults, depending on the car or on the control unit that stores it. The code alone cannot tell which one is meant. The table row keeps the meaning of its own sources, and [variants.csv](../tools/dtc/variants.csv) adds a note in brackets after the text: which cars that meaning was read for, and what the same number means elsewhere. The app, the reports, the command line and the lexicon show it.

Some cars carry the badge of one maker and come from another: the Subaru Trezia, the Toyota Supra of 2019, the Ford Ka of 2008, the Nissan Primastar and NV300, the Mercedes Citan, the Fiat Fullback, the Vauxhall Monaro, the Honda Crossroad of 1993 and many more, 229 models in all (`BUILT_BY_OTHERS` in `crates/caruspex-vehicles/src/rebadged.rs`). They get the standard meanings only and no address list of the badge. This goes by the origin of the cars, which the catalog or the Wikipedia article on the twin names; no source says which codes they store. A car stays with its badge when a bulletin or a recording behind the family's own list names it: the Acura ZDX and Honda Prologue, the Toyota GR86, the Infiniti Q30, the Dodge Hornet and the Ram ProMaster City, for example. It needs the model: while only the brand is known, the texts of the badge still appear.

- Porsche P17D0: clutch 2 slips too much on the Macan 95B (11035909), hydraulic gear selection on the Panamera 970 of 2010 to 2016 (10120619).
- Toyota and GM P1400: GM's document about the Chevrolet Prizm and the Pontiac Vibe, which Toyota engineered, has the sub throttle position sensor under this number. The Vibe is a GM car by its VIN, so both families carry the note.
- Toyota P1605: knock control module in the same document, something else on the Tundra, Sequoia and Camry (10132332, 10143946).
- Toyota P3004: another meaning on hybrids from 2016 (10247795, 10247796) than on the Prius of 2010 to 2014 and the Prius v of 2012 to 2014 (10092981, 10109596).
- Nissan C258E: in the driver assistance of the Ariya (10246446) and in the radar control unit of the Infiniti QX60 (11033024).
- Chrysler C2210: overheated control unit of the electric power steering (10128936 and three more), but a Hall sensor in the all-wheel drive control unit of the Jeep Renegade 2015 to 2017 and the Fiat 500X 2016 to 2017 (10216321).
- Chrysler P1634 needs no note: three older versions of the bulletins for the Ram ProMaster City (10148984, 10159947, 10138937) print the text of P1720 behind it, the latest one (10224741, August 2017) corrects it to the watchdog of the transmission control unit, as on the other cars.

**Truck makers with the name of a car brand.** Volvo Trucks and Renault Trucks are companies of their own. They get neither the texts nor the address lists of the Volvo and Renault cars, only the standard meanings (`TRUCK_MAKERS` in `crates/caruspex-data/src/dtc/mod.rs`). VINs that start with VF6 stand on trucks and on vans of Renault, so there the texts of Renault appear only once the model is chosen. None of this was tested on a truck.

**Codes read for some cars only.** Where the sources of a family name only a few model lines, the app adds them behind the text: "documented for: Verona 2005". The list is [scopes.csv](../tools/dtc/scopes.csv), so far for Suzuki, Mitsubishi and Volvo. Models and years come from the entries of the cited bulletins in NHTSA's data set, so they carry their US names: the Mirage is the Space Star in Europe, the Outlander Sport the ASX. On another car of the brand the code may well mean the same; nobody has read it there.

Read again on the way: Jaguar/Land Rover B14AD is the touch screen, as its bulletin (10142161) says, and Hyundai C1604 is filed under the chassis, not under the steering. None of this was tested on a car.

### What the checks of the 25 brands brought and corrected, 2026-12-28

Every brand was gone through once more. I read each finding in its source again before changing a row.

**Wrong meanings:**

- Subaru B2A16 is the matching of the keys between the telematics unit and the immobiliser, not a key that is not recognised.
- Nissan P1726 is the electronic throttle control and has nothing to do with the gearbox. C1B01 says that the calibration of the front camera was not completed, not that the camera is misaligned.
- Nissan P1278 and P1279 are the air-fuel ratio sensor of bank 1 and its change from rich to lean and from lean to rich. P1448 names the vent valve only; that it stays open has no source.
- Mazda U2500: the camera is heard and reports an error itself, so it is no lost connection.
- Isuzu P1340 comes from the ion sensing module, which tells the cylinders apart. The help text of P1441 is gone, because the bulletins do not say that a large leak is meant.
- Saab P1451 to P1453 and P1491 to P1493 are the tank pressure sensor. The help text about the purge valve is gone.
- GM P148A to P148C are the signal of the cooling fan, not a fan with a number. P13F6 and P1098 are about learning the end stops of the bypass valve. P149F is the resistance of the reductant pump, C0131 any fault of the brake pressure sensor.
- Chrysler C220C is an internal fault of the suspension control unit. C140A names the motor of the transfer case only; the open circuit comes from the failure type byte, which the app shows apart.
- Honda P1890 is the speed control of the CVT, Ford B1082 a flap motor on the right (not said to be the one for the temperature), Porsche P1023, P1026 and P1031 the fuel pressure (not said to be the one in the rail), Porsche U19B2 the drive of a charging flap, Volvo B1B36 and B1B40 the outer parking sensors at the front.

**What counts as confirmed.** A code was confirmed when two bulletins with their own numbers and different months gave the same meaning. Makers also file one text again under a new number. A program now compared the short texts of the sources of every confirmed code. Sources that agree by 90 percent or more count as one notice; the pairs between 85 and 90 percent I read by hand. Each source must also state the meaning and not only the number. 86 codes and 13 numbers of BMW are "from one source" now. 29 codes and 2 numbers of BMW stay confirmed with a better second source, and 4 codes and 10 numbers of BMW are confirmed for the first time. No meaning changed by this.

**New:** 37 codes (Volvo 20, GM 9, Mitsubishi 7, Toyota 1) and 23 numbers of BMW.

- 19 of the Volvo codes give the effect only, because the bulletins do not name the cause or the part; the text says so. 17 of them come from one bulletin about the EX60 (11039031). The last one, P1646, is from Volvo's own document in the table above.
- The Mitsubishi codes were read from the pages as pictures. Eight more are left out, because their tables give no clear meaning.

**Unconfirmed now:** Nissan P1122, P1444, P1490, P1610, P1614, P1705, P1716 and P1777 stand in bulletins only as a number. For Ford C1165 and C1175 a bulletin (10019009) names a rear wheel speed sensor, but no free source says which side belongs to which code.

None of this was tested on a car.

### Check of the existing codes and new bulletins, 2026-12-28

A random sample of 200 manufacturer codes was read next to the passage of its source. No meaning was wrong. After that a program compared all 6,508 rows of the brand table with their sources, and every row whose words did not clearly match was looked at by eye. The full text of 225 bulletins was fetched for this, because only the summary had been at hand; 10 old ones are no longer to be found, there the summary gives the meaning. The 1,144 numbers of BMW went the same way, and the 7,985 generic codes were compared with OBDex. No meaning was wrong there either.

- 20 texts were too general, so that two codes for different parts read the same. They name the part now: the radar sensors at the rear side (GM U1150, U1151, U1366, U1367), the two temperature sensors in the control module of the particulate matter sensor (GM P142C to P142F), the front and rear HVAC display (GM U2209, U220A), the CAN bus of the gateway that is off (GM U1005, U2413 to U2415), the rear switch banks (Chrysler U1122, U1123), the front parking sensors (VAG B15EC) and the device on the optical data bus (VAG U10CA, U10CC, U10CF).
- Nissan U111B and U111D stay without a side on purpose: the bulletins contradict each other about left and right (10192633, 10091449).
- What this check cannot see: a mistake in the source itself, and a number that means something else on another model.
- 236 bulletins of car makers have come to the NHTSA since the round before (up to 2026-12-22). They bring 17 manufacturer codes (Hyundai and Genesis 10, Maserati 4, Chrysler 3) and 3 numbers of BMW. 10 codes are confirmed now, because a second bulletin with its own number gives the same meaning.
- The table of the Genesis G90 (11041250) was read from the page as a picture. In the text layer of the file the meanings slip by several lines. Left out of it: C1652 and B1688, which stand there with two or three meanings, B16V8 (not a possible code) and the rows that do not say which part is meant.
- Bulletins that name a code without its meaning are not used: Chrysler P1D8A, P1D8B and P11B0 to P11B2, GM P3013 and P3029.

None of this was tested on a car.

### New codes of Ford and codes that had no source, 2026-12-23

The codes without a source were searched once more, this time in the papers that makers handed to NHTSA in recalls and investigations.

- 190 new codes of Ford, and a source for 43 of the 50 Ford codes that were marked as unconfirmed. Most rest on one paper: in the investigation PE13-003 Ford gave its own list of codes of engine and gearbox to the authority (`INRD-PE13003-57065P.PDF`). The airbag codes come from Ford's letter in EA10-001 (F-150, Expedition, Navigator and others; its tables were read on the page images, because the text layer shifts the columns), the ones of the power steering from PE12-017 (Explorer), the ones of the 12 V battery from PE24-002 (Bronco Sport, Maverick), C1095 from recall 19V-904.
- All papers of one case count as one source, so nearly all of these rows are "single". Fifteen more Ford codes are confirmed: twelve because a bulletin and such a paper agree, three because the papers of two cases do.
- Five texts of Ford were corrected with their source: P1121, P1127, P1309, P1500 and P1211 (the injection control pressure is too high or too low, not only too high). P1237 names the secondary circuit of the fuel pump, B2296 a crash sensor circuit without a side, because Ford uses the number for front and side sensors.
- Still without a source at Ford: C1233, C1234, P1128, P1129, P1351, P1505 and P1605.
- VAG P1127 and P1129 have a source, Audi bulletin 10121398. P1556 and P1557 say "Boost pressure - control deviation" and no longer a direction: bulletins 10021315 and 622406 find leaking charge air hoses behind P1557, which does not fit the old text. Both stay unconfirmed.
- For the other makes (VAG 41, Honda 18, Nissan 18, Subaru 7, Hyundai 6 and a few more) no paper with a list of codes was found.

### New codes of Mitsubishi, 2026-12-22

490 codes from 17 bulletins at NHTSA, so the family has 522 codes. Nearly every one was read for one or two cars only, and the text names them: about 180 for the i-MiEV, about 125 for the airbags of the Mirage, the rest for the Outlander and Outlander PHEV from 2022, the Eclipse Cross, the Lancer and the Outlander Sport.

- 14 numbers mean one thing on the i-MiEV and another on the Outlander PHEV of 2023 (P1A26, P1A40 to P1A44, P1A46, P1A48, P1A4B, P1A53, P1A56, P1A5F to P1A61). The text gives both.
- 10109104, 10123338 and 10154707 correct the same table of the Mirage manual as 10154717, so together they count as one source.
- 10154717 marks 26 rows of the airbag table with "Deleted". Struck out is only the footnote (which code can be erased), the codes and their meanings stay, so they are in the table.
- Left out: U1100 and C1071, which mean different things in different bulletins, and codes that a bulletin only mentions by number.
- EBA, MIU and CCM are abbreviations the bulletins do not explain. The text says so instead of guessing.

### New codes of Nissan, Jaguar Land Rover and Fiat, 2026-12-22

10 codes of Nissan, 6 of Jaguar and Land Rover and 3 of Fiat. Every row whose source was at hand was searched in it again; JLR B1064, B1B89, B1B91 and B1B93 and Fiat P1302 and U11F6 rest on bulletins that could not be fetched again and were read once.

- Nissan B1018 to B1021 stand in the bulletin as a range (B1017 to B1022).
- JLR P1B48 and Fiat B23AE come from recall papers (23V-369 and 14V-235). All papers of one recall count as one source.

### New codes of Honda, Mazda and Ford, 2026-12-22

12 codes of Honda, 12 of Mazda and 10 of Ford. Every row was searched in its source again.

- Honda C1860, C1861 and C1872 come from the list Honda gave NHTSA in the investigation PE22-011, a new kind of source. In the last column of the table such a paper is named by its number.
- Ford P1212 stands in the bulletin as "P1211/1212".

### New codes of Mercedes, Toyota and Chrysler, 2026-12-22

26 codes of Mercedes-Benz, 23 of Toyota and 13 of Chrysler, all from bulletins at NHTSA. Every row was searched in its bulletin again.

- Mercedes P13BA to P13C5 stand in the bulletin as a range, P13C2 is left out, because two other bulletins use it for the exhaust flap.
- Toyota C1346 and C1392 rest on two bulletins that could not be fetched again; they were read once.

### New codes of Hyundai, Volvo and Subaru, 2026-12-22

115 codes of Hyundai, Kia and Genesis, 38 of Volvo and 27 of Subaru, all from bulletins at NHTSA. Every row was searched in its bulletin again. All codes are in them; Subaru P1C46 to P1C49 stand there as a short list ("P1C45, 46, 47, 48, 49").

- The table of the Hyundai steering bulletin (29 codes) and other shifted tables were compared with the page as a picture, because the text layer mixes the columns.
- Volvo often names the code and the unit, but not the exact place. The text says so: "which wheel is not documented", "position not documented".

### New codes of GM, 2026-12-22

478 codes, most of them from 35 more of GM's public OBD documents (hybrids and starter generators of 2007 to 2013, gasoline and diesel engines up to 2025), some from bulletins at NHTSA. Every row was read in its document; the text of the documents at hand was searched again for 247 of them, and all are there. 22 older codes are confirmed by a second source now.

- P09E0 to P09EF say that a single cylinder runs lean or rich compared with the others. They do not name the cylinder, because the document does not say which number belongs to which.
- Left out: P1431 to P1433, P1791 and U2103 mean different things depending on the car, and about 25 codes of which only the number is known.
- Nothing is carried over to Opel.

### New codes of the Volkswagen group and Porsche, 2026-12-22

171 codes of VAG and 76 of Porsche, all from bulletins at NHTSA that had only been searched by their summary before. The full text was read for each. Before they went in, every new and old row of BMW, VAG and Porsche whose bulletin was at hand (463 rows) was searched in that text again: 442 are in it letter for letter, the other 21 rest on nine bulletins whose text layer is broken or missing; those were read as pages, and all 21 are in them.

- C1198 is the low beam at VAG and the sensor of its temperature at Porsche. Each brand shows its own, nothing is taken over.
- The meaning is often short ("Low beam", "Video cable"): the kind of fault is in the failure type byte that Caruspex reads from the car and shows apart.

### Wrong and inexact meanings of all brands, corrected on 2026-12-22

The checks per brand compared every row of the table with its bulletin or document. 196 rows changed, 138 of them say something else now; no code is new. Read again before they went in: a sample of 34 against the summaries of the NHTSA bulletins and 10 against GM's documents.

- The wrong part or side: Ford B1994 and B1998 are the side airbags, Honda U1281 and U128D the control unit that is missing and not the one that reports it, Honda C1611 and C1621 left and right, Fiat C1417 and C1418 horizontal and vertical, Volvo B1538 the line that disconnects the battery after a crash, VAG B12C2 the brake lamp, 26 rows of GM (among them P1512, P1411, P1412, B2B11, C2A01 to C2A04 and the hybrid codes P1A29, P1A30 and P1EB1), 25 of Hyundai and 20 of Toyota.
- Said more than the source: a bank, a letter, "front" or a kind of fault that no bulletin names (Ford P1518, P1900, P1407, Mercedes B1F99, U11A6, Toyota P107A, P1450, Hyundai P1327).
- Filed in the wrong area: nine codes of Ford under body, Fiat P1DB7 and P1DBA under the chassis.
- P1336 and P1386 of the Volkswagen group and P1361 and P1491 of Honda have a source now and moved from `brands.py` into the table with what it says. Ford B1342 and VAG P1570 and P1624 keep their text and are no longer marked.
- Three more numbers with two meanings carry a note: Mercedes P3005 (OM654 and OM642), Fiat U1412 (500X and Tonale) and Honda C1850 (CR-V and Pilot).
- Tiers: a second bulletin of another month confirms 44 codes; 14 are "single" now, because their second bulletin is a reprint or a successor.

### What the fourth round of the brand checks corrected

Every row was read again against its bulletin or document. No code is new here.

- Wrong meaning: BMW 2223A8 is an internal fault of the inverter (10138397); that the engine cannot be restarted is only the message in the instrument cluster. Saab P1334 is the ion current signal of cylinders 3 and 4 and not the knock signal, P1312 that of cylinders 1 and 2, and P1623 and P1625 are missing messages, not wrong data. GM P183E is switch 2 of the gear range in twelve of GM's documents.
- More exact: BMW 135B10 to 135B12 (servomotor 2), 930BE3 and 930BE8 (two different lines), B7F6AA (reported when starting up), 21A504 (stored in the EGS); Subaru P1C7E, C1249, B1572 and B1661.
- Filed in the right area, which decides the help text and the place on the car: Chrysler P1C70, P1C56 and P112C, Nissan P1441, P1B01 and P1B68.
- German words: AGR instead of EGR, Verbrennungsaussetzer instead of Zündaussetzer, one word for the seat occupancy mat.
- Control units with the same name in one family carry their address in the lists. At PSA 7E1 is no longer called Toyota technology: Peugeot 208, 2008, 3008, 308, 508 and 5008 answer there too.

### What the eighth import brought and corrected

Material of the second round of the checks per make, each point read again against its source before it went in.

- 28 new codes: Toyota 19 from GM's document "Toyota Prizm/Vibe" (its table of codes, its list of monitors and the chapter on outputs), Saab 4 (P1105, P1107, P1108 and P1681: the order of the table cells follows the same pattern as the barometric sensor and the throttle checks next to them), Suzuki 4 (B1312, and B1379, B1380 and B1384 from the full bulletin 10086741, which says which seat and which fault each is) and Mercedes B1B37.
- 62 codes are confirmed now: a second bulletin with its own number from another month gives the same meaning (Chrysler 27, Porsche 10, Nissan 6, Fiat 5, Jaguar/Land Rover 4, Subaru 3, Toyota 3, Honda 2, Mitsubishi and Hyundai 1 each). Honda B2A60, Jaguar/Land Rover B1063 and Porsche C1445 are confirmed with a corrected meaning. Chrysler U1601 stays "single": the second bulletin only names the code as a check after a software update.
- 15 codes are "single" now: Mazda B1032, B112A, B11C4, B1451, B1456, B2002, U2120, U212D, U2500 and U2646 rest on bulletins that replace one another, Mercedes P152C on two bulletins of the same month, P3009 and P300D on versions of one bulletin, Isuzu P1340 on one text filed twice, and the second bulletin of Jaguar/Land Rover C1A24 does not name the temperature sensor. Five BMW numbers (4823FA, 118002, 8040A9, 1C4002, D36D44) rest on one text published for BMW and Mini or under two numbers.
- Meanings corrected: Mercedes B1B38 is PRE-SAFE Impulse Side of the passenger seat (an air cushion in the seat, not an airbag). Mazda U1A4B is the right rear radar of the blind spot monitor. Honda B2A60 is the multipurpose camera itself, the fault comes from the failure type byte. Hyundai B1090 is the transmission control unit (TCU is the gearbox in Hyundai and Kia bulletins). Jaguar/Land Rover B1063 is a seat motor. Porsche C1445 names no side, the failure type byte tells left or right. Chrysler C1556 and P112C name only the part, because two bulletins give different faults. Saab P1622 is missing data from the instrument cluster, P1641 a plausibility check. Nissan P1441 no longer says "fuel tank side". GM P1351 and P1361 say what the documents say (open circuit, missing signal), Toyota P1346 names only the variable valve timing, Nissan P1720 only the speed sensor (instrument cluster or gearbox output, depending on the model), and Ford B1600 says that the infotainment module APIM uses the number for something else.
- Removed: Volvo U1062. Its only source is a bulletin for Volvo trucks.
- BMW 8041B6 names the FEM as its bulletin does, 21F046 points to the bulletin entry that carries the meaning, and 19401B and 930A60 name no unit, because their bulletin names none.
- Not taken: codes and meanings from a project under the Apache licence (Alfa Romeo Giulia), from GPL sources and from a fan page. Codes whose meaning depends on the model line keep their text and got a note later, see above.

### What the seventh import brought and corrected

- 82 new codes: Porsche 37, Subaru 25, Mitsubishi 18 and Saab 2. 34 of the Porsche codes come from one bulletin (10120619) about the double clutch gearbox of the Panamera from 2010 to 2016. It names most codes as a range ("P1731 to P1734"); only the codes it writes out are taken, not the ones in between.
- Porsche B184C is confirmed now, a second bulletin (11028504) names it. The same bulletin says that U17A0 and C140D are stored by every diagnosis in the workshop and are no real fault, so their texts say that.
- Subaru P173B belongs to the gearbox and P1C7E to the hybrid system, both were filed under fuel. C2531 and C2532 name the processor and the peripheral circuit of the power steering control unit, as the bulletin does. Mitsubishi P1A26 and P1AF2 say what is discharged: the capacitor in the control unit of the drive motor.
- Mitsubishi C1911 to C1941 are the missing signal of one tyre sensor each. The bulletins do not say which code is which wheel, so the text does not either.
- Saab P1605 to P1608 were read in GM's document once more. The rows are right.
- Subaru B2809 and B280B carry the same name in two bulletins, one seen by the stability control, one by the EyeSight camera. They stay "single".

### What the sixth import corrected

- Toyota P1443 to P1445 name the valves of the secondary air system now, as the bulletin does. Honda C1423, P1122, P1441, P1486 and P1F86 and VAG P310E, P30A0 and U122C got a clearer part or fault.
- Volvo P1A60 to P1A7A are temperature sensors of the high voltage battery modules. The bulletin has one title for all of them and does not say which code is which sensor, so the text says that too.
- VAG P1411 names no bank: the bulletin lists two codes and two banks, but does not say which belongs to which.
- A few makers use codes from the ranges of the standard for a meaning of their own (Chrysler B3A11, Mercedes B3A00 and U0712, some B3 codes of GM). Such a code is only in a brand table when the generic tables have no meaning for it.

### What to know about the GM codes of the fifth import

- The names in the documents were mapped to phrases by rules and by hand, and every name that was unclear was read in its table. A program then compared each row with the original text, and 65 rows picked at random (50 of GM, 15 of Saab) were read against the document once more: no wrong one among them.
- Where documents of different years name a code differently in detail, the row takes the part they share. Where they contradict each other, the code is left out.
- Seven codes are confirmed because a bulletin spells out the same meaning: P1387, P1621, P1683, P1811, P3175, P3182 and U184A. For about 180 more a bulletin names only the number, so they stay "single".
- The Saab codes come from the documents of the 9-3 and 9-5 engines that Saab built itself. They are kept apart from GM: P1391, for example, is the rough road sensor at GM and misfire with little fuel at Saab. Nothing of GM was carried over to Saab or Opel.
- Corrected along the way: Nissan P18A5 is the automatic shift into park that was cancelled. The translations had read it as automatic parking.

### What the fourth import corrected

- 32 codes that 0.26.0 called confirmed are "single" now. They rested on versions of one bulletin, or on bulletins first filed in the same month. 36 codes went the other way: a second bulletin gives the same meaning now.
- All 792 new rows were read against the bulletin a second time. That took out 8 rows: five of Volvo, where the bulletin only tells which part to replace, and three of Chrysler, where an abbreviation (ETM, motor 2) had been read as the wrong part. 5 more rows got the right part.
- Mercedes P13C2 is gone: one bulletin calls it the exhaust valve, another the zero quantity calibration of a diesel.
- Ford B2295 no longer names a side, because two bulletins contradict each other. VAG B1479 is remote key 1 in general, not only its battery.
- Ford P1401 stays "DPFE sensor signal too high". Bulletin 51409 (1997) names it in its headline next to the old code 332 for too little EGR flow, but the later bulletins 10001855 and 10002472 list it together with P1400 and with both flow codes P0401 (too little) and P0402 (too much), so it cannot mean too little flow itself. No free source spells out "too high" either.
- About 90 confirmed codes rest on bulletins with their own number and month but nearly the same wording, for example one per model. They count as two by the rule above; the two bulletins still come from the same maker.

Generic codes: 31 that only OBDex gave before are now also named by a bulletin and count as confirmed (2,058 confirmed, 5,927 from one source). The list is in [uncertain.md](../data/dtc/uncertain.md).

B0100 to B0134 on 2026-12-23: 51 texts about cameras and sensor cleaning came from OBDex alone, while Toyota, Lexus, GM and Maserati use the first of these numbers for airbags. They are out; the codes now say that the meaning depends on the maker and may concern the airbag system. Toyota and Lexus B0111 and B0116 (side airbag) are in the Toyota table.

Control units: 855 addresses in 35 families, see [Control unit addresses](#control-unit-addresses). Value packs from `data/pids`: 42 (demo car, Hyundai Ioniq 28, Kona and Kia e-Niro, Nissan Leaf, Renault Zoe, Tesla Model 3 and Y; since 2026-12-11 also Jaguar I-PACE, MG4, MG5, two for the Maxus eDeliver 3, Mitsubishi i-MiEV with its twins, Subaru Solterra; since 2026-12-22 the Mazda 6e, Honda e:Ny1, Kia Soul EV, Fiat e-Doblò, Renault Kangoo Z.E., two for the Alfa Romeo Giulia and Stelvio, the e-CMP cars of Opel, Peugeot, Citroën and DS, the Audi e-tron GT; since 2026-12-24 the packs of the Hyundai Ioniq 5, Ioniq 6, Ioniq plug-in hybrid and Elantra CN7, of the Kia EV6, EV9 and e-Soul, of doors and gear in the Kona Electric and e-Niro, of the Renault Clio V, Mercedes Sprinter W906, Ram ProMaster and Subaru XV, and two more of the Solterra; since 2026-12-28 the Nissan Rogue of 2026 and the Hyundai Santa Fe of 2012; since 2026-12-31 the Suzuki Jimny with automatic gearbox and the battery of the Tesla Model S and X up to 2020), see [Live values](#live-values).

Size of the first three imports: the command line program grows from 9.59 to 9.91 MB (9.80 MB without Porsche and Jaguar/Land Rover), its private memory in use stays at about 1 MB (demo car, `read`), because the tables are constant data that is only paged in when a code is looked up. The public site is 390 MB with the 31 new code pages per language; GitHub Pages allows 1 GB.

Size of the fourth import: the command line program grows by 240 KB (10,016,256 to 10,255,872 bytes) for 791 more codes and 487 new texts in 18 languages. 141 KB of that are the packed translations, 3.05 MB for all languages now; the limit in the test of `caruspex-i18n` went from 3.0 to 3.2 MB for them. Its private memory in use stays at 0.9 MB (demo car, `read`), the tables are constant data. The public site stays at 390 MB, because only generic codes have a page of their own there.

## Live values

OBDb gives 199,050 values for 649 cars (signal sets of 2026-12-28), the packs of `data/pids` 1,579 more (9 of them only for the demo car) and those of opendbc 155 (listening only). What was decided on 2026-12-11, none of it tried on a car:

- **Units and impossible values** (2026-12-28): all signal sets were compared with each other and with the answers OBDb recorded on real cars. A wrong or missing unit is corrected only where the name of the value and another set of the same make, or the recorded answers, show the right one; the reason stands next to every entry of `REPO_FIXES` in `tools/gen_obdb.py`. A value whose recorded answers are mostly impossible is left out (`IMPOSSIBLE`), because no factor was found that explains them. OBDb shows its limit for an answer beyond it, for example 255 km/h on a parked car; Caruspex shows "no value" when the answer is more than a quarter of the range beyond. No unit was taken from another make or guessed.
- **OBDb values without a free source** (2026-12-28): in December 2026 OBDb took in values from the tables of ScanGauge, from forums and owner pages, from GPL projects and from projects without a licence, and copied some models from cars of another make. `data/obdb/left-out.csv` lists each of these changes with its commit and its reason, and `tools/gen_obdb.py` leaves its values out. This covers the changes since the state of OBDb that Caruspex had before; older ones were not gone through again.
- **Tesla Model S and X up to 2020** (2026-12-31): eleven battery values by listening on the CAN bus of the drivetrain, from three MIT projects (`data/pids/tesla-model-s-x.csv` names them per value). The current is left out, because the projects read it differently. That bus needs its own adapter cable; nobody has tried the pack on a car.
- **Asked at the broadcast address**: OBDb reads most values of MG at 7DF and names the unit whose answer counts, for example 7ED. Caruspex asks the same way: the request goes to 7DF, only the named unit's answer is taken, and the flow control of a long answer goes to that unit (answer id minus 8, as ISO 15765-4 sets it for 7E8 to 7EF). Checked with the answers OBDb recorded on an MG4, where two units answer the same request. No source shows that the units of the MG4 also answer at their own address, so it is not tried.
- **Battery current of Jaguar and Land Rover** (7E4, 22490C): OBDb reads it as a signed number. Its own 14 recorded answers of the I-PACE refute that, and OVMS counts from 0x8000: (value - 32768) / 40 A. The I-PACE is corrected. E-PACE, F-PACE, Defender, Discovery, Evoque and Velar have the same line in OBDb but no recorded answer, so the value is left out there until one shows which formula is right.
- **First battery module of the MG5** (22B001): OBDb looks for it at the charge control (7EC), where every other MG gives the charge current. It is left out there and read from the battery management (7ED), as OVMS does.
- **Maxus eDeliver 3**: the NCM battery of 2020 and 2021 and the LFP battery since 2022 use different identifiers, so there are two packs by model year.
- **Alarm at MG**: the OVMS manual (vehicle_mgev/docs/index.rst) names two cases. On the ZS EV for the UK and Europe the horn can go off when the body control unit (740) is polled. On MG4 and MG5 it can go off when the car is polled at all while it is locked and charging. So every MG gets one notice per connection (unlock it, ignition on, do not read it while it is locked and charging), and nothing asks 740 by itself: the unit is marked in the `alarm` column of `data/ecus/mg.csv`, every scan leaves it out and names it, the report too, and the values of OBDb that ask it (also the one at 7DF that takes only its answer) run only when they are picked. Our own packs ask nothing at 740. When the VIN cannot be read and nobody picks MG, Caruspex cannot know the car and the search over all usual addresses asks 740 as well.
- **Added on 2026-12-24**: values after OVMS, evDash, Esco and three smaller MIT and CC BY projects, named in `data/pids/ATTRIBUTION.md`. All Clio V values carry "(unconfirmed)": the formulas are those of the Zoe, OBDb only shows that the car answers. The same formulas are not taken over for the Dacia Sandero III, a car of another make. Bonnet, tailgate, front passenger's door and rear doors of the Kona Electric, e-Niro, Ioniq 5 and EV6 are left out, because OVMS and evDash read them from different bits.
- **Left out**: the Maxus eUniq 5 and 6 (one source, no recorded answer), values whose scale or unit OVMS itself does not know (named in the head of each file), and everything that can only be heard on the car's own buses.

## Resetting the service reminder

The page "Service" explains how the owner resets the reminder with the car's own buttons; it sends nothing to the
car. The entries are in `app/src/pages/service/guides.ts`, each with the documents it rests on, and the page links
them. The rules:

- The source is the owner's manual on the maker's own site or a service sheet the maker filed with NHTSA. Forums,
  reset collections and workshop manuals do not count.
- An entry needs every step up to the end. Where the manual leaves the last key press out (Nissan Qashqai with a
  petrol engine, Juke, Micra; Citroën C3 of 2024) there is no entry.
- The years are the ones the document names, nothing in between. For another year of the same generation the page
  says that the car may differ, and it names the market of the source.
- Where the maker sends the owner to the workshop, the page says that instead (`WORKSHOP_ONLY`).
- Hiding a message is not a reset (Mercedes, smart), so it is not offered as one.

Nobody from the project has tried the steps on a car, and the page says so. No allowed source was found for BMW,
MINI, Skoda, Volvo, Toyota, Lexus, Tesla, Suzuki and Subaru.

## Control unit addresses

`data/ecus` holds 855 addresses in 35 families (826, 719 and 680 before 2026-12-31, 646 before 2026-12-30, 74 in 10 before 2026-12-10, 303 and then 396 in 21 on 2026-12-11, 496 in 25 on 2026-12-22, 625 in 35 before 2026-12-28). An address is only taken when the source says which unit it is: by its name in opendbc, OVMS, evDash, open-ariya, etnga-obd or id3esp32obd2, or by signals in OBDb that belong to one unit only. 198 rows rest on OBDb alone. Nothing here was tried on a real car by Caruspex. The sources with commit and date are in the head of every file, the source of each row in its `note` column, with the models and years it was seen on.

A scan asks only the list of the car's own brand. The times are calculated for a car where no unit answers, the slowest case: 0.4 s of waiting per unit plus about 20 ms per adapter command through an ELM327; through raw CAN 16 units are asked at once. Each unit that answers adds its own reading time. Families marked "new" used the sweep over 239 addresses before, about 148 s through an ELM327 and 6 s through raw CAN.

### Mercedes-Benz and smart (2026-12-30)

The list of Mercedes is only a start, so the sweep over 700 to 7F7 follows it. No car was available: the numbers below are from the sources and from tests with a made-up car.

- **Why units stayed silent.** The sweep listened only eight ids above the request. A Sprinter W906 answers four of six units one id above it. The sweep now hears every id from 700 to 7FF and keeps the one that answered. An adapter without a filter for a range, or a car that sends other messages there, falls back to eight above.
- **Older units found, faults not read.** Most units of that Sprinter speak KWP2000 over CAN. They show up in the scan, but no free source says how a Mercedes lists its faults with service 18, so their fault memory stays "not readable".
- **Only where it was seen.** 61A and 7A2 are asked on the smart 451, 743, 745, 79B and 792 as named units on the smart 453, 662 on the EQA and EQB, 624 on the EQB.
- **K line.** Older Mercedes speak KWP2000 on the K line, and an STN adapter could do that. No free source names the addresses. Looked at and left out: ecu_diagnostics, OpenVehicleDiag and EGS52_emu (GPL-3.0), W203-canbus (MIT, but broadcast messages only), mercedes-hacking-docs, openStar and the W211 repositories (no licence), mercedes-mcp and mercedes-w212-coding (data out of the maker's Vediamo and CBF files), sim266logger (MIT; the M266 of the W169 and W245 answers on CAN at 7E0, its table of values comes from CBF files). Nothing was built.

| Family | Before | Now | of these 29 bit | ELM327 | Raw CAN | Left out, because the source does not say clearly which unit it is |
|---|---:|---:|---:|---:|---:|---|
| Honda/Acura | new | 24, and 6 only at some models | 23 | 17 s | 0.8 s | what 1D is on the Acura ZDX and Honda Prologue (GM technology), where the list calls it the gearbox |
| Mercedes-Benz/Smart | new | 16 | 2 | list and sweep | list and sweep | 7E5 (a cooling unit on the smart electric drive, battery values on other cars), 60A (odometer only) |
| Chrysler/Dodge/Jeep/Ram | new | 26 | 8 | 16 s | 0.8 s | none; 763 and 7AB are in the list since 2026-12-31, their names say that the task is not clear |
| Volvo and Polestar | new | 31, and 60 more once a newer car has answered | 14, and the 60 | 19 s | 0.8 s | 791, 793 ("CVM" in opendbc), 794, 797, 7C0; 1202, 1301 and 1691 of the Polestar 4 |
| Fiat/Alfa Romeo/Lancia | new | 20 | 6 | 13 s | 0.8 s | 42, 44 and 47 of the 500e (OBDb and OVMS disagree), 11 addresses OBDb only has for the make, not for a model |
| Subaru | new | 27, and 14 only at the Solterra | 0 | 17 s | 1.2 s | 78B of the Forester of 2022, which gave no name |
| Jaguar/Land Rover | new | 43 | 0 | 27 s | 1.2 s | 716, 760, 761 |
| Mitsubishi | new | 24, and 14 more only at some Outlander PHEV and L200 | 3, and 1 at some | 15 s | 0.8 s | 600 with the answer 601 and 688 with 689 of the Outlander PHEV: a list holds one answer per request |
| Porsche | new | 16, 10 more at the Panamera 970 and 6 more at the Taycan | 4 at the Taycan | 10 s | 0.4 s | ten addresses OBDb only has for the make, not for a model; the full search asks them |
| Peugeot/Citroën | 2 | 41 | 1 | 27 s | 4 s | 6C8 of the 308 (OBDb has one value, no unit and no answer), 761 and 7B0 under the names of opendbc (the list has the units of the iOn and of the 107 there) |
| MG | new | 17, and 1 only at the MG5 | 0 | 11 s | 0.8 s | none; 7E2, 7E6 and 7E7 are in the list since 2026-12-31, their names say that the task is not clear |
| Opel/Vauxhall | new | 18, 13 of them on every Opel | 0 | 8 s | 0.4 s | 254 (parking brake), 7E1, and 6C8, 74D and 752 of the Astra L: OBDb took them from the Chevrolet Cruze or the Peugeot 308, no Opel has answered there |
| Nissan/Infiniti | 6 | 45 | 15 | 29 s | 1.2 s | 60 and E2 of the Ariya (no answer id in the source); 73F and 7AA only by the sweep |
| Mazda | 6 | 17, and 6 only at the MX-5 ND, 3 only at the BT-50 of 2020 on | 0 | 10 s | 0.8 s | 7B0, 7B3, 7C0, 7E3, 7E6 |
| Volkswagen group | 11 | 28 | 3 | 18 s | 0.8 s | none |
| Toyota/Lexus | 9 | 44 | 0 | 28 s | 6 s | 727, 7E6; behind 750 the units no source names |
| Ford/Lincoln | 7 | 19 | 0 | 12 s | 0.8 s | none |
| Renault/Dacia | 11 | 18 | 5 | 11 s | 0.8 s | none |
| Hyundai/Kia/Genesis | 9 | 23, then 105 more | 0 | 80 s | 3 s | 7E6 (the air flap on an Ioniq, unknown on other models), 7E7: both only by the search behind the list |
| BMW/Mini | 9 | 14 | 0 | 9 s | 0.4 s | 0D (road speed only), 3A |
| GM | 4 | 15 | 5 | 9 s | 0.4 s | 760, 14DA1A, 17, 1D, 40 |
| Suzuki | sweep | 2 and the sweep | 0 | 148 s | 6 s | 700 to 7D2 of the make-wide set (a copy of another make, no Suzuki answers there) |
| Saab | sweep | 11 and the sweep | 0 | 149 s | 6 s | 253 to 25A are asked without a name (the sources name them differently); 23 more on pin 1 with an OBDLink MX+ |
| BYD | sweep | 10 and the sweep | 0 | 148 s | 6 s | 743, 797 (no answer id in the source) |
| Maxus | sweep | 5 and the sweep | 0 | 147 s | 6 s | the T90 (no licence in the source file) |

- **Suzuki, Saab, BYD and Maxus** have a short list: only two to eleven units have a source. A list alone would find less than the sweep these cars got before, so the scan asks the known units first and then the rest of the sweep. For Maxus that finds more than before, because four of its units answer at request plus 80, where the sweep does not listen. The coverage table still counts these makes as missing.
- **Ten new makes on 2026-12-23**, each with a short list and the sweep behind it: Great Wall with Haval (10), GAC Aion (4), Daihatsu (3), Maserati (3), Aiways (2), Changan with Deepal (2), Geely (2), Tesla (1), Chery with Jaecoo (1) and Rivian (1). 23 of the 29 units have a recorded answer. The other six have both ids in the source: 7E1, 766, 773 and 777 of Great Wall and both units of the Geely EX5.
- **Answers the sweep does not hear**: Great Wall and Rivian answer at request plus 40, the tyre pressure unit of GAC at plus 80, the one of Maserati on 4C0. These units show up only because the list names them.
- **Tesla and Rivian**: opendbc asks the power steering on the bus of the car. That the OBD socket reaches it is not proven; where it does not, the car looks as before.
- The brands of one maker share its list, because the VIN often leaves open which of them it is (LGW: Great Wall or ORA, LVV: Chery, Omoda or Jaecoo, LNN and LVT: also Jetour, Exeed or Luxeed, LC0: BYD, Denza, Fang Cheng Bao or Yangwang). Lynk & Co has no source that ties it to Volvo or Geely, so it has no list.
- **Added to known makes on 2026-12-23** (40): Hyundai and Kia 13, Porsche 8, MG 7, GM 5, Maxus 2, Volvo, Renault, Volkswagen group, BYD and smart 1 each. The Dacia Duster's all-wheel drive unit (748, answer 768) and the one of the newer Volvo (1DD01638) had been left out before, because it was not clear which unit they are; the recordings and Volvo's own bulletins settle that.
- **Answer id by the scheme**: GM names 243 and 7E5 in its own documents without the answer id, and the paper on the Taycan gives requests only. The rows say so. A wrong answer id finds nothing, it never shows a wrong unit.
- Not taken on 2026-12-23: names for 1DD01801 and 1DD01A01 of Volvo (they came in on 2026-12-31) and a second engine unit of the Alfa Romeo Giulia Quadrifoglio (the licence of the source was not on the list; the Giulia unit came in on 2026-12-28), 64F of the Tesla Model S (needs a cable of its own), units of the Jaecoo that only a commercial app names.
- **Opel**: the list holds the units of the PSA and Stellantis era and, since 2026-12-31, body, steering and brakes of the Astra K (241 to 243, answers 400 higher; an Astra of 2019 in OBDb). A Zafira B of 2012 answered at 243, 244 and 245 as well (issue #687), so 243 no longer carries the name of one model. The Ampera and the Ampera-e are asked for their battery and motor units as well (OVMS). Where a unit answers in one of these ranges, the scan asks the rest of it: 240 to 25F with the electrics of GM, 6A0 to 6BF and 740 to 77F with those of PSA. The units found that way have no name, because no free source names them for an Opel. Cars whose units are on the K line stay out of reach, no free source has more than one address (Astra G).
- **Volvo**: eight 11-bit rows have no recorded answer. Their answer id is the request plus 8, the scheme of the other rows, and their notes say so.
- **Newer Volvo and Polestar, 2026-12-31**: until now only nine units at 1DD0xxxx were asked, and the search over all addresses never went there, so airbag, doors, seats, cameras and most others stayed unseen. Request and answer hold the network address of the unit (1DD00000 plus the address, 1C000E80 plus the address shifted by 13 bits). This fits every recorded pair, and [ex-30-driver-display](https://github.com/ifmeidan/ex-30-driver-display) (880b195, MIT) found the same on an EX30 over CAN. The addresses and tasks are from [polestar-diag](https://github.com/martti/polestar-diag) (3d8bfb0, MPL-2.0, facts only; a Polestar 2) and [polestar4-doip](https://github.com/kylegordon/polestar4-doip) (34bbb2d, MIT; a Polestar 4), both read over the network cable. Once a car answers at one of these addresses, the scan asks all 72 named ones, and the search over all addresses also the unknown ones next to them, 453 in total. An older Volvo pays two more requests. Whether the gateway of a car lets each request on CAN through is not known; over the network cable it does. Left out are 1202 and 1691 (second addresses, the same faults twice) and 1301 (a camera computer that dropped off the network when it was read).
- **Volvo of about 2007 to 2018, 2026-12-31**: instrument cluster, climate control, doors and infotainment of a V60 of 2012 are on a CAN of their own on pins 3 and 11 at 125 kbit/s ([volvo-v60-can](https://github.com/samuelviklund/volvo-v60-can), 87808cb, MIT, listened to only). Only the bus of a unit is taken from there, its value names come from the software of the maker. With an OBDLink EX or MX+ the scan goes on there when a unit at 700 to 7DE has answered, none at 1DD0xxxx has, and messages are heard on the pair. Other adapters say what they do not reach.
- **Volvo of 1998 to about 2012 (P1 and P2)**: they answer in a scheme of their own on 29 bit (request on 000FFFFE), not in UDS or KWP2000. [VolvoDiagToolkit](https://github.com/MarvinParanoid/VolvoDiagToolkit) (3422708, MIT) measured it on a V50 of 2007. Nothing was built: it needs services that Caruspex does not send so far, and the fault texts are only in the software of the maker. Their engine and gearbox still answer over OBD.
- **Nissan Ariya**: most of the new Nissan rows are only known from this car, so on other models they just stay silent. The source advises to ask the body units only with the car switched on and unlocked: one read on a locked car set off its alarm.
- **Answer ids**: nine rows of 2026-12-11 have no recorded answer. Their answer id is the one OBDb lists or the scheme of the rows next to them, and their notes say so.
- **Changed on 2026-12-28**: five units of the Nissan Rogue of 2026 and two of the Ariya are new. The maker of 73D is known, its task is not, and the name says so. 18DAB0F1 of Honda is the radar on some models and the camera on others (14 models of opendbc answer there with the part number that 13 others have for the camera), so the name says both. 7E1 and 7E4 of GM say that they are for electric and hybrid cars: on the petrol Traverse, OBDb has gearbox values there. The Subaru Solterra is an electric car, its battery and control unit are no longer called hybrid.
- **Renault 5 and Giulia Quadrifoglio, 2026-12-28**: thirteen units of one Renault 5 E-Tech of 2026. Taken are the ones whose own network name, read on that car, says what they are. For 18DA98 it says climate only; the source is not sure what this second unit does, and the name says so. Left out are 70C (task not sure), 723 (called the front radar, but the source leans on a table of ddt4all there, which is GPL) and 7F1 (unknown). 18DA17F1 is the second engine control unit of the Giulia Quadrifoglio; the answer id is recorded in OBDb. All fourteen are only named at other models. The thirteen are asked when the car is a Renault 5 E-Tech, and by the search over all usual addresses of a Renault (next point).
- **Search over all usual addresses at Renault, Dacia and Alpine, 2026-12-30**: of the 18 units of the list with an 11-bit address outside OBD, 12 answer at request plus 20 (hex), 6 on an id of their own and none at plus 8. The sweep for these cars asks every known unit first and then the other addresses of 700 to 75F, 780 to 79F, 7C0 to 7DE and 7E2 to 7F7: 181 instead of 239, and none on which a known unit answers. The unknown ones are heard on any id from 700 to 7FF, as in the sweep of every make (see Mercedes-Benz and smart). One owner found the units of a Renault 5 E-Tech that way (renault-5-e-tech-obd, docs/en/03-11-bit-bus.md at 33f8546bb096); every unit found there reacted to 3E 00, though two were silent in one of two runs. An adapter without a filter for a range, or a car that sends other messages there, falls back to plus 20 (plus 8 from 7C0 on); a raw CAN interface tries the other usual distances as well. The VIN decides by itself; for a car that tells no VIN the unit page has an entry of its own. Nissan has a similar scheme, see the next point.
- **Search over all usual addresses at Nissan and Infiniti, 2026-12-31**: the same search with Nissan's own units in front. Of the 28 units of the list with an 11-bit address outside OBD, 18 answer at request plus 20 (hex), 10 on an id of their own and none at plus 8; opendbc names plus 20 as the rule (`NISSAN_RX_OFFSET` in `nissan/values.py` at 992f4c6, MIT). On the Leaf the battery follows it (79B, 7BB) and the vehicle control does not (797, 79A). Until now these cars got the generic sweep, which guessed plus 8, so an adapter that hears only one answer id missed every unit it did not know, and which sent on 760 to 77F, where Nissan's units answer. Two units of the Ariya, 73F and 7AA (the wireless charger), have no answer id in the source (open-ariya); the search asks them and takes any answer from 700 to 7FF. 60 and E2 of that car stay out of reach. A Leaf may tell no VIN over OBD, so the unit page has an entry of its own for this search. Nothing was tried on a car.
- **Search over all usual addresses at Fiat, Alfa Romeo, Lancia and Abarth, 2026-12-31**: on 29 bit a unit is asked at 18DAxxF1 and answers on 18DAF1xx (ISO 15765-4), so all 240 unit addresses (00 to EF) can be asked and heard without knowing the car. Until now the search asked only the 29-bit addresses that the list of some make names, and 239 with 11 bits behind them. An owner of a Fiat Doblo 1.6 Multijet waited for those without a single answer. The sweep asks every known unit first, then all other 29-bit addresses; 11-bit ones nobody knows are asked only where the car answers OBD with 11 bit, as the models on PSA electrics do. When the car tells no VIN and its body computer does so in the middle of the first search, the rest of that search is the one of a Fiat. New in the list is 18DA28F1: a Fiat Grande Punto answered there (car-whisperer). The project calls it the ABS after lists of others and not after an answer of the unit, so the name says that the task is not clear. 2A of a Giulia of 2019 (recorded in OBDb, no unit named) and 42, 44 and 47 of the first 500e are found by the sweep only.
- **Honda and Acura, 2026-12-31**: OBDb keeps recorded answers of 234 Hondas and Acuras by model and year. Eight addresses in them were not in the list. 02 and 06 answered OBD on 20 hybrids and 07 on 13 of these (Accord, CR-V, Civic, HR-V, ZR-V, City, Insight, Clarity), always next to the battery at 01; no source says what each does, and the name says so. On the CR-Z of 2011 the battery is at 03, with 04 next to it. The Prologue of 2024 and 2025 and the ZDX of 2024 answer at 17, 1D, 28, 40, 45 and CB, so the answer id of CB is no longer a guess, and only these two cars are asked there. B3 is a second address of the front camera of the Civic of 2022 (opendbc, `honda/values.py` at 8ce7a970bc46); it does not answer there and at B0 at once, so only the search over all addresses asks it.
- **Search over all usual addresses at Honda and Acura, 2026-12-31**: it asks the list, 7E1 to 7E7 and every other 18DAxxF1 from 00 to EF: 248 addresses, about as many as the generic search. That one asked 700 to 7F7, where no source has a unit of a Honda, and of the 29-bit addresses only those in the list of some make. A car whose brand is not known still gets that search, and it holds all of Honda's list. Nothing was tried on a car.
- **Honda and Acura before CAN, up to about 2006 to 2008**: they talk OBD over ISO 9141-2 (three model years of OBDb have recorded answers, City, Fit and Jazz of 2006), and Caruspex reads engine, faults and readiness there. No free source names an address of their airbag, ABS or other units on the K-line. Looked at: vtec-logger (MIT, d7e8203c0186; asks blindly and has no recorded answer), Honda_K-line (693f09fd8c3a; its commands are for a motorcycle). Nothing was built.
- **Search over all usual addresses at Chrysler, Dodge, Jeep and Ram, 2026-12-31**: on 11 bit their units outside OBD answer 280 (hex) below the request, 742 on 4C2 (`CHRYSLER_RX_OFFSET` in `chrysler/values.py` at 992f4c6, MIT). All four such addresses with recorded answers in OBDb (740, 742, 763, 7AB; 2013 to 2026) follow it. The generic search guessed plus 8 and listened from 700 to 7FF, so it could hear none of them. The new one asks the list, 7E0 to 7E7, then 700 to 7DE without 7DF and 7F0 to 7F7 with that answer. On a car that answers OBD with 29 bit it asks every 18DAxxF1 from 00 to EF instead; no car in OBDb has answered on both. The Jeep Avenger has the electrics of PSA: once a unit there has answered at 6A0 to 6BF, the rest of those ranges is asked, as at Opel. Nothing was tried on a car.
- **763 and 7AB of Chrysler, 2026-12-31**: OBDb has recorded answers of 763 from 58 cars (300, Challenger, Charger, Durango, Gladiator, Grand Cherokee, Pacifica, Wrangler, 2014 to 2026) and of 7AB from 23 (2021 to 2026). Only high beam and rear wiper, and satellites and heading, are known of them. No source names the unit, and the name says so.
- **Secured gateway of Chrysler, Dodge, Jeep and Ram, 2026-12-31**: a maker of scan tools writes that FCA began to fit it on some 2017 cars and on nearly all of 2020, and that clearing codes needs a registered tool ([Autel](https://autel.us/secure-gateway-access/)); another names 2018 and newer ([asTech](https://astech.com/autoauth/)). Facts only. No free source tells how a blocked request is answered. So the app sends the same as before, and only when a unit of such a car from model year 2018 on did not clear its faults does it add that the gateway may be the reason. It never tries to get around it.
- **Older Nissan units on CAN**: they speak KWP2000 and refuse service 22. The scan then reads 21 83, the version request of opendbc (`nissan/values.py`): ten letters and digits are the whole part number, 24 bytes begin with its last five characters. Anything else is not shown. A unit that knows service 22 but gives nothing on F187 is asked for F188, as opendbc does. The vehicle control unit of the Leaf also tells the VIN, on 21 81 (OVMS, `vehicle_nissanleaf.cpp` at 962227e, MIT). opendbc opens the default session first (10 81), OVMS opens none and Caruspex does not either. Their fault memory stays "not readable": no free source shows how these units give it out on CAN.
- **Nissan and Infiniti with the K-line, about 2002 to 2008**: one free project names addresses, Shindan (MIT, 4591a37630d2), read on one Infiniti FX35 of 2003 with a plain K-line cable: engine 10, transmission 18, brakes 28, all-wheel drive 22, tester FC, fast start. Nothing was built on it. The project says that ELM327 adapters do not work with it, that reading some identifiers restarts the engine unit and can stall a running engine, and it has no recorded answer of a fault list.
- **Peugeot, Citroën and DS, 2026-12-31**: their units answer below the request: eight of eight known ones from 6A0 to 6BF at minus 20 (hex), three of three from 74A to 752 at minus 100, the charger at minus 1. The search over all usual addresses asked nothing below 700 and listened from 700 on, so it found none of them. opendbc (MIT) names 21 more diagnostic requests in the file of the AEE2010 electrics, among them airbag, radio, telematics, display and AdBlue control. An ordinary scan asks them now. For 732 and 737 the file has the answer as well, for 6A1, 6B7 and 6BA the scheme of the eight neighbours holds. For the other 16 and for 782 no answer is known: the row holds a guess, and the scan takes an answer on any id from 600 to 7FF. A name in capitals (BSP, HDC, CTPA) is the one of the file, which does not say what it means. The search over all usual addresses of these makes asks the list first, then the rest of 6A0 to 6BF, 700 to 70F, 720 to 7DE and 7E2 to 7F7. It leaves out 768, 772, 788 and 796, on which the car sends messages about its own faults. No free recording shows one of the 21 units answering, so nobody knows yet which cars have them.
- **Older Renaults with the K-line**: an OBDLink could ask their units (it does so for Volkswagen), but no free source names the addresses. RenaultDiag (MIT, a751875db3be) has a list and says that it comes from pyren (GPL). The owner's measurements on a Logan of 2012 (pyReanultODBII-ELM327, Unlicense, bd58f8f61cd4) got no answer at the addresses tried there, which come from ddt4all (GPL). So Caruspex reads engine, faults and readiness over OBD there and nothing else.
- **Older fault services at Renault**: units from before UDS refuse service 19. RenaultDiag then asks 17 and 18, but after opening the session 10 C0, which Caruspex does not open, and no free recording shows such an answer. The scan says that the fault memory was not readable, never that there are no faults.
- **Two widths on one car**: Volvo, the newer Nissan and Mitsubishi models and some others answer OBD on 11 bit and other units on 29 bit, or the other way round. The scan changes the adapter between both (two more commands per unit) and puts it back on the width of the OBD connection; a raw CAN interface hears both at once. An adapter that refuses the change reports those units as not reachable.
- **MG, 2026-12-31**: 7E6 answered on the MG3 of 2025 and 2026 and the MG5 of 2021, 7E7 on the EHS (2021, 2024, 2025), the HS (2025, 2027) and the MG4 (2022), 7E2 on the RX9 of 2025, all in the recordings of OBDb. The scan did not ask them. Now it does, and their names say that the task is not clear. The power steering of the MG5 (721) sent its hardware number to opendbc (`mg/fingerprints.py` at 992f4c6, MIT), so it is asked at this model. ABS, parking brake, telematics and radio (720, 723, 711, 761) come from a list of OVMS that records no answer and stay only named. Every recorded answer of an MG comes 8 above the request, on 11 bit. Maxus answers 80 (hex) above; the generic search behind its list hears that. Nothing was tried on a car.
- **Mazda, 2026-12-31**: 723 answered on the CX-30, CX-60, CX-70, CX-90 and MX-30 and 793 on the Mazda 2, 3 and 6 in the recordings of OBDb, but the scan did not ask them. Now it does, and their names say that the task is not clear. Six more units are asked at the MX-5 ND. The BT-50 of 2020 on, built by Isuzu, answers at 600, 620 (engine) and 621 (gearbox) in a recording of 2025. No search asked below 700 there. The three are asked at this car only.
- **Second CAN of a Mazda (pins 3 and 11), 2026-12-31**: with an OBDLink EX or MX+ the scan of a Mazda now listens there, and asks its units when the car talks. On a quiet pair nothing is sent. With the HS/MS switch of an ELM327 no unit is asked on a quiet pair either, but one OBD request (01 00) goes out there: it tells whether the switch stands on HS. The MX-5 ND has an MS-CAN at 125 kbit there, but its climate, body and parking units are also named in the file of pins 6 and 14, so an ordinary adapter should reach them. For the Mazdas from the time with Ford (Mazda 3 of 2003, 6 of 2002, CX-7, CX-9, Tribute) no free source names a unit on the second pair. Nothing is taken over from Ford, and the result does not tell the owner that something was missed.
- **Jaguar and Land Rover on 29 bit, 2026-12-31**: the Discovery 3 (LR3) has its units on 29 bit, not at the 11-bit addresses of the list. An LR3 of 2005 answered OBD at 18DA10F1 and 18DA18F1 (OBDb, `Land-Rover-LR3` at 19c058e), and [discovery-3](https://github.com/jcianci12/discovery-3) (2b4c7b8) holds recordings of its author's car of 2007: the engine answers on 18DAF110 to 01, 19 and 22, and every other message there has 29 bit as well. Only these recordings are used, the rest of that project leans on the maker's software. The Range Rover of 2008 in OBDb talks with 29 bit too. Until now the scan of such a car asked 43 addresses where nobody can answer and found at most the units that take part in OBD. Now a Jaguar or Land Rover that answers OBD with 29 bit is asked at every 18DAxxF1 from 00 to EF. Only engine and gearbox have a name, no free source names the others.
- **Search over all usual addresses at Jaguar and Land Rover, 2026-12-31**: on 11 bit every known unit is asked at an id that ends in 0 to 7 and answers 8 above it, also 760 and 761, which have no name. The search asks these 128 addresses instead of 239 and none on which a unit answers. The locking differential (795) and the level control at 7D3 stand in the OBDb sets of four models, so their names no longer say one model; neither has a recorded answer.
- **Second CAN of Jaguar and Land Rover**: [jaguar-xf-x250-can](https://github.com/fsfarmscaper/jaguar-xf-x250-can) (acfd949, CC BY-SA 4.0) shows a second CAN with 125 kbit/s at the instrument cluster of an XF of 2007 to 2015. It names pins 6 and 14 of the OBD socket for the fast one and no pins for the slow one. No free source says that pins 3 and 11 carry it, so nothing is asked there.
- **Only named**: 148 rows are proven on one car or for one model line only, or are cameras, radar and headlights (24 of the Volkswagen group, 23 of them from one e-tron GT, 12 of Toyota, 10 of them behind 750 and 2 of the Yaris iA, 12 of Hyundai and Kia, 7 of them from one Ioniq Electric, 9 of BMW, 1 of the Porsche Macan, 4 of MG and 3 of GM without a recorded answer, camera and radar of the MG5, 13 of Subaru, 11 of them of the Solterra, 60 of the newer Volvo and Polestar, which are asked once one of their units has answered, 3 of the Mazda 6e, 1 of the Mazda MX-5, 1 of the smart electric drive, 1 of the Giulia Quadrifoglio, 1 of the Jaguar I-Pace, 1 of Honda). No scan asks them by itself, so other cars do not wait for them. The full address sweep shows them by name when the VIN gives the make; units that answer on another id than the request plus 8, as at VAG, are out of its reach. Porsche has a sweep of its own for that.
- **Search over all usual addresses at Porsche, 2026-12-31**: outside OBD every known unit answers at request plus 6A (hex). The recorded scan of one Panamera 970 of 2010 (`970.ptrace`, [owis](https://github.com/brstic/owis) at f67827f2, MIT) shows it at 19 units, OBDb at twelve on the later models. Through an ELM327 or an OBDLink the generic search heard them, but gave them only a number. Through a raw CAN interface it tried 1, 8, 20, 40 and 80 above the request and found none of them unless a list named it; it tries 6A now as well, which also helps the Volkswagen group. The search for a Porsche asks every known unit by its name, then 7E0 to 7E7 and 700 to 774, and leaves out the ids on which units answer. Taycan and newer cars also have units at 17FC00xx, answers at 17FE00xx (OBDb has four such pairs for the make). When one of them answers, the addresses next to the known ones are asked too (70 to 7F, 80 to 8F, B0 to BF). That is a guess about the addresses, not about the scheme; a wrong one stays silent. Nothing of this was tried on a car.
- **Panamera 970, 2026-12-31**: nine units in that recording gave a fault list, but no free source says what they are, so their names say that the task is not clear. The Volkswagen group has names at the same addresses; they are not taken over. Engine, gearbox, 753, 76F and 773 speak KWP2000. The engine refused 19 02 with 7F 19 11 before any session was opened and answered `18 00 FF 00`, so the scan of a Porsche asks that after such a refusal, and 1A 9B for part number and name. In the recording both came after 10 81, the standard session. Caruspex does not send that, so whether these units answer without it is open.
- **Asked at one model only**: units that answered on one model line are asked when the car is of that line (`data/ecu_one_model.csv`), for example 13 of the Renault 5 E-Tech, 8 of the BMW i4 and 5 of the GR Supra. 6F0, 6F2 and 6F3 of the Mustang Mach-E are among them, they lie outside the usual range.
- **Saab 9-3** (2003 to 2011, on the fast bus of pins 6 and 14): 7E1, 245 and 252 are named by two repositories or one next to a recording. 243, 244, 249, 24F and 7E3 come from firmware only, so their names say "address unconfirmed". On 740, 741, 742 and 745 control units send themselves, so nothing asks there. These cars refuse services 22 and 19 with 7F 22 11 and 7F 19 11. For the identification the scan then asks service 1A, which only reads: 90 (VIN), 97 (system name), CB, C1 and C2 (part numbers of the unit, its hardware and its software). Only this reference says what the last four mean, and the result page says so. The fault memory answers to another service (A9) only. Where it was not read, the page says so, never that there are no faults. Behind the list the scan asks 253 to 25A without a name: the infotainment module passes these on to amplifiers, CD changer, navigation and phone, but openLAN93ng and openEHU disagree on which is which.
- **Saab 9-3 on pin 1, 2026-12-31**: airbag, climate control, instruments, body, doors, seat, sunroof, soft top, parking aid, parking heater and tyre pressure sit on the single wire CAN (33.3 kbit/s), and no scan asked them. With an OBDLink MX+ it goes on there now, with any other adapter the result says that this wire was not asked. 23 units are asked: 18 from openLAN93ng (8d74b22), the soft top from openSTC (2c81787) and four of 2007 on from openEHU (191f850), all MIT and by the same author. saab-j2534-sniffer (abbfb83, MIT) names 241, 242, 246 and 248 as well, and saab-j2534-nano-probe (684dbc7, MIT) got an answer on 641 when it asked the column module of a real car for the VIN on 241, with the ignition on and without a wake-up pulse. The same address is another unit on each bus (243 is the brakes on pins 6 and 14 and the driver's door on pin 1, 245 the column module and the climate control), so a unit is told apart by its ids and its bus, also when it is cleared. Only a VIN that begins with YS3F is asked there. Not tested on a car.
- **Saab, search over all usual addresses, 2026-12-31**: it asked the generic range only and so found less than the list of the brand. Now it is the same.
- **Isuzu, 2026-12-31**: still no list. No free source names an address: OBDb has no Isuzu, and GitHub holds no diagnostic project for one with a licence. The Mazda BT-50 of 2020 on, which Isuzu builds, answers at 600, 620 and 621, but no source shows it for the D-Max, so nothing is taken over. An Isuzu gets the generic sweep.
- **GM body range, 2026-12-31**: the list held two units there (241 and 243), and nothing else of a GM was asked on 240 to 25F, not even by the search over all usual addresses. The scan now goes on behind the list with every address of that range, answers 400 higher (`GM_RX_OFFSET` in opendbc, `gm/values.py` at 992f4c6, MIT; [OBDScanner](https://github.com/parhipov/OBDScanner) at af1ca44, MIT, asks the same range on its author's Cadillac CTS). None of the GM files of opendbc has a message with an id in 240 to 25F or 640 to 65F, so a request mixes with nothing. The units have no names: which one sits where differs between the models, and the names in OBDScanner go back to a forum, a wiki and a GPL project. The front camera (24B) stays out of the normal scan, only the full search asks it.
- **Newer GM cars, 2026-12-31**: when 14DA11F1, 14DA18F1 or 14DA28F1 has answered, the scan tries the same scheme (14DAxxF1, answer 142AF1xx) at every address where some make has a unit with 29 bit. A guess about the addresses, not about the scheme; a wrong one stays silent. On a car where none of the three answers, these addresses are skipped and cost nothing.
- **GM single wire CAN (pin 1), 2026-12-31**: with an OBDLink MX+ the scan of a GM goes on there by itself and asks 240 to 25F. With every other adapter the result says that this wire was not asked. A car with units on 29 bit is not asked there and not told so. On this wire only the BCM (241) has a name: OBDScanner notes for a Trailblazer that 242 and 24F are other units there than on pins 6 and 14. A unit that already answered on pins 6 and 14 is not asked again, so another one with the same id on pin 1 is only found by the choice for pin 1 alone.
- **GM identification, 2026-12-31**: a unit that refuses 22 F187 is asked with 1A: 90 (VIN), 97 (system name), CB (part number) and C1 (first software number). opendbc and OBDScanner agree on CB and C1, OBDScanner and openLAN93ng on 97.
- **Ford Mustang Mach-E**: 24 of the 28 names are only the short names of the source (SCCM, SODL and so on), which does not say what they stand for.
- Not taken on 2026-12-22: ten Porsche addresses whose unit is unknown, eight of BMW's DS2 and UDS units with a doubtful source and, until 2026-12-30, the BMW addresses of the Toyota GR Supra. Not taken on 2026-12-23: a unit of the Fiat Ducato the source does not name, 793 of Volvo ("CVM"), and one address of a BYD Atto 3 for which the source has no answer id.
- **Hyundai, Kia and Genesis, 2026-12-30**: the list was not the whole car, and nothing was asked behind it. The scan now goes on with every other address from 700 to 7F7 that ends in 0 to 7. All known units of these makes are asked at such an address and answer 8 above it (`data/ecus/hyundai.csv`, opendbc, OBDb, canair), so the other half is left out. Units with a name come first.
- **Older units of Hyundai and Kia**: the vehicle control, the drive motor and the charger of a Kona Electric refuse service 19 with 7F 19 11 or 7F 19 12 and answer `18 00 FF 00` of KWP2000 ([carlink](https://github.com/aarontrank/carlink) at df3c185, MIT). The scan asks that after such a refusal, at these makes only. What the status says is read by the storage bits of ISO 14230-3, not by a table of the maker. The request is taken from carlink's own code. The recording it goes back to has no licence, nothing of it was copied.
- **A unit that refuses 19 02 FF** as out of range (7F 19 31) or does not answer it is asked with 19 02 08, and then for the status bits it names itself. This holds for every make. Two projects describe it for Hyundai and Kia (carlink and [dtc-utils](https://github.com/angroyer/dtc-utils) at 958e51c, MIT).
- **The name a unit gives itself**: Hyundai, Kia and Genesis keep it in F100 (opendbc `hyundai/values.py` at 992f4c6, MIT). The scan reads it when F197 is empty.
- **What stays silent there**: the airbag unit of a Kona Electric hands out its faults only in the extended session (7F 19 7F). The scan opens no session, so the page shows the refusal. On a Kia Rio of 2012 the brakes refuse 18 and 19 (dtc-utils). Newer cars can hold requests back in their gateway, and nothing here goes around that.
- **K line of older Hyundai, Kia, SsangYong and Daewoo**: no free source for the addresses. Looked at on 2026-12-30: GKFlasher (GPL-3.0), cascade-rs (its licence rules out commercial use, and it rebuilds the maker's own tester), kefico-med17-diag-actuators (MIT, but only actuator tests).
- The scan only reads (3E 00, 22 and 19, at a Saab and a Toyota also 1A, at a Hyundai or Kia also 18).
- **Toyota behind 750, 2026-12-30**: more than twenty units share the request 750 and the answer 758. A sub-address in front of every frame tells them apart, and the unit repeats it in its answer (ISO 15765-2, mixed addressing). The scan did not know them, so the body electronics, the central gateway, the smart key and others were never found. In the lists the sub-address stands in front of both ids: 40750 and 40758 are unit 40. 24 units are named: 6 by opendbc (`values.py` and `fingerprints.py`, commit 992f4c6c, MIT), 2A by recorded answers of the RAV4 in OBDb, the rest by the recordings of etnga-obd (CC BY 4.0). Those were read on one Subaru Solterra, the sister of the bZ4X, and the names say bZ4X. A scan asks 14 of them. Headlights, cameras and radar are only named; the full address sweep, which the user starts, asks them too. Only one unit is asked at a time, so the gateway gets no burst. Sub-addresses no source names are not tried.
- **Older Toyota units**: some speak KWP2000 over CAN and refuse 22 and 19. The scan finds them and reads the software number with 1A 88 01, as opendbc does. Their fault memory stays "not readable". The recordings in BETSY (alrighdee/BETSY, MIT, commit 4e804da6) show a Prius answering service 13, but only its engine, hybrid and battery units. It is not used. Checked on 2026-12-30: the project compared its formulas with the definition files of Toyota's dealer software (commits c9bf7e0d and 77393150), and comments in its code speak of an "original app" and of functions called `k.a` to `k.c`, names a code obfuscator gives. An MIT licence on such a project does not clear what it took from there. No second free source for service 13 at Toyota was found.
- **Toyota GR Supra, 2026-12-30**: BMW builds it and it is addressed like one (6F1). Asked are only the five units that answered on this model in OBDb (Toyota-GR-Supra, commit ec278c39, model years 2020 to 2022, 2025 and 2026), and only on this model. Nothing is taken over from the BMW list. What unit 40 does beyond counting kilometres is not clear, and the name says so.
- **Subaru, 2026-12-31**: a scan asked no body, keyless entry, telematics or parking aid unit of a Subaru, because no source had named one. Pleiades (MIT, 87b82ff3) lists 16 units that answered on its author's Forester Wilderness of 2022. 14 of them told their own name (F197), and nine of those were not in the list: body, brake booster, two of the keyless entry, parking aid, telematics, multifunction display and the two blind spot monitors, which are only named. The project asked all units at once and gives the answer ids; the request is 8 below, as at every other known unit of a Subaru. The names say Forester 2022, other models may lack a unit or have it elsewhere. The author holds the list for good on all models of the global platform from 2017 on, but has read one car. The airbag unit answers at 780 on that car as on the Solterra.
- **Subaru behind 750, 2026-12-31**: the tyre pressure unit 2A answered on the BRZ (2013, 2015, 2019, 2024) and the Solterra (2023 to 2025) in OBDb, so every Subaru is asked for it. The other 21 are those etnga-obd read on a Solterra. A scan asks 12 of them at a Solterra, which its VIN tells, and at no other Subaru. The Uncharted and the Trailseeker (E-Outback) come from Toyota as well, but no free source has read one; there the search over all usual addresses asks them.
- **Search over all usual addresses at Subaru, 2026-12-31**: the list first, then every other address from 700 to 7F7 that ends in 0 to 7: 150 instead of 239. All known units of a Subaru are asked at such an address and answer 8 above it. The unit page has an entry of its own for cars that tell no VIN. Nothing was tried on a car.
- **Subaru with the K line, up to about 2007**: nothing built. The free sources (esphome-subaru-ssm2, ssm-logger, both MIT) name one address of Subaru's own protocol SSM, 10, the engine, and that one Caruspex reads over OBD. For gearbox, ABS and airbag they have none, and the projects with longer lists are GPL or take theirs from RomRaider (GPL).
- **Suzuki, 2026-12-31**: no new address. The cars OBDb recorded on CAN (17 test cases, 2007 to 2025) answer at 7E0 and 7E1 only, and one Swift of 2019 also gave a single standard value at 7E4, which the search asks anyway. esp32-jimny (MIT) found the same two units on its Jimny. Brakes, steering, body, tyre pressure and four-wheel drive of a Jimny JB74 answer at other addresses, partly far below 700, where the search does not ask. Their only origin is an owners' wiki without a licence; the Suzuki-Jimny set of OBDb and a second project take them from there or name no usable source. They are not used. GPL projects and projects without a licence were not used either.
- **Suzuki Across and Swace, 2026-12-31**: Toyota builds both, but no free source has read a control unit on an Across or a Swace. The scan asks them the Suzuki list and the usual range, not the addresses behind 750 of a Toyota.
- **Older Suzukis without CAN**: nothing built. Suzuki-SDL-Viewer (MIT) reads a Swift of 1997 over pin 9 at 7812 baud, a protocol Caruspex does not speak, and only its engine.
- **Mitsubishi from 600 to 6F8, 2026-12-31**: the four known units there (tyre pressure 600 and 500, body 620 and 504, climate control 688 and 511, instrument cluster 6A0 and 514) follow one rule: the answer is 500 plus an eighth of the distance to 600. mitsu names 620, the others have recorded answers in OBDb (2010 to 2021). No search asked there or could hear 500 to 51F. The search over all usual addresses now asks the other 27 of the range as well, but not at a car that answers OBD with 29 bit, because the evidence is of older cars. The usual scan leaves them out: these cars send in the range themselves, and which ids is known of two Outlanders only. A unit that answers there has no name, because no free source gives one.
- **Search over all usual addresses at Mitsubishi, 2026-12-31**: from 700 to 7DD the known older units answer one id above the request, none at plus 8. The generic search guessed plus 8 and also listened to every id from 700 on. But an Outlander sends 7BC fifty times a second on the CAN of the socket (recordings of 2019, and the id also on one of 2016), so the scan takes that for foreign traffic and stays with the guess: it could hear only the engine and the gearbox. The new search asks the list, 7E3 to 7E7, 600 to 6F8 and the rest with the right answer: 268 addresses. A car that answers OBD with 29 bit is asked at every 18DAxxF1 up to EF instead of the 27 unnamed ones from 600 to 6F8, 477 in all, because the Outlander from 2022 has units on both widths. Nothing is sent on 608 and 7BC.
- **Outlander PHEV and L200, 2026-12-31**: the eleven cell monitoring units (61E to 6BE) and 7E2 are asked at an Outlander of 2012 to 2021, DB at one from 2021 on, 748 at an L200 from 2023. For 7E2, 748 and DB the source does not say what they are, and the names say so. Only DB has a recorded answer.
- **Mitsubishi with the technology of Renault or Nissan, 2026-12-31**: Colt and ASX from 2023, Grandis from 2025, Eclipse Cross with electric drive and Eclipse Sportback. No free source has an answer of one of them, so nothing was taken over from the sister models. The search hears units that answer on any id from 700 to 7FF.
- **Mitsubishi with the K line**: nothing built. One MIT project (MUT-3-Tactrix-Openport-2.0-SRS-access-over-K-Line, 1dab19e9ae90) names the airbag unit of one L200 of 2011 at 58, the others only the engine.
- **Older Mitsubishi units** speak KWP2000 over CAN. The scan finds them, but no free source says how they list their faults, so their fault memory may stay "not readable".
- Looked at for Mitsubishi and left out: imiev-hacking-tools (GPL-3.0, data out of the maker's program), outlander-diag, mitsubishi-automotive-scanwize and outlander-phev-spy (no licence), diamond-controller (non-commercial licences).
- **Toyota without CAN (K line)**: nothing built. The only source found for the addresses is FletcherD/rmvci, which is GPL-3.0.

### Fault list of GM cars and the Saab 9-3

The Saab 9-3 from 2003 on refuses service 19 (7F 19 11). After that refusal the scan asks for the fault list with GM's older service A9 81, but only when the VIN begins with YS3F. That is every 9-3 from 2003 on, the convertible included (NHTSA vPIC). Until 2026-12-31 only four units were asked, those a recording shows on the fast bus. Now it is engine, gearbox and every unit of 240 to 25F on both buses: openLAN93ng names the answer id of the fault list for each of them (541 to 55F, sections 2 and 3.3). The other Saabs are not asked.

Since 2026-12-31 the 11-bit units of a GM (Chevrolet, Buick, Cadillac, GMC and the others with a VIN of GM; not Opel) are asked the same way, on 7E0 to 7E7 and 240 to 25F, for current and stored faults. [OBDScanner](https://github.com/parhipov/OBDScanner) (af1ca44, MIT, `GmDtc.kt`) reads them so and tells what happened on its author's Cadillac CTS: the body unit listed five faults. It also tells that a second read lost three of the five and still showed the end of the list. So a list with a torn line in it is asked for once more, both tries count together, and when the second one is torn as well the scan says that the memory was not read completely. A frame that vanishes without a trace stays unseen; the note under the result says that this way was not checked on a car.

Since 2027-01-01 the Opel and Vauxhall Astra H and Zafira B (VIN W0L0AH) are asked the same way. The report of a Zafira B of 2012 (issue #689) shows the unit at 245 refusing service 19 with 7F 19 11, and its units answer on GM's addresses 243 to 245, 400 higher. [CANExplorer](https://github.com/AKJ7/CANExplorer) (0c29cdc, MIT, `gmlan.py`) names GM's older services, A9 among them, as the protocol of Opel and Vauxhall. Nobody has seen an Opel answer A9 81 to Caruspex yet. Other Opels are not asked: none has shown that refusal, and from about 2019 on they have units of PSA.

- Two independent sources describe the request, the answer and its end: [gocan](https://github.com/roffe/gocan) (e0a004e, MIT, Copyright (c) 2026 Joakim Karlsson; the engine only) and [openLAN93ng](https://github.com/jbsanderson92/openLAN93ng) (8d74b22, MIT, Copyright (c) 2026 John Sanderson). Neither shows a recording, and it was not tested on a car. The result says so.
- Every fault is a CAN frame of its own, and a frame with an empty code ends the list. When that end is missing, the scan says that the memory was not read completely and names the codes it got. It never says that there are no faults.
- The engine is asked for current and stored faults, the other units for stored ones, as both sources do.
- The failure type has other numbers than in UDS (02 is a short to ground). Fourteen of them mean the same as one of UDS and get its text, the others only show the code.
- It needs an ELM327 or an STN chip. Raw CAN interfaces let only one id through, so there the note says that the adapter cannot receive the answers.
- Nothing else of service A9 is ever sent, and nothing is cleared or changed.

Size: the command line program grows by 26 KB (9,990,144 to 10,016,256 bytes), its private memory in use stays at about 1 MB; the lists are constant tables.

## Protocols of CAN sticks

Date: 2026-12-24. Only the protocol was taken as facts (numbers of requests, order of bytes); the code is Caruspex's own. Nothing was tried with a real stick yet, only against devices rebuilt in the tests.

| Source | Terms | Used for |
|---|---|---|
| [candleLight_fw](https://github.com/candle-usb/candleLight_fw) (c472b91232): `gs_usb.h`, `usbd_gs_can.c`, `can_common.c`, `config.h` | MIT, Copyright (c) 2016 Hubert Denkmair | CANable, CANtact and other sticks with this firmware (`crates/caruspex-net/src/gs_usb.rs`) |
| [ESP32RET](https://github.com/collin80/ESP32RET) (8865547d17), [M2RET](https://github.com/collin80/M2RET), [SavvyCAN](https://github.com/collin80/SavvyCAN) (39045e315d) | MIT, Copyright (c) Collin Kidder | GVRET over USB and Wi-Fi (`crates/caruspex-net/src/gvret.rs`) |
| Lawicel CANUSB manual | Public document of the maker, facts only | "L", opening the channel to listen only (SLCAN) |

Looked at and left alone: the WiCAN firmware (GPL-3.0), python-can (LGPL-3.0), `gs_usb.c` of the Linux kernel (GPL-2.0) and the firmwares of the CANable maker (licence unclear). The Intrepid library libicsneo has a clause that allows it with Intrepid's own hardware only.

## Diagnostic plugs of trucks and motorcycles

Date: 2026-12-24. Facts only. Not checked on a vehicle.

| Source | Terms | Used for |
|---|---|---|
| [Copperhill Technologies on SAE J1939-13](https://copperhilltech.com/blog/sae-j193913-offboard-diagnostic-connector-deutsch-hd1091939-/) | Public, facts only | Black and green 9-pin plug: which fits which socket |
| [Regulation (EU) No 44/2014](https://eur-lex.europa.eu/eli/reg_del/2014/44/oj), Annex XII, as amended by (EU) 2018/295 | EU law, reuse allowed | Common plug of motorcycles (ISO 19689) |
| [Harley-Davidson cable of Autotuner](https://us.autotuner.com/products/harley-davidson-obd-4-6-pin-cable) | Public, facts only | Years of the 4-pin and the 6-pin plug; sellers differ |

## Addresses and services of radio adapters

Date: 2026-12-24. Facts only: an address, a port, the number of a Bluetooth service, a name. Not tried with these adapters.

| Source | Terms | Used for |
|---|---|---|
| [WiCAN documentation](https://docs.meatpi.com/) of the maker | Public, facts only | WiCAN: Bluetooth LE service FEE0, its name and that it wants a passkey, Wi-Fi 192.168.80.1:3333 |
| [ESP32RET](https://github.com/collin80/ESP32RET) (8865547d17) | MIT | Macchina A0: ELM327 on port 1000, GVRET on 23 |
| [gocan](https://github.com/roffe/gocan) (e0a004e6a9) | MIT | OBDX Pro: 192.168.4.1:23 |
| [Page of the first OBDLink WiFi](https://www.scantool.net/obdlink-wifi-scan-tool/) | Public, facts only | 169.254.1.10:23 |
| [LTSupportAutomotive](https://github.com/mickeyl/LTSupportAutomotive) (bd929fd752) | MIT | UniCarScan as an ELM327 adapter |

## J1939 parameters

| Source | Terms | Used for |
|---|---|---|
| [voltage_j1939 0.1.0 database](https://docs.rs/crate/voltage_j1939/0.1.0/source/src/database.rs) | MIT | J1939 SPN 185 (average fuel economy, PGN 65266, bytes 5 and 6, 1/512 km/l per bit) |

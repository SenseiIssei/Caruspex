# Sources for fault codes, control units and live values

Date of the last look: 2026-12-10. This page lists every source that was looked at for manufacturer codes (P1, P30 to P33, C1, C2, B1, B2, U1, U2), generic codes, control unit addresses and live value packs: what it holds, under which terms, and whether Caruspex uses it. The binding rules are in [legal-review.md](legal-review.md).

## Rules

- Only free sources: public domain, CC0, CC BY, CC BY-SA (kept apart, with licence and origin) and MIT. No GPL lists, no paid databases, no text from forums, workshop manuals or standards.
- From a source comes only the fact: which code stands for which part and fault. The texts are Caruspex's own, put together from phrases in all 18 languages.
- A code is **confirmed** when two independent sources give the same meaning: two bulletins with their own number from different months, or a bulletin and one of GM's OBD documents. A revision of a bulletin, or the same bulletin filed once per brand, counts once. Everything else is **single**, and the app says "Meaning from one source".
- Nothing here was tried on a car. The bulletins and documents are for the US market; on a car for another market a maker may use a code differently.

## Used

| Source | Terms | Content and years | Used for |
|---|---|---|---|
| [NHTSA manufacturer communications](https://static.nhtsa.gov/odi/ffdd/tsbs/), data set `TSBS_RECEIVED_*` | US government data, public domain | About 262,000 bulletins from 1995 to 2026, new ones every day. Summary, make, model, model year, number, date. New since the last import: the file 2025 to 2026 | Manufacturer codes of 16 families |
| [NHTSA, full bulletins](https://static.nhtsa.gov/odi/tsbs/) (PDF) | Published by the authority, written by the makers. Facts only, no wording | One PDF per bulletin, mostly from 2013 on. 1,092 were read, where the summary names a code without its meaning. 159 were not found at the address the pattern gives | Manufacturer codes, meaning and failure type |
| [GM OBD documents](https://gsi.ext.gm.com/gmspo/mode6/) (PDF) | Published by GM for the emission rules, free to read, copyright GM. Facts only, no wording | Model years 1996 to 2025, one document per engine, gearbox or hybrid group. 16 were read, 11 of them name codes that are in the table now | Manufacturer codes of GM. All documents together count as one source |
| [OBDex](https://github.com/foerbsnavi/OBDex) | CC0 1.0 | Generic codes only, no manufacturer codes. Unchanged since the last import (commit 9ba1ffa, 2026-11-07) | Generic codes (SAE J2012 numbering) |
| [OBDb](https://github.com/OBDb) | CC BY-SA 4.0, kept apart with its licence | Control unit addresses and live values per model, no fault codes | Control units (addresses as facts), value packs |
| [opendbc](https://github.com/commaai/opendbc) | MIT | CAN signals per make | Control units, value packs |
| [OVMS](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3), [evDash](https://github.com/nickn17/evDash) | MIT | Battery values of electric cars | Value packs, control units |
| [model3dbc](https://github.com/joshwardell/model3dbc) | MIT | Tesla Model 3 and Y | Value pack |

## Usable, not used yet

| Source | Terms | What is in it | What is missing |
|---|---|---|---|
| NHTSA bulletins, makes without a family in Caruspex | as above | Isuzu 32 new codes, Saab 19, Suzuki 12 | A family in `tools/dtc/brands.py` and checking row by row |
| NHTSA bulletins, rest of the known families | as above | Codes that a bulletin only names, without a meaning. Most are with Chrysler, Ford, GM and VAG; Jaguar and Land Rover have about 75, Porsche about 10 | The full PDF of more bulletins |
| GM OBD documents, the other years | as above | About 100 more documents, 1996 to 2024, and 285 names from the documents read that did not fit a phrase cleanly | More phrases, reading the tables of older documents |
| [NHTSA complaints](https://static.nhtsa.gov/odi/ffdd/cmpl/) | US government data, public domain | What owners report: make, model, year, component, free text | Planned as PLAN 24.1. Counting only, no text, place or VIN is taken over |

## Not usable

| Source | Why |
|---|---|
| Ford OBD summaries (fordservicecontent.com) | The server refuses automated downloads (403). That is respected, no detour |
| GPL scan tools and their code lists | Licence does not fit |
| Code lists on GitHub without a licence | No right to use them |
| Forums, workshop manuals, paid code databases | Copyright or database right |
| SAE J2012, ISO 15031-6, SAE J1979-2, ISO 27145 | Paid standards, their text is protected |
| Wikidata | No property for fault codes |
| EU type approval rules (Regulation (EU) 2017/1151) | Ask for codes in the standard format, but list no meanings |
| BMW and Mini bulletins at NHTSA | Name BMW's own fault memory numbers such as 20A508, no P, B, C or U codes |
| Volvo bulletins at NHTSA | Mostly trucks; the few codes of cars are in, trucks are left out |
| Opel, Renault, Dacia, Peugeot, Citroën | No free source found. Not sold in the USA, so there are no bulletins; GM's documents do not hold for Opel cars |

## Where each row is checked again

Every row of [brand_codes.csv](../tools/dtc/brand_codes.csv) names up to four sources in its last column: the NHTSA number of a bulletin, or `GM-` and the number of the OBD document. The bulletin behind a number is at `https://static.nhtsa.gov/odi/tsbs/<year>/MC-<number>-0001.pdf` or `-9999.pdf`; the year in the address is the one the authority received it in and can differ from the date on the bulletin by one.

Two things to know when checking:

- A bulletin often writes a body, chassis or network code with a failure type byte, such as B1560-13. Caruspex reads that byte from the car and shows it apart, so the row names only the part.
- The VAG family also rests on bulletins from Bentley, Lamborghini and Porsche, whose cars share control units with Audi and Volkswagen. Porsche also has a family of its own. A Porsche car only gets what a Porsche bulletin names, nothing is taken over from VAG.

## Numbers

Manufacturer codes per family, before and after the two imports of 2026-12-10 (the second one added Porsche and Jaguar/Land Rover). "Own" are the codes written out in `tools/dtc/brands.py`.

| Family | Before | After | Own | Confirmed before | Confirmed after | Single after |
|---|---|---|---|---|---|---|
| VAG (VW, Audi, Seat, Skoda) | 64 | 235 | 57 | 2 | 57 | 121 |
| BMW/Mini | 0 | 0 | 0 | 0 | 0 | 0 |
| Mercedes-Benz/Smart | 3 | 59 | 1 | 0 | 12 | 46 |
| Ford | 109 | 122 | 80 | 14 | 18 | 24 |
| Mazda | 4 | 37 | 1 | 1 | 22 | 14 |
| GM | 39 | 904 | 39 | 0 | 11 | 854 |
| Opel/Vauxhall | 0 | 0 | 0 | 0 | 0 | 0 |
| Toyota/Lexus | 38 | 95 | 28 | 3 | 33 | 34 |
| Honda/Acura | 58 | 68 | 28 | 11 | 17 | 23 |
| Nissan/Infiniti | 81 | 132 | 44 | 8 | 17 | 71 |
| Hyundai/Kia | 17 | 58 | 7 | 6 | 28 | 23 |
| Renault/Dacia | 0 | 0 | 0 | 0 | 0 | 0 |
| Peugeot/Citroën | 0 | 0 | 0 | 0 | 0 | 0 |
| Fiat/Alfa Romeo | 47 | 74 | 0 | 33 | 39 | 35 |
| Chrysler/Dodge/Jeep/Ram | 239 | 425 | 0 | 196 | 335 | 90 |
| Volvo | 0 | 4 | 0 | 0 | 1 | 3 |
| Subaru | 16 | 35 | 8 | 0 | 4 | 23 |
| Mitsubishi | 7 | 14 | 5 | 0 | 1 | 8 |
| Porsche | 0 | 91 | 0 | 0 | 9 | 82 |
| Jaguar/Land Rover | 0 | 59 | 0 | 0 | 14 | 45 |
| **Total** | **722** | **2412** | **298** | **274** | **618** | **1496** |

Of the codes that rested on one bulletin before, 20 have a second one now and are confirmed.

Generic codes: 31 that only OBDex gave before are now also named by a bulletin and count as confirmed (2,058 confirmed, 5,978 from one source). The list is in [uncertain.md](../data/dtc/uncertain.md).

Control units: 303 addresses in 21 families, see [Control unit addresses](#control-unit-addresses). Value packs from `data/pids`: 6 (demo car, Hyundai Ioniq 28, Kona and Kia e-Niro, Nissan Leaf, Renault Zoe, Tesla Model 3 and Y).

Size: the command line program grows from 9.59 to 9.91 MB (9.80 MB without Porsche and Jaguar/Land Rover), its private memory in use stays at about 1 MB (demo car, `read`), because the tables are constant data that is only paged in when a code is looked up. The public site is 390 MB with the 31 new code pages per language; GitHub Pages allows 1 GB.

## Control unit addresses

`data/ecus` holds 303 addresses in 21 families (74 in 10 before 2026-12-10). An address is only taken when the source says which unit it is: by its name in opendbc, OVMS or evDash, or by signals in OBDb that belong to one unit only. 131 rows rest on OBDb alone. Nothing here was tried on a real car by Caruspex. The sources with commit and date are in the head of every file, the source of each row in its `note` column, with the models and years it was seen on.

A scan asks only the list of the car's own brand. The times are calculated for a car where no unit answers, the slowest case: 0.4 s of waiting per unit plus about 20 ms per adapter command through an ELM327; through raw CAN 16 units are asked at once. Each unit that answers adds its own reading time. Families marked "new" used the sweep over 239 addresses before, about 148 s through an ELM327 and 6 s through raw CAN.

| Family | Before | Now | of these 29 bit | ELM327 | Raw CAN | Left out, because the source does not say clearly which unit it is |
|---|---:|---:|---:|---:|---:|---|
| Honda/Acura | new | 21 | 20 | 15 s | 0.8 s | 17, 1D, 40, CB and 14DA28F1 of the Acura ZDX and Honda Prologue (GM technology) |
| Mercedes-Benz/Smart | new | 12 | 0 | 7 s | 0.4 s | 7E5 (mixed signals), 60A (odometer only) |
| Chrysler/Dodge/Jeep/Ram | new | 23 | 8 | 15 s | 0.8 s | 763 (high beam and wiper), 7AB (satellites) |
| Volvo | new | 28 | 11 | 18 s | 0.8 s | 1DD01601, 1DD01638, 1DD01801, 1DD01A01, 791, 793, 794, 797, 7C0 |
| Fiat/Alfa Romeo/Lancia | new | 8 | 4 | 5 s | 0.4 s | 42, 44 and 47 of the 500e (OBDb and OVMS disagree) |
| Subaru | new | 15 | 0 | 9 s | 0.4 s | 7C0 (fuel level only) |
| Jaguar/Land Rover | new | 43 | 0 | 27 s | 1.2 s | 716, 760, 761, 7C3 |
| Mitsubishi | new | 21 | 3 | 13 s | 0.8 s | 7E2, 748, the cell monitoring units 61E to 6BE |
| Porsche | new | 13 | 0 | 8 s | 0.4 s | 71E, 767 |
| Peugeot/Citroën | 2 | 10 | 0 | 6 s | 0.4 s | 6B6 front radar (the source does not give its answer id) |
| MG | new | 13 | 0 | 8 s | 0.4 s | 7E2, 784 |
| Opel/Vauxhall | new | 6 | 0 | 4 s | 0.4 s | none |
| Nissan/Infiniti | 6 | 16 | 5 | 10 s | 0.4 s | 723, DA of the Ariya |
| Mazda | 6 | 14 | 0 | 9 s | 0.4 s | 723, 733, 793, 7B0, 7B3, 7C0, 7E3, 7E6, 600 to 621 |

Unchanged: VAG 11, Renault 11, BMW 9, Toyota 9, Hyundai/Kia 9, Ford 7, GM 4.

- **Suzuki** has no list: the sources only know the engine (7E0), and the generic sweep finds more than that.
- **Opel**: the list fits the models of the PSA and Stellantis era. Older ones built on GM technology answer on other ids, there the sweep over all usual addresses (a choice on the page) finds more.
- **Volvo**: eight 11-bit rows have no recorded answer. Their answer id is the request plus 8, the scheme of the other rows, and their notes say so.
- **Two widths on one car**: Volvo, the newer Nissan and Mitsubishi models and some others answer OBD on 11 bit and other units on 29 bit, or the other way round. The scan changes the adapter between both (two more commands per unit) and puts it back on the width of the OBD connection; a raw CAN interface hears both at once. An adapter that refuses the change reports those units as not reachable.
- The scan only reads (3E 00, 22 and 19).

Size: the command line program grows by 26 KB (9,990,144 to 10,016,256 bytes), its private memory in use stays at about 1 MB; the lists are constant tables.

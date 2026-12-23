# Generic fault codes: tiers and codes left out

How sure each generic code in `tools/dtc/extended.csv` is, and which codes of the obdex data set
(CC0, https://github.com/foerbsnavi/OBDex, data of 2026-11-07) are not in the table and why. Codes
that are not in the table still show the group meaning of their range in the app.

## Tiers

- **confirmed**: obdex and a manufacturer document name the code with the same meaning: the GM OBD
  descriptions (https://gsi.ext.gm.com/gmspo/mode6/pdf/, 117 documents) or a bulletin or investigation
  document in the public NHTSA archive (https://static.nhtsa.gov/odi/, 2171 documents). Checked by script
  on 2026-11-20 in two passes; the second pass reads abbreviations and synonyms (Ckt, Sw, Sol, ECT, IAT,
  LF/RF and so on). The code must appear in the document with the words of the part and every side or
  position word (left, rear, intake, upstream) next to it.
- **single**: only obdex defines the code, and obdex does not itself say that the title is missing from
  the public J2012 lists. The app and the reports show "Meaning from one source" next to the text.
- The 1379 written-out codes in `tools/dtc/generic.py` predate this work and carry no tier.

| Block | Written out | Confirmed | One source |
|---|---:|---:|---:|
| B0000-B0FFF | 6 | 18 | 208 |
| C0000-C0FFF | 5 | 147 | 437 |
| P0000-P09FF | 887 | 532 | 1004 |
| P0A00-P0FFF | 10 | 512 | 750 |
| P2000-P29FF | 316 | 549 | 1397 |
| P2A00-P2FFF | 3 | 128 | 1079 |
| P3400-P34FF | 66 | 10 | 78 |
| U0000-U0FFF | 86 | 143 | 821 |
| U3000-U3FFF | 0 | 19 | 153 |
| **Total** | **1379** | **2058** | **5927** |

Confirmed on 2026-12-10 (31 codes): the NHTSA bulletins read for the manufacturer codes
(`docs/code-sources.md`) name them with the same part. Candidates were found by script, 46 were read by
hand, the ones that differ in a side, a letter or the part stayed single. Codes and NHTSA number:

- C0030, C0036, C0039: 10218284
- C0033: 11018617
- C0034: 10223956
- C0037, C003A: 11037585
- C0077: 10118193
- P006C: 11020609
- P016C: 10196551
- P04D9, P04DA: 10217410
- P0A82, P0A97: 10176573
- P0CF3: 11033326
- P20FB: 11004840
- P240F: 10125617
- P24A2: 11035162
- P26C3: 10106929
- P2765: 10118306
- P3498, P3499, P349A, P349B, P349C, P349D, P349E, P349F: 10145466
- U0180: 10088181
- U0565: 11000896
- U3001: 10146054

To promote a code from single to confirmed: find a second source that names it with the same meaning,
change its tier in `tools/dtc/extended.csv` and run `py -I tools/gen_dtc.py`.

Ford's OBD summaries (fordservicecontent.com) refuse automated downloads (403) and were not used.

## Existing entries with disagreeing sources

- **C0040, C0045**: removed. Caruspex listed them as wheel speed sensors right front and left rear (GM's
  use). obdex and NHTSA bulletins from 2018 and 2023 give brake pedal switch A and brake pressure sensor B.
- **C0035**: kept for now, owner to decide. Caruspex and GM: left front wheel speed sensor; obdex: right
  front wheel speed sensor supply. The demo car and several tests use C0035 as a wheel speed fault.

## Left out

**obdex itself doubts the title (102)**: its description says the number is absent from the public
J2012 lists or unverified (often a maker uses the number for something else):

B0007, B0014, B0015, B0023, B0025, B0034, B00C7, B0182, B0186, B0205, B0220, B0223, B0231, B0252, B0258, B0270, B0283, B0288, B0292, B0325, B0342, B0420, B0440, B0445, B0450, B0455, B0500, B0501, B0503, B0520, B0530, B0531, B0533, B0540, B0560, B0580, B0610, B0700, B0920, B0960, C0111, C0128, C0131, C0136, C0148, C0151, C0156, C0158, C0173, C0202, C0238, C0240, C0244, C0265, C0268, C0279, C0288, C0301, C0307, C0420, C0440, C0445, C0460, C0496, C054B, C0670, C0680, C0712, C0735, C0745, C0852, C0860, C0900, C0916, C0952, P08E2, P08E3, P0B8F, P0B94, P0BBC, P0E1D, P0E91, P0E9B, P0EAD, P20A7, P241E, P24FD, P25E8, P278E, P28EF, P2C06, P2CC8, P2D08, P2DCD, P34C0, U0097, U0136, U019C, U0474, U056B, U3014, U355F

**Contradicted by makers, airbags (51)**: B0100 to B0124 and B0127 to B0134, taken out on 2026-12-23. obdex
gives them as cameras, sensor cleaning and power outlets, all of them alone. Bulletins at the NHTSA use the first
of these numbers for airbags:

- Toyota and Lexus B0111 and B0116: side airbag squib circuit open (10024292, 10024642, 10033625)
- Maserati B0114 and B0115: curtain airbag left and right, resistance too high (11000726, 11011977); B0100: internal
  fault of the airbag control unit (11018749)
- GM B0101, B0104 and B0105: set in the airbag control unit, meaning not named (10013508, 10020754)

A text that sounds harmless is worse here than none, so the whole block has the group text "Meaning depends on the
maker, may concern the airbag system" with the severity and the help of the airbags. That also covers numbers in it
no bulletin names. B0125 (night vision) and B0126 (driver monitoring camera) stay, bulletins of Jeep and GM use them
that way. B0140, B0152, B0154, B0164 and B0200 keep their texts, but belts and airbags count as restraint system
with high severity now, not as comfort electronics. The rest of B0150 to B0FFF is called "Body, comfort and
restraint systems", because GM's airbag control unit sets B059A (10139146).

**No meaning (1)**: P0FFF, obdex marks it as undefined.

**Left out for wording (13)**: the meaning is clear, but the composed text would split it
(NOx sensor slow or delayed response low to high and high to low, clutch pressure "performance/too low");
each needs a phrase of its own: P22F9, P22FA, P22FC, P22FD, P23BF, P23C0, P23C2, P24F4, P24F5, P2857, P2858, P2859, P285A.

Some groups in obdex look like guesses rather than SAE codes (for example parts of B0400 to B09FF,
C0100 to C04FF and C0800 to C09FF); where obdex says so itself they are left out above, the rest are in the
single tier. The few confirmed codes there (C0186, C0196, C0242, C0245, C0277, C0287, C0306, C0387, C0455,
C0800, C0870, B0125, B0158, B0159) follow GM's use and may mean something else on other makes.

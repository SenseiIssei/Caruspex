# Defects found at roadworthiness tests, per model generation

`defects.z` is written by `tools/gen_defects.py` (the file layout is described there) and read by
`crates/caruspex-vehicles/src/defects.rs`. Do not edit it by hand.

| Source | Terms | Address |
|---|---|---|
| DVSA, the Driver and Vehicle Standards Agency of Great Britain: "Anonymised MOT tests and results", tests of 2024 | Open Government Licence v3.0 (named on the data set) | https://www.data.gov.uk/dataset/c63fca52-ae4c-4b75-bab5-8b4735e1a4c9/anonymised-mot-tests-and-results |

The data set asks for no wording of its own, so the sentence of the licence applies, and the app shows it next to
the numbers: Contains public sector information licensed under the Open Government Licence v3.0,
https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/

The files of the DVSA are anonymous: no number plate, no VIN, no owner. Only sums go into this folder: how many
tests of a generation there were at an age or a mileage, and at how many of them a kind of defect was found. A sum
over fewer than 500 tests is left out.

Some names in the British file stand for two cars that have little in common (a BMW 218 is a coupe or a van like
Active Tourer, a Transit until 2018 also a Transit Custom). Tests under such a name count for no generation, and
neither do those of a car that fits two generations. So some common cars have no numbers, or only for some ages.

What the numbers are: statistics of one country and one year. They say what inspectors found at other cars of the
generation. They say nothing about one car, and they are not the opinion of the DVSA.

Not used: the defects of the Dutch RDW (2u8a-sfar, a34c-vvps, CC0). They are listed by number plate without the
model, and the server does not join tables, so shares would need the plates of millions of cars.

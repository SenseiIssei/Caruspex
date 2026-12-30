# Recalls per model generation

`recalls.z` is written by `tools/gen_recalls.py` (the file layout is described there) and read by
`crates/caruspex-vehicles/src/recalls.rs`. Do not edit it by hand.

| Source | Terms | Address |
|---|---|---|
| RDW, the Dutch vehicle authority: "Terugroep_actie", "Terugroep_voertuig_merk_type", "Terugroep_actie_risico", "Terugroep_actie_status", "Gekentekende_voertuigen" | CC0 1.0 (named per data set on data.overheid.nl) | https://opendata.rdw.nl (af5r-44mf, mu2x-mu5e, 9ihi-jgpf, t49b-isb7, m9d7-ebf2) |
| NHTSA, the US road safety authority: flat files of all recalls | US government work, public domain (named so on the data set "Recalls Data") | https://static.nhtsa.gov/odi/ffdd/rcl/, https://data.transportation.gov/d/6axg-epim |

Neither source asks to be named; the app names both next to the list, with the day of the download.

The Dutch data does not say which years of a model a recall means. The years come from a random sample of
up to 120 of the cars concerned per recall and download: only how many cars there are per make, trade name and year of first
registration is kept. No number plate, VIN or other data of a single car is in this folder or in the programs.

The texts are the authorities' own, in their language, shortened at the end of a sentence. A recall listed for a
generation often concerns only some of its cars; only the maker can tell from the VIN.

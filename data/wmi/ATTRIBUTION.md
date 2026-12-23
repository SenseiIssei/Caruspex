# WMI codes after Wikibooks

The file `wmi.csv` in this folder lists world manufacturer identifiers (the
first three characters of a VIN) after the page
[Vehicle Identification Numbers (VIN codes)/World Manufacturer Identifier (WMI)](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_(VIN_codes)/World_Manufacturer_Identifier_(WMI))
on Wikibooks, revisions 4686143 of 2026-12-09 and 4687782 of 2026-12-20 (the
rows under "Round 6"), by the Wikibooks contributors
(the authors are listed in the
[page history](https://en.wikibooks.org/w/index.php?title=Vehicle_Identification_Numbers_(VIN_codes)/World_Manufacturer_Identifier_(WMI)&action=history)).
The page and this adaptation are licensed under the
[Creative Commons Attribution-ShareAlike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/)
licence, see `LICENSE` next to this file. This folder is not covered by the
MIT licence of the Caruspex code.

Changes made: only the code and the maker were taken. The maker names as
Caruspex shows them, the brand lists and the rules for the model year and
the model code are Caruspex's own. `tools/gen_wmi.py` turns the file into
`crates/caruspex-vehicles/src/generated/wmi_cc_by_sa.rs`.

The brands of the factories under "Round 6" were checked against the vehicle
register of Ukraine (Ministry of Internal Affairs of Ukraine, data set
06779371-308f-42d7-895e-5a39833375f0 on https://data.gov.ua, Creative Commons
Attribution). Only counts per code, brand and year were taken, no VIN. A brand
is listed when it has at least about one percent of the cars of its code; SEAT
(91 of 18481 cars with Y6U) is the one exception.

The rows under "Spanish vehicle register" (UA8, ZSN, LX4, VGP, ZD6) and the
second brand of VSC (79 Peugeot, 3 Talbot) come from
the MATRABA microdata of new registrations and changes of owner. Origen de los
datos: Dirección General de Tráfico (DGT), Ministerio del Interior, files of
March 2025 to October 2026,
[new registrations](https://datos.gob.es/es/catalogo/e00003801-microdatos-de-matriculaciones-de-vehiculos-mensual)
and
[changes of owner](https://datos.gob.es/es/catalogo/e00003801-microdatos-de-transferencias-de-vehiculos-mensual),
under the
[Creative Commons Attribution 4.0 International](https://creativecommons.org/licenses/by/4.0/)
licence. Changes made: the cars were counted per code and brand, only which
brand belongs to a code was taken. The DGT does not take part in Caruspex and
does not endorse it.

Only codes that neither NHTSA vPIC (public domain) nor Wikidata (CC0) have,
or whose brands they do not settle, are in this file. The table in `crates/caruspex-vehicles/src/vin.rs` holds
the codes those sources confirm and is under the MIT licence of the code.

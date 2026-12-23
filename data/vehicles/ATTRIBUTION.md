# Sources of the vehicle catalog

Every newer row names its source in the last column. The files of this folder
are under the MIT licence of the Caruspex code, with one exception:

## Files under CC BY-SA 4.0

The files `world_*.csv` list cars that were sold outside Europe and North
America, or that are older or rarer than the rest of the catalog. Most of
their years, model codes, names and engines are taken from articles of
Wikipedia by the Wikipedia contributors. Every row names the article with its
language (English where none is given) and its revision; the authors are in
the page history of the article
(`https://en.wikipedia.org/w/index.php?title=ARTICLE&action=history`).

The articles and this adaptation are licensed under the
[Creative Commons Attribution-ShareAlike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/)
licence (`LICENSE-CC-BY-SA-4.0` next to this file), and so are the rows made
from them in `crates/caruspex-vehicles/src/generated/catalog.rs` (the part
after the line that says so).

Rows of these files that name another source, and counts named next to an
article, are from open data:

- Motor Vehicle Register, NZTA Waka Kotahi, New Zealand, CC BY 4.0
- Ajoneuvojen avoin data, Traficom, Finland, CC BY 4.0
- Microdatos de matriculaciones, DGT, Spain, and the vehicle register DNRPA,
  Argentina, CC BY 4.0
- vehicle register of the Ministry of Internal Affairs, Ukraine
  (data.gov.ua), CC BY
- vehicle licensing statistics, Department for Transport, United Kingdom,
  Open Government Licence v3.0
- fuel consumption lists, Ministry of Land, Infrastructure, Transport and
  Tourism, Japan, Public Data License 1.0, edited
- Gekentekende voertuigen, RDW, Netherlands, and Wikidata, CC0 1.0
- vehicle registers of Malaysia (data.gov.my, CC BY 4.0) and of single
  regions of Colombia (datos.gov.co, CC BY-SA 4.0)
- vPIC and the complaints and recalls of NHTSA, and the fuel economy data of
  the EPA, USA, works of the US government

Names and years of some Japanese and Indian Suzuki after the Suzuki Digital
Library and the annual reports of Maruti Suzuki, facts only.

Changes made: only facts were taken and written into the columns of the
catalog. Body type, the diagnostic socket, the bus and the notes are
Caruspex's own.

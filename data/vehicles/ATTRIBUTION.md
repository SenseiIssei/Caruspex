# Sources of the vehicle catalog

Every newer row names its source in the last column. The files of this folder
are under the MIT licence of the Caruspex code, with one exception:

## Files under CC BY-SA 4.0

The files `world_*.csv` list cars that were sold outside Europe and North
America, or that are older than the rest of the catalog. Their years, model
codes, names and engines are taken from articles of the English Wikipedia by
the Wikipedia contributors. Every row names the article and its revision; the
authors are in the page history of the article
(`https://en.wikipedia.org/w/index.php?title=ARTICLE&action=history`).

The articles and this adaptation are licensed under the
[Creative Commons Attribution-ShareAlike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/)
licence (`LICENSE-CC-BY-SA-4.0` next to this file), and so are the rows made
from them in `crates/caruspex-vehicles/src/generated/catalog.rs` (the part
after the line that says so).

Changes made: only facts were taken and written into the columns of the
catalog. Body type, the diagnostic socket, the bus and the notes are
Caruspex's own.

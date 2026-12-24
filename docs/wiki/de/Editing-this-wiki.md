<!-- en: c79a2a32 -->
# Dieses Wiki bearbeiten

Dieses Wiki entsteht aus dem Ordner [docs/wiki](../wiki) des Repositorys. **Bearbeite es nicht in der Weboberfläche**: Das
nächste Update würde es überschreiben. Eröffne stattdessen einen Pull Request oder [sag mir](Reporting-a-problem.md), was
falsch ist.

## Wie eine Seite geschrieben wird

- Der Dateiname ist der Titel: Aus `Health-check.md` wird „Health check“. Die erste Zeile wiederholt ihn als Überschrift.
- Links sind relativ: `Glossary.md#adapters` für eine Seite, `../ARCHITECTURE.md` für ein Dokument,
  `../screenshot-live.png` für ein Bild.
- Zahlen, die es anderswo gibt, werden nicht eingetippt. Ein Platzhalter in doppelten geschweiften Klammern holt sie aus der
  Quelle, siehe `FACTS` in [tools/wiki.py](../../tools/wiki.py).
- Jede Seite steht in `_Sidebar.md`.
- Beschreibe die veröffentlichte Version, nur was stimmt, und sag, was nicht getestet wurde.

## Andere Sprachen

Jede Sprache hat einen Ordner mit denselben Dateinamen, zum Beispiel `docs/wiki/de/Health-check.md`. Seine Seiten haben
dieselben Überschriften in derselben Reihenfolge, und ihre Links bleiben genau wie auf der englischen Seite, Anker
eingeschlossen. Die erste Zeile enthält den Fingerabdruck der übersetzten englischen Seite:

```bash
python tools/wiki.py --stamp de/Health-check.md
```

Wenn sich die englische Seite später ändert, bekommt die Übersetzung oben einen Hinweis, bis sie jemand aktualisiert.

## Prüfen

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

Der erste Befehl findet tote Links, fehlende Seiten und falsche Namen. Der zweite schreibt die fertigen Seiten zum Anschauen.
Nach dem Merge kopiert der Workflow [wiki.yml](../../.github/workflows/wiki.yml) sie hierher.

<!-- en: c79a2a32 -->
# Deze wiki bewerken

Deze wiki wordt gemaakt uit de map [docs/wiki](../wiki) van de repository. **Bewerk hem niet in de webinterface**: de volgende
update zou dat overschrijven. Open in plaats daarvan een pull request, of [laat me weten](Reporting-a-problem.md) wat er niet
klopt.

## Hoe een pagina geschreven is

- De bestandsnaam is de titel: `Health-check.md` wordt "Health check". De eerste regel herhaalt die als kop.
- Links zijn relatief: `Glossary.md#adapters` voor een pagina, `../ARCHITECTURE.md` voor een document,
  `../screenshot-live.png` voor een afbeelding.
- Getallen die elders al bestaan, worden niet ingetypt. Een plaatshouder tussen dubbele accolades haalt ze uit de bron, zie
  `FACTS` in [tools/wiki.py](../../tools/wiki.py).
- Elke pagina staat in `_Sidebar.md`.
- Beschrijf de gepubliceerde versie, alleen wat waar is, en zeg wat niet getest is.

## Andere talen

Elke taal heeft een map met dezelfde bestandsnamen, bijvoorbeeld `docs/wiki/de/Health-check.md`. De pagina's daarin hebben
dezelfde koppen in dezelfde volgorde, en hun links blijven precies zoals op de Engelse pagina, ankers inbegrepen. De eerste
regel bevat de vingerafdruk van de Engelse pagina die vertaald is:

```bash
python tools/wiki.py --stamp de/Health-check.md
```

Verandert de Engelse pagina later, dan krijgt de vertaling bovenaan een opmerking totdat iemand haar bijwerkt.

## Controleren

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

Het eerste commando vindt dode links, ontbrekende pagina's en verkeerde namen. Het tweede schrijft de kant-en-klare pagina's
weg om ze te bekijken. Na de merge kopieert de workflow [wiki.yml](../../.github/workflows/wiki.yml) ze hierheen.

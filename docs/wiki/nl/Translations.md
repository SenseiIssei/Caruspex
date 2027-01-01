<!-- en: 0da638ac -->
# Vertalingen

Caruspex spreekt 20 talen: Arabisch, Hebreeuws, Chinees (vereenvoudigd en traditioneel), Duits, Engels, Frans, Hindi, Indonesisch, Italiaans, Japans, Koreaans,
Nederlands, Oekraïens, Pools, Portugees, Russisch, Spaans, Tsjechisch en Turks. Klinkt een tekst in jouw taal verkeerd, laat
het me dan weten. Je hoeft geen ontwikkelaar te zijn.

## Een tekst verbeteren

1. Zoek hem in `translations/<code>/`. Het Engelse origineel met hetzelfde id staat in `translations/source/`.
2. Nieuwere teksten van de interface staan in `app/src/i18n/new-texts/`, alle talen van een tekst bij elkaar.
3. Verander alleen de tekst, niet het id, en open een pull request. Of [open een issue](Reporting-a-problem.md) met de oude en
   de betere tekst.

Traditioneel Chinees heeft geen map: het ontstaat bij het bouwen uit de vereenvoudigde teksten met de woordparen in
`translations/zh-Hant.txt`. Klopt een woord niet, verbeter dan daar het paar.

## Regels

- Behoud plaatshouders zoals `%1` en `%n`, regeleinden, foutcodes en namen zoals OBD, ELM327 of UDS.
- Gebruik de woorden die een monteur in jouw land zou gebruiken, gewoon en vriendelijk.
- Geen lange streepjes. Gebruik een komma, een dubbele punt of een gewoon koppelteken.

De hele handleiding is [TRANSLATING.md](../../translations/TRANSLATING.md).

## Voor ontwikkelaars

Duits en Engels staan in de code, `l("German", "English")` in Rust. De Engelse tekst is de sleutel, dus als je die verandert,
vervallen haar vertalingen.

```bash
python tools/i18n_rust.py              # welke teksten ontbreken
python tools/i18n_rust.py --strict     # mislukt zolang een taal er een mist
```

## Website en wiki

De website staat in `docs/site/content/<code>/`, deze wiki in `docs/wiki/<code>/`, zie
[Deze wiki bewerken](Editing-this-wiki.md). Een nieuwe taal raakt veel plekken, dus open eerst een issue.

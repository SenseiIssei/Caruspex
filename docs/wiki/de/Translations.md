<!-- en: 0da638ac -->
# Übersetzungen

Caruspex spricht 20 Sprachen: Arabisch, Hebräisch, Chinesisch (vereinfacht und traditionell), Tschechisch, Niederländisch, Englisch, Französisch, Deutsch, Hindi,
Indonesisch, Italienisch, Japanisch, Koreanisch, Polnisch, Portugiesisch, Russisch, Spanisch, Türkisch und Ukrainisch. Wenn
ein Text in deiner Sprache falsch klingt, sag es mir bitte. Du musst kein Entwickler sein.

## Einen Text korrigieren

1. Such ihn in `translations/<code>/`. Das englische Original mit derselben ID steht in `translations/source/`.
2. Neuere Texte der Oberfläche stehen in `app/src/i18n/new-texts/`, alle Sprachen eines Textes zusammen.
3. Ändere nur den Text, nicht die ID, und eröffne einen Pull Request. Oder [eröffne ein Issue](Reporting-a-problem.md) mit
   dem alten und dem besseren Text.

Traditionelles Chinesisch hat keinen Ordner: Es entsteht beim Bauen aus den vereinfachten Texten mit den Wortpaaren in
`translations/zh-Hant.txt`. Ist dort ein Wort falsch, korrigiere das Paar.

## Regeln

- Behalte Platzhalter wie `%1` und `%n`, Zeilenumbrüche, Fehlercodes und Namen wie OBD, ELM327 oder UDS.
- Verwende die Wörter, die ein Mechaniker in deinem Land benutzen würde, schlicht und freundlich.
- Keine langen Gedankenstriche. Nimm ein Komma, einen Doppelpunkt oder einen einfachen Bindestrich.

Die ganze Anleitung ist [TRANSLATING.md](../../translations/TRANSLATING.md).

## Für Entwickler

Deutsch und Englisch stehen im Code, `l("German", "English")` in Rust. Der englische Text ist der Schlüssel, ihn zu ändern
verwirft also seine Übersetzungen.

```bash
python tools/i18n_rust.py              # welche Texte fehlen
python tools/i18n_rust.py --strict     # schlägt fehl, solange einer Sprache etwas fehlt
```

## Website und Wiki

Die Website liegt in `docs/site/content/<code>/`, dieses Wiki in `docs/wiki/<code>/`, siehe
[Dieses Wiki bearbeiten](Editing-this-wiki.md). Eine neue Sprache betrifft viele Stellen, eröffne also bitte zuerst ein
Issue.

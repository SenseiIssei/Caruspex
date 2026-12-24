<!-- en: 7be16d1a -->
# Release-Ablauf

Nur ich, der Maintainer, veröffentliche Versionen. Diese Seite zeigt wie, damit du weißt, woher die Pakete kommen.

1. `bash tools/release.sh <version>` bereitet einen Branch vor: Version, Änderungsliste auf Deutsch und Englisch, alle
   Prüfungen, Pakete, ein Smoke-Test und neue Screenshots. Veröffentlicht wird dabei nichts.
2. Der Branch wird ein Pull Request wie jeder andere.
3. Nach dem Merge pushe ich den Tag `v<version>`. Erst ein Tag startet das Release.
4. Die CI baut die Pakete unter Windows, Linux und macOS, installiert jedes und startet es.
5. Der Release-Job wartet auf das Audit der Abhängigkeiten und die Sanitizer. Er prüft die Version, signiert die
   Update-Pakete und veröffentlicht alles mit Prüfsummen, Build-Herkunftsnachweis und Stücklisten.
6. Die Android-App wird in einem eigenen Job signiert. Die iPhone-App geht an TestFlight.

Pull Requests und Forks bekommen nie einen Signierschlüssel zu sehen.

## Was die Nutzer davon haben

- Der Updater nimmt nur Pakete an, die mit einem der beiden in die App eingebauten Schlüssel signiert sind.
- Jeder kann eine Datei prüfen, siehe [Updates und Downloads prüfen](Updates-and-verifying-downloads.md).

Die Änderungslisten aller Versionen stehen in [changelog](../../changelog), die Checkliste steht in
[docs/cra/release-checklist.md](../cra/release-checklist.md).

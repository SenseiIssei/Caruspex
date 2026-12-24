<!-- en: dbd531fb -->
# Codestil und Sicherheitsregeln

## Sicherheitsregeln

Sie gelten für alles, was mit einem Auto spricht, und stehen in einem Pull Request nicht zur Diskussion.

- **Lesen ist der Normalfall.** Verbinden, Suchlauf und Lesen ändern nie etwas am Auto.
- **Was das Auto etwas tun lässt, fragt vorher nach**, in klaren Worten, und startet nie von selbst.
- **Niemals** codieren, Anpassungswerte schreiben, flashen oder in den Speicher schreiben.
- **Niemals** irgendetwas an Wegfahrsperre, Schlüsseln, Kilometerstand, Fahrtenschreiber oder Abschalten der
  Abgasreinigung, auch nicht versteckt oder zum Testen.
- **Halte das Timing ein.** Die Pausen, die echte Steuergeräte brauchen, bleiben.
- **Private Daten bleiben privat.** Keine Fahrgestellnummer, kein Ort und kein Name verlässt ohne Zutun des Nutzers das
  Gerät.

## Hausregeln

- Kleine Pull Requests: eine Korrektur oder eine Funktion.
- Kommentare erklären das *Warum*, nicht, was die nächste Zeile tut.
- Klare Worte in der Oberfläche. Sie richten sich an einen Autobesitzer, nicht an einen Ingenieur.
- Sag ehrlich, was getestet wurde und was nicht.
- Keine langen Gedankenstriche (U+2014 und U+2013) in Code, Kommentaren und Texten.
- Kein Code aus GPL-Projekten oder ohne klare Lizenz.
- Eine neue Abhängigkeit braucht eine freizügige Lizenz. Danach `python tools/gen_notices.py` ausführen.

## Rust und TypeScript

- `cargo fmt`, und keine Warnungen von `clippy`.
- Fehler sind `Result<T, String>` mit einer Meldung, die der Nutzer lesen kann.
- `unsafe` nur dort, wo das Betriebssystem es braucht, in den Modulen, die es schon haben.
- Ein Parser darf nie abstürzen, egal was das Auto antwortet.
- Actions in Workflows sind per Commit festgelegt, mit der Version in einem Kommentar.

Mehr in [CONTRIBUTING.md](../../CONTRIBUTING.md#house-rules) und [crates/README.md](../../crates/README.md).

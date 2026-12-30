<!-- en: 018936df -->
# Fehler und was zu tun ist

## Der Fehlerspeicher

Die Seite **Fehlerspeicher** liest aus, was die Steuergeräte gespeichert haben, und erklärt es in verständlichen Worten.

<img src="../screenshot-faults.png" alt="Fehlerspeicher mit Erklärungen" width="800">

Zu jedem Code siehst du:

- ob er **gespeichert**, **vorläufig** oder **dauerhaft** ist und welches Steuergerät ihn gemeldet hat,
- wie dringend er ist, auf jeder Seite gleich. Der dringendste Fehler steht oben und ist schon aufgeklappt,
- häufige Ursachen, was du selbst prüfen kannst und eine grobe Kostenspanne,
- wo im Auto das Teil sitzt.

| Art | Bedeutung |
|---|---|
| Vorläufig | Einmal gesehen, noch nicht bestätigt. Die Warnlampe ist noch aus. |
| Gespeichert | Bestätigt. Meist leuchtet die Motorkontrollleuchte. |
| Dauerhaft | Lässt sich nicht von Hand löschen. Das Auto entfernt ihn, nachdem es selbst gesehen hat, dass der Fehler weg ist. |

Manche Autos, zum Beispiel von Ford, melden auch jeden Code, dessen Test nur noch nicht gelaufen ist. Das sind keine Fehler,
deshalb lässt Caruspex sie weg.

Bei Bremsen, Lenkung, Airbag und ABS verspricht Caruspex nicht, dass du weiterfahren kannst. Ein Fehlercode kann das nicht wissen.

Herstellercodes wie P1xxx bedeuten bei jeder Marke etwas anderes. Caruspex verwendet die Bedeutung für die erkannte Marke.
Wo nur eine Quelle eine Bedeutung nennt, sagt es das dazu.

## Was tun?

Diese Seite sortiert alles, was Caruspex gefunden hat, in drei Stufen:

| Stufe | Bedeutung |
|---|---|
| **Sofort anhalten** | Nicht weiterfahren, Motor aus, Hilfe holen. |
| **Bald in die Werkstatt** | Weiterfahren geht, aber in den nächsten Wochen ansehen lassen. |
| **Kann warten** | Bis zur nächsten Inspektion oder es erledigt sich von selbst. |

Jeder Punkt sagt warum, was es kosten kann und was du der Werkstatt sagen solltest. Die Diagnosebuchse kann nicht
erkennen, ob die Motorkontrollleuchte *blinkt* oder eine rote Warnleuchte an ist, deshalb fragen dich zwei Kästchen danach.

<img src="../screenshot-todo.png" alt="Was tun, in drei Stufen sortiert" width="800">

> Ein Fehlercode benennt ein Symptom, nicht immer das defekte Teil. Bremsen, Airbags und Lenkung gehören in geschulte Hände.

## Fehler löschen

Caruspex fragt vor dem Löschen nach und liest den Speicher danach erneut.

- **Löschen ist keine Reparatur.** Ein Fehler, dessen Ursache noch da ist, kommt wieder.
- Es setzt auch die **Bereitschaftstests** zurück. Bis das Auto mehrere Fahrten absolviert hat, kann die
  Abgasuntersuchung fehlschlagen.
- Der Freeze Frame, der den Moment zeigt, in dem der Fehler auftrat, geht verloren. Speichere vorher einen
  [Bericht](Reports-and-recordings.md).
- **Hartnäckig löschen** versucht es mehrmals. Die Zahl der Versuche steht in den Einstellungen.

Ein einzelnes Steuergerät lässt sich nur löschen, wenn der letzte Suchlauf es gefunden hat, siehe
[Steuergeräte](Control-units.md).

### Hält die Reparatur?

Nach dem Löschen merkt sich die Garage die Codes. Nach jedem Auslesen sagt die Fehlerseite, was aus ihnen geworden ist: wieder
da, noch nicht geprüft oder bisher nicht zurück. Sie fragt auch **Was war es am Ende?** Du wählst das Teil, und die Antwort
bleibt beim Auto. Kommt der Code zurück, siehst du, was es beim letzten Mal war. Wenn du magst, teilst du die Antwort: Nur der
Code, die Art des Autos, das Teil und dein Satz dazu gehen raus. Haben genug Leute geantwortet, zeigt Caruspex, was ein Code
meistens war.

## Lastwagen

Bei Lastwagen und Bussen liest Caruspex die aktiven und die früheren Fehler über SAE J1939, mit den zugehörigen Lampen.

## Das Lexikon

Das **Fehlercode-Lexikon** im Profimodus erklärt Codes ohne Auto. Such nach Code oder Wort, zum Beispiel `P0301` oder
„Lambdasonde“, und filtere nach Marke. Die generischen Codes stehen auch auf der
[Website](https://senseiissei.github.io/Caruspex/en/dtc/index.html), je eine Seite.

## Die Liste speichern

Die Liste lässt sich als CSV speichern, und alles zusammen als [Bericht](Reports-and-recordings.md).

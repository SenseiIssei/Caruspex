<!-- en: 8d2e8137 -->
# Steuergeräte

Ein Auto hat viele kleine Computer. Ein einfaches Lesegerät fragt nur den Motor. Die Seite **Alle Steuergeräte**
(Profimodus) fragt jedes, das sie erreichen kann: ABS, Airbag, Kombiinstrument, Klimaanlage und mehr.

<img src="../screenshot-ecus.png" alt="Liste der Steuergeräte mit ihren Fehlern" width="800">

## Ein Suchlauf

1. Verbinde bei eingeschalteter Zündung und öffne **Alle Steuergeräte**.
2. Starte den Suchlauf. Er liest nur.
3. Jedes Gerät zeigt seinen Namen, die Teilenummer, den Softwarestand und die Fehler mit der Art des Defekts, zum Beispiel
   einen Kurzschluss.

Caruspex nimmt die Adressliste der erkannten Marke. Du kannst auch alle üblichen Adressen durchsuchen, das dauert länger.
Jeder vollständige Suchlauf wird in der [Garage](Garage-and-backup.md) aufbewahrt und mit dem vorherigen verglichen.

## Gut zu wissen

- **Ein Gerät, das nicht antwortet**, ist vielleicht einfach nicht verbaut oder schläft. Manche schweigen etwa fünf Sekunden lang,
  nachdem alle Steuergeräte zugleich gefragt wurden. Fehlt eines, das da sein müsste, wartet Caruspex und fragt es noch einmal.
- **Antwortzeit und Schweigen**: Hat ein Gerät erst auf eine zweite Frage geantwortet, kann in den Einzelheiten stehen, wie lange
  es geschwiegen hat und wie schnell es antwortet, die Zeit des Adapters mitgerechnet. Dieses Schweigen ist kein Fehler.
- **Ein Gerät, das sich verweigert**, wird als „nicht lesbar“ angezeigt, nie als „keine Fehler“. Das Ergebnis nennt die
  Steuergeräte, die sich nicht lesen ließen.
- **Bricht die Verbindung ab**, während gesucht wird, stehen die übrigen Steuergeräte als „nicht gefragt“ da, nicht als
  „nicht verbaut“.
- **Autos ohne CAN** lassen einen ELM327 oft nur an den Motor. Motorfehler, Live-Werte und Bereitschaft gehen dort trotzdem.
- **Alarmanlage**: Ein paar Autos können ihren Alarm auslösen, wenn ein bestimmtes Gerät gefragt wird. Caruspex lässt
  dieses Gerät aus und sagt das. Es wird nur gefragt, wenn du auf **Trotzdem abfragen** drückst.
- **Zusatznetze**: Mit einem passenden OBDLink-Adapter lassen sich auch die Karosseriegeräte von Ford (MS-CAN) und General
  Motors (SW-CAN) abfragen.
- **Löschen** geht je Gerät und nur bei Geräten, die der letzte Suchlauf gefunden hat. Caruspex fragt vorher nach.

## Welcher Weg was erreicht

| Auto | Weg |
|---|---|
| die meisten Autos ab etwa 2008 | ELM327 oder OBDLink über CAN (UDS) |
| VW, Audi, Seat, Skoda, etwa 2004 bis 2012 | VW TP 2.0 über einen Adapter oder ein CAN-Interface |
| VW, Audi, Seat, Skoda, etwa 1990 bis 2004 | OBDLink, KKL-Kabel, siehe [Ältere VW und BMW](Older-VW-and-BMW-cars.md) |
| BMW und Mini ab der F-Baureihe | ENET-Kabel oder ELM327 |
| Autos mit DoIP, ab etwa 2016 | Netzwerkkabel; die Adresslisten sind noch kurz |
| Lastwagen und Busse | SAE J1939 |

{{units}} Steuergeräte in {{unit-families}} Markenfamilien sind mit Name und Adresse bekannt. Manche neuere Autos lassen
niemanden außer den Werkzeugen des Herstellers an ihrem Gateway vorbei. Caruspex versucht nicht, das zu umgehen.

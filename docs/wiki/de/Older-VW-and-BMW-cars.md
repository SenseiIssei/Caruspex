<!-- en: 9d8f9f58 -->
# Ältere VW und BMW

Diese Seiten sind für Autos, die älter sind als die CAN-Diagnose. Du findest sie im Profimodus unter **Ältere Autos
(K-Line)**. Sie nutzen ein Kabel mit seriellem Chip statt eines ELM327. Sie laufen am Computer, nicht auf dem Handy.

## VW, Audi, Seat und Skoda mit einem KKL-Kabel

Ein KKL-Kabel (VAG 409.1) erreicht jedes Steuergerät von Autos von etwa 1990 bis 2004. Caruspex spricht KWP1281 und KWP2000
und findet selbst heraus, welches das Gerät verwendet.

| Seite | Was sie macht |
|---|---|
| Erster Test am Auto | prüft Kabel und Auto Schritt für Schritt, liest nur, der beste Einstieg |
| Steuergeräte über KKL | Suchlauf, Fehler, Messwertblöcke |
| Drosselklappe | Grundeinstellung der Drosselklappe |
| Anpassung und Stellglieder | liest Anpassungskanäle, führt die Stellglieddiagnose aus |

### Das Kabel einrichten

1. Nimm wenn möglich ein Kabel mit echtem FTDI-Chip. Die billigsten Nachbauten verlieren Bytes.
2. Stell unter Windows die **Wartezeit** (Latency Timer) des Anschlusses auf 1 ms: Geräte-Manager, Anschlüsse, dein Kabel,
   Anschlusseinstellungen, Erweitert.
3. Steck es direkt in den Computer, ohne USB-Hub, und schließe andere Diagnoseprogramme.
4. Teste es ohne Auto: `caruspex_cli kklcheck --port COM3`

### Was eingeschränkt ist und warum

- **Grundeinstellung** der Drosselklappe: nur über KWP1281, nur beim Motor, nur die Blöcke 060 und 098. Über KWP2000 und
  TP 2.0 ist sie gesperrt, weil kein sicherer Weg belegt ist. Bitte benutze sie in Versionen vor 0.32 nicht über diese
  Protokolle.
- **Stellglieddiagnose**: nur beim Motor (01), bei der Klimaanlage (08) und der Zentralelektrik (09). Sie bewegt echte
  Teile, deshalb bleibt sie für Airbag, Bremsen, Lenkung und alles andere gesperrt.
- **Anpassungskanäle** werden nur gelesen. Ein falscher Wert im falschen Kanal kann ein Auto lahmlegen.

Alles, was ein Teil bewegt, fragt vorher nach. Auto parken, Motor aus, Hände raus aus dem Motorraum.

## BMW E-Reihe über die K-Leitung

Mit einem **K+DCAN-Kabel** in K-Line-Stellung fragt die Seite **BMW über K-Line** die Steuergeräte der E36 bis E90 bis etwa
März 2007 über DS2, KWP2000 und BMW-FAST ab. Ein Suchlauf dauert etwa eine halbe Minute.

- Angezeigt werden die Geräte mit Identifikation und Fehlern. BMW veröffentlicht keine Texte zu diesen Codes, die meisten
  sind daher reine Nummern.
- Löschen ist nach einer Rückfrage möglich. Codieren, Anpassung und Stellgliedtests gibt es hier nicht.
- Die D-CAN-Stellung des Kabels wird nicht unterstützt.

> Dieser Teil wurde bisher nur gegen nachgebildete Autos getestet, nicht an einem echten BMW. Ein
> [Bericht](Reporting-a-problem.md) hilft.

Für BMW und Mini ab der F-Baureihe nimm ein ENET-Kabel oder einen ELM327, siehe [Steuergeräte](Control-units.md).

Mehr zu den Kabeln: [KKL](https://senseiissei.github.io/Caruspex/en/kkl.html),
[K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html), [ENET](https://senseiissei.github.io/Caruspex/en/enet.html).

<!-- en: 16e719f9 -->
# Rapporten en opnames

## Diagnoserapport

Het rapport zet voertuig, gezondheidscheck, fouten, gereedheid, freeze frame en componenttests op papier, voor jou of de
garage.

- In de app: vanuit de garage terwijl de auto verbonden is, of aan het eind van een controle. Op een computer is het een PDF, op
  een telefoon een HTML-pagina die elke browser kan tonen en afdrukken.
- Vanuit een terminal: `caruspex_cli report --port COM5 report.pdf`
- Met een QR-code kun je een korte versie aan een andere telefoon doorgeven.

Het rapport bevat het VIN, omdat een garage dat nodig heeft. Kijk het na voordat je het doorgeeft.

## Testverslag

**Alles uitlezen** op de startpagina eindigt met **Testverslag maken**. Het is bedoeld voor het project en laat het VIN en het
kenteken weg. Je ziet eerst de tekst en beslist zelf of je hem kopieert, opslaat, mailt of plaatst.

## Opnames

Een opname bevat elk commando en elk antwoord van een sessie. Ze helpt om een fout in Caruspex te vinden zonder jouw auto.

1. Open het logboek onderaan en druk op **Opnemen**.
2. Doe wat je wilt vastleggen en druk dan op **Opname stoppen**.
3. **Opname delen** maakt een kopie voor anderen en laat zien wat erin blijft staan.

| Uit de kopie verwijderd | Blijft erin |
|---|---|
| de laatste cijfers van het VIN, poort en adres van de adapter, het tijdstip | verzoeken en antwoorden, type adapter, protocol, datum |

Een opname kun je afspelen op de pagina **Verbinden** of met `--replay <file>`, in de app en op de opdrachtregel.

## Waarden als CSV

**Live-waarden** slaat CSV-bestanden op, en `caruspex_cli log` ook. **Ritten vergelijken** leest beide.

<!-- en: e05103cc -->
# Live-waarden

## De pagina

**Live-waarden** (expertmodus) toont wat de sensoren op dit moment meten. Caruspex vraagt de auto welke waarden hij heeft, dus
je ziet alleen wat jouw auto aanbiedt.

<img src="../screenshot-live.png" alt="Live-waarden met een grafiek" width="800">

- Vink waarden aan om ze samen in één grafiek te tekenen, zoek of filter de rest.
- Elke waarde heeft haar minimum, gemiddelde en maximum.
- **Je eigen waarschuwingsgrenzen**: gaat een waarde erover, dan verschijnt er op elke pagina een melding, met een toon als je
  wilt.
- **Laatste minuten opslaan** bewaart achteraf tot tien minuten, ook als er geen opname liep.
- **Opname opslaan** bewaart de waarden, **Waardenlijst opslaan** bewaart welke waarden de auto aanbiedt.
- Minder waarden tegelijk betekent snellere waarden. Auto's op de K-lijn zijn van nature traag.

## Alle waarden

**Alle waarden** toont alles wat je auto levert, met naam, getal en eenheid, op volledig scherm. De knop staat op de startpagina,
ook in de beginnersmodus. Je hoeft niet eerst iets te kiezen.

- Alleen de waarden op het scherm worden opgevraagd. Als je scrolt, schuift dat met je mee.
- Een waarde die de auto drie keer achter elkaar niet geeft, verdwijnt. De laatste regel zegt hoeveel er verborgen zijn, en
  **Opnieuw vragen** haalt ze terug.

Sommige oudere auto's zeggen dat ze geen waarden hebben en sturen er toch een paar. Caruspex vraagt dan zelf om de gebruikelijke.
Deze manier is nog niet op een echte auto geprobeerd.

## Waarden van de fabrikant

Naast de standaardwaarden zijn er pakketten voor afzonderlijke merken en modellen, bijvoorbeeld olietemperatuur,
bandenspanning of accucellen. De meeste komen uit het vrije project OBDb en worden vanzelf aangeboden als je auto herkend is.

Sommige motoren geven een paar waarden alleen in hun *uitgebreide diagnosesessie*. In de expertmodus opent Caruspex die alleen
om ze uit te lezen, markeert deze waarden met **Sessie 03** en gaat daarna weer terug. Je kunt dat uitzetten in de
instellingen.

Je kunt ook een lijst in het CSV-formaat van de app Torque laden. Caruspex verstuurt daaruit alleen regels die **lezen**, en
alleen naar de gebruikelijke diagnoseadressen. Andere regels slaat het over en het zegt waarom.

Zo'n lijst kan formules met voorwaarden, teksten, sommen en gemiddelden bevatten, zie [Equations](../equations.md) (Engels). Een
tabel met punten trekt een sensor recht die ongelijkmatig meet, bijvoorbeeld die in de brandstoftank. Bij een waarde die over de
tijd optelt of afvlakt, kies je of die bij de volgende meting van deze auto daar verdergaat.

Met de knop naast zo'n waarde stel je hem voor deze auto in: helemaal uitschakelen, bij elke meting meelezen of als
standaardwaarde gebruiken. Geeft je auto het brandstofpeil niet op de gebruikelijke manier, dan vult je eigen waarde de
tegel, de borden en de boordcomputer. Een waarde die uit andere wordt berekend, leest die vanzelf mee.

Een formule kan ook gebruiken wat de garage over de auto weet, bijvoorbeeld `car{TankCapacity}` voor de inhoud van de tank. Alle namen
staan in [Vergelijkingen](../equations.md).

## Als een sensor verkeerd meet

De brandstofmeter van sommige auto's geeft halfvol aan terwijl de tank dat niet is. Als je weet welke uitlezing bij welke hoeveelheid hoort, zet een tabel met
punten dat recht. Caruspex kan zulke punten verzamelen terwijl je rijdt en tankt. Dat staat uit tot je het voor de
auto aanzet, onder [Kalibratie](Garage-and-backup.md#calibration) in de garage.

## Borden

Je eigen instrumenten, tot zes borden per auto. Elke waarde kan een getal, een ronde meter, een balk of een lijn van haar
verloop zijn. Alleen wat op het scherm staat, wordt aan de auto gevraagd.

## Rijmodus

Grote waarden om in één oogopslag te lezen. Deze modus kan elke 30 seconden op nieuwe fouten letten en waarschuwingen voorlezen
met de stem van het apparaat. De voorruitweergave spiegelt het beeld, voor een telefoon die 's nachts op het dashboard ligt.

> Stel het in terwijl je geparkeerd staat. Een passagier mag het bedienen, de bestuurder nooit.

## Meer meetpagina's

| Pagina | Wat die doet |
|---|---|
| Boordcomputer | afstand, verbruik, kosten en rijstijl; de rit wordt in de garage bewaard. Brandstof en motorinhoud worden per auto opgeslagen |
| Vermogen | tijden voor 0 tot 100 km/h, 80 tot 120 km/h, 0 tot 60 mph, de kwart mijl en remmen, alleen op afgesloten wegen |
| Ritten vergelijken | toont een opgeslagen rit met de laagste en hoogste waarden, of legt er twee over elkaar, bijvoorbeeld voor en na een reparatie. In een enkele rit kun je een moment een naam geven met **Punt markeren**, ernaar terugspringen en de waarden eromheen als bestand opslaan |
| Statistieken | minimum, gemiddelde en maximum van de lopende meting |

Verbruik dat de auto niet zelf meldt, wordt uit de luchtmassa berekend en is maar een schatting.

<!-- en: de5d4a3d -->
# Problemen oplossen

Probeer eerst de [demo-auto](Demo-car.md). Werkt die, dan is er met Caruspex niets mis en zit het probleem tussen de computer en
de auto.

## De snelle checklist

1. Staat het contact **aan**? Anders slapen de meeste regeleenheden.
2. Zit de adapter er helemaal in? Gaat zijn lampje branden?
3. Gebruikt een ander diagnoseprogramma of een telefoonapp de adapter? Sluit dat af.
4. Trek de adapter eruit, wacht tien seconden en steek hem er weer in.
5. Probeer de andere volgorde van protocollen in de [instellingen](Settings.md#connection-and-measuring).

## De adapter wordt niet gevonden

### Er verschijnt geen poort

- Sommige kabels kunnen alleen laden. Probeer een andere.
- Windows: open Apparaatbeheer. Onder **Poorten (COM & LPT)** hoort de adapter te verschijnen. Staat hij onder *Andere
  apparaten*, dan ontbreekt het stuurprogramma. FTDI en CH340 komen meestal vanzelf; voor CP210x en PL2303 haal je het bij de
  fabrikant van de chip.
- Linux: je gebruiker moet in de groep `dialout` zitten, zie [Installatie](Installation.md#linux).

### Bluetooth

- Bluetooth LE-adapters koppel je niet in het systeem, je zoekt ze alleen in Caruspex. De OBDLink CX en de
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) vragen om koppelen wanneer je verbinding maakt.
- De adapter maakt verbinding maar antwoordt niet: sluit andere OBD-apps. Verwijder op Android de koppeling, steek de adapter
  opnieuw in en koppel hem nog een keer.
- Klassieke adapters koppel je eerst in het systeem, de pincode is meestal `1234` of `0000`.
- Een adapter praat maar met één apparaat. Zet Bluetooth uit op de telefoon die hem eerder gebruikte.
- iPhone: koppel de OBDLink MX+ eerst in de iPhone-instellingen, hij heeft de versie uit TestFlight nodig. Andere adapters met klassieke Bluetooth, zoals de OBDLink LX, kunnen niet werken, zie
  [Telefoons en tablets](Phones-and-tablets.md#iphone-and-ipad).

### Wifi

- Verbind eerst met het netwerk van de adapter. "Geen internet" is daar normaal.
- De meeste gebruiken `192.168.0.10:35000`. Laat je dat zo staan, dan probeert Caruspex ook andere bekende adressen, maar alleen
  in het netwerk waarin je apparaat zit. Heeft de jouwe een ander adres, typ het dan in.
- iPhone: sta toegang tot het lokale netwerk toe. Android: blijf in het netwerk, ook al heeft het geen internet.

## De adapter antwoordt, de auto niet

- Contact aan? Start dan een keer de motor: sommige auto's antwoorden pas dan.
- Is het eigenlijk wel een auto met OBD-II? Zie [Voertuigen en dekking](Vehicles-and-coverage.md).
- Een kloon mist misschien het protocol van je auto. De pagina **Adapter** in de expertmodus test dat.
- VW, Audi, Seat en Skoda van vóór ongeveer 2004 hebben vaak een [KKL-kabel](Older-VW-and-BMW-cars.md) nodig.
- Is de zekering van de diagnoseaansluiting of van de sigarettenaansteker doorgebrand? Dan brandt ook het lampje van de adapter
  niet.

## Een CAN-stick zegt dat de bus stil is

- Staat het contact aan? Een slapende auto verstuurt niets.
- Veel nieuwere auto's zeggen niets op de diagnosestekker totdat er iets gevraagd wordt. Druk op **Verbinden met 500 kbit/s**.
- Heb je een bitsnelheid gekozen en draait de auto op de andere, dan verstuurt Caruspex niets en noemt het de juiste.

## De verbinding valt weg

- Via Bluetooth en wifi probeert Caruspex zelf opnieuw te verbinden, na de eerste vier pogingen elke minuut. Met een knop stop
  je dat.
- USB: geen hub, een andere kabel. Bluetooth en wifi: zet de computer dichterbij.
- Verhoog **Geduld met de adapter** in de instellingen bij een trage kloon.
- Als het contact uitgaat, beëindigen veel auto's het gesprek. Dat is normaal. Caruspex vraagt dan steeds minder vaak en stopt
  na 15 minuten.

## Een netwerkkabel vindt niets

- Wacht na het insteken maximaal een minuut tot de computer een adres heeft dat met `169.254` begint.
- Een firewall kan het zoeken blokkeren. Typ het adres van de auto in, of sta Caruspex toe in het lokale netwerk.

## Live-waarden zijn traag of ontbreken

- Vink minder waarden aan. Auto's op de K-lijn halen er maar een paar per seconde.
- De auto bepaalt welke waarden hij geeft. Wat niet in de lijst staat, biedt hij niet aan.

## Het systeem weigert de start

Windows en macOS waarschuwen omdat de pakketten geen betaald certificaat hebben. Waarop je moet klikken, staat bij
[Installatie](Installation.md#windows).

## Niets helpt

Maak een opname en [meld het probleem](Reporting-a-problem.md).

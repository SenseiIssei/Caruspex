<!-- en: 018936df -->
# Fouten en wat te doen

## Het foutgeheugen

De pagina **Foutgeheugen** leest wat de regeleenheden hebben opgeslagen en legt het uit in gewone taal.

<img src="../screenshot-faults.png" alt="Foutgeheugen met uitleg" width="800">

Bij elke code zie je:

- of ze **opgeslagen**, **in afwachting** of **permanent** is, en welke regeleenheid haar gemeld heeft,
- hoe dringend het is, op elke pagina hetzelfde. De dringendste storing staat bovenaan en is al geopend,
- veelvoorkomende oorzaken, wat je zelf kunt controleren en een ruwe indicatie van de kosten,
- waar het onderdeel in de auto zit.

| Soort | Betekenis |
|---|---|
| In afwachting | Eén keer gezien, nog niet bevestigd. Het waarschuwingslampje is nog uit. |
| Opgeslagen | Bevestigd. Het motorlampje brandt meestal. |
| Permanent | Kan niet met de hand gewist worden. De auto verwijdert hem nadat hij zelf heeft gezien dat de fout weg is. |

Sommige auto's, bijvoorbeeld van Ford, geven ook elke code op waarvan de test alleen nog niet is uitgevoerd. Dat zijn geen storingen, dus Caruspex
laat ze weg.

Bij remmen, besturing, airbag en ABS belooft Caruspex niet dat je kunt doorrijden. Dat kan een foutcode niet weten.

Fabrikantcodes zoals P1xxx betekenen bij elk merk iets anders. Caruspex gebruikt de betekenis voor het herkende merk. Waar
maar één bron een betekenis geeft, zegt het dat ook.

## Wat te doen?

Deze pagina verdeelt alles wat Caruspex gevonden heeft over drie stappen:

| Stap | Betekenis |
|---|---|
| **Nu stoppen** | Niet verder rijden, motor uit, hulp halen. |
| **Binnenkort naar de garage** | Doorrijden kan, maar laat het de komende weken nakijken. |
| **Kan wachten** | Tot de volgende onderhoudsbeurt, of het lost zichzelf op. |

Bij elk punt staat waarom, wat het kan kosten en wat je tegen de garage moet zeggen. Via de diagnoseaansluiting is niet te
zien of het motorlampje *knippert* of dat er een rood waarschuwingslampje brandt, dus daarvoor vragen twee vakjes het aan jou.

<img src="../screenshot-todo.png" alt="Wat te doen, verdeeld over drie stappen" width="800">

> Een foutcode noemt een symptoom, niet altijd het kapotte onderdeel. Remmen, airbags en stuurinrichting horen in vakkundige
> handen.

## Fouten wissen

Caruspex vraagt het voordat het wist en leest het geheugen daarna opnieuw uit.

- **Wissen is geen reparatie.** Een fout waarvan de oorzaak er nog is, komt terug.
- Het zet ook de **gereedheidsmonitoren** terug. Totdat de auto een aantal ritten heeft voltooid, kan een emissietest
  mislukken.
- Het freeze frame, dat het moment toont waarop de fout optrad, gaat verloren. Sla eerst een
  [rapport](Reports-and-recordings.md) op.
- **Hardnekkig wissen** probeert het meerdere keren. Het aantal pogingen staat in de instellingen.

Een losse regeleenheid kun je alleen wissen als de laatste scan haar gevonden heeft, zie [Regeleenheden](Control-units.md).

### Houdt de reparatie stand?

Na het wissen onthoudt de garage de codes. Na elke uitlezing zegt de storingspagina wat ervan geworden is: terug, nog niet
getest of tot nu toe niet terug. Daar staat ook de vraag **Wat was het uiteindelijk?** Je kiest het onderdeel en het antwoord blijft bij
de auto. Komt de code terug, dan zie je wat het de vorige keer was. Als je wilt, deel je het antwoord: alleen de code, het soort
auto, het onderdeel en je eigen zin gaan eruit. Als genoeg mensen het verteld hebben, toont Caruspex wat een code meestal was.

## Vrachtwagens

Bij vrachtwagens en bussen leest Caruspex de actieve en eerdere fouten via SAE J1939, met de lampjes die erbij horen.

## Het lexicon

Het **Foutcodelexicon** in de expertmodus legt codes uit zonder auto. Zoek op code of op woord, bijvoorbeeld `P0301` of
"oxygen sensor", en filter op merk. De algemene codes staan ook op de
[website](https://senseiissei.github.io/Caruspex/en/dtc/index.html), elk op een eigen pagina.

## De lijst opslaan

Je kunt de lijst als CSV opslaan, en alles samen als [rapport](Reports-and-recordings.md).

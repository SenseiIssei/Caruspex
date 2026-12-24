<!-- en: b4c6cc36 -->
# Veiligheid en grenzen

Caruspex is een gratis hobbyproject zonder enige garantie, zoals de [MIT-licentie](../../LICENSE) zegt. Je gebruikt het op eigen
risico.

## Regels voor jou

- **Bedien het nooit tijdens het rijden.** Stel het in terwijl je geparkeerd staat. Een passagier mag de waarden bekijken.
- Doe alles wat de auto iets laat doen alleen met de auto geparkeerd en tegen wegrollen beveiligd, en alleen bij auto's waaraan
  je mag werken.
- Caruspex vervangt geen garage. Remmen, airbags en stuurinrichting horen in vakkundige handen.
- Blijf van het hoogspanningssysteem van elektrische auto's af.

## Wat Caruspex in een auto kan veranderen

Al het andere leest alleen.

| Wat | Waar | Grenzen |
|---|---|---|
| Foutcodes wissen | Foutgeheugen, regeleenheden, K-lijnpagina's | vraagt eerst; een losse regeleenheid alleen als de laatste scan haar gevonden heeft |
| Uitgangstest | KKL-kabel | vraagt eerst; alleen motor, airconditioning en centrale elektronica; beweegt echte onderdelen |
| Basisinstelling van de gasklep | KKL-kabel | vraagt eerst; alleen de motor via KWP1281, alleen blokken 060 en 098 |

Het opdrachtregelprogramma kan alleen wissen, en doet dat zonder te vragen, omdat het commando de beslissing is.

Zelf getypte commando's en lijsten met eigen waarden kunnen alleen lezen. Voor sommige waarden is de uitgebreide
diagnosesessie nodig, die Caruspex alleen opent om ze te lezen, zie [Live-waarden](Live-values.md#values-of-the-maker).

## Wat deze versie niet doet

Ze codeert geen regeleenheden en schrijft geen adaptatiewaarden.

## Wat het nooit doet

- regeleenheden flashen of in hun geheugen schrijven
- kilometerstand, startonderbreker, sleutels, airbag- en ongevalsgegevens, tachografen
- remmen of besturing coderen
- de emissieregeling uitschakelen
- de beveiligde toegang van een regeleenheid omzeilen, toegangscodes verzamelen of raden

Dit verandert niet, en pull requests die het toevoegen worden gesloten. Veel ervan is in veel landen verboden.

## Grenzen van het resultaat

- Een foutcode noemt een symptoom, niet altijd de oorzaak.
- Betekenissen kunnen uit een enkele bron komen, en dan zegt de app dat.
- De meeste auto's en adapters zijn nog niet op een echte auto bevestigd, zie [Geteste auto's](Tested-cars.md).
- Wissen is geen reparatie en kan een emissietest een tijd lang laten mislukken.

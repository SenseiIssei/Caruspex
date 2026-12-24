<!-- en: e7c0706c -->
# Kontrola zdraví

Jedno tlačítko, krátké měření a skóre od 0 do 100. Každý ztracený bod je vysvětlený.

<img src="../screenshot-health.png" alt="Výsledek kontroly zdraví" width="800">

## Jak na to

1. Připojte se a nastartujte motor. Zahřátý motor dá nejlepší výsledek.
2. Otevřete **Kontrola zdraví**, vyberte 15, 30 nebo 90 sekund a spusťte.
3. Nálezy čtěte shora dolů: nejhorší jsou první.

## Co se kontroluje

Chybové kódy a kontrolka motoru, připravenost, směs paliva, lambda sondy, vynechávání zapalování, chlazení a další
teploty, napájení 12 V, vlastní testy součástí auta (režim 06) a kolik auto najelo od smazání paměti nebo s rozsvícenou
kontrolkou. Nákladní vozy mají vlastní kontroly.

To, na co auto neodpovědělo, je uvedené zvlášť. Výsledek nikdy netvrdí, že ví víc, než auto řeklo.

## Jak vzniká skóre

Začíná na 100. Každé upozornění stojí 3 body, každá výstraha 12 a každý závažný nález 30. S výstrahou skóre nikdy
nepřekročí 84, se závažným nálezem nikdy 49, aby se jeden velký problém neschoval za spoustu dobrých výsledků. Pokud
auto neodpoví na žádnou z kontrol, skóre není.

## Jednotlivé kontroly

Podrobnosti ukazují dvě stránky v režimu Profesionál:

- **Kontroly a emise**: testy připravenosti od smazání a za tuto jízdu, jak dokončit ty nedokončené a freeze frame.
  Technická kontrola chce mít testy dokončené.
- **Kontrola součástí**: výsledky vlastních testů auta s naměřenou hodnotou a jejími mezemi, nejen prošel nebo
  neprošel. Ukládají se v [garáži](Garage-and-backup.md) a od třetího výsledku Caruspex ukáže, jestli se hodnota
  blíží ke své mezi.

**Kontroly a emise** mají také pole pro ručně psané příkazy adaptéru, například `ATI` nebo `0100`. Povolené je jen to,
co čte nebo nastavuje adaptér.

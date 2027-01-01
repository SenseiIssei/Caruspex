<!-- en: bf9a6848 -->
# Telefony a tablety

Aplikace pro telefon je stejný program jako na počítači, jen s rozložením pro malé obrazovky. Aplikace pro Android už přečetla
několik skutečných aut přes Bluetooth, viz [Otestovaná auta](Tested-cars.md). Aplikace pro iPhone se zatím připojila k **jednomu skutečnému autu**,
přes Bluetooth LE. Proto každá zpráva pomůže.

## Android

Potřebuje Android 7 nebo novější na 64bitovém zařízení ARM. Nainstalujte ji podle stránky [Instalace](Installation.md#android).

| Funguje | Nefunguje |
|---|---|
| Wi-Fi, klasický Bluetooth, Bluetooth LE | rozhraní CAN v konektoru USB |
| USB adaptéry na kabelu OTG (FTDI, CH340, CP210x, PL2303) | síťové kabely (ENET, DoIP) |
| kabely KKL přes OTG adaptér, jen pro čtení (nové ve verzi 0.36, zatím nevyzkoušeno na autě) | kabely K+DCAN pro BMW |
| rozhraní CAN (SLCAN, GVRET) a adaptéry ENET s vlastní Wi-Fi | měření na pozadí, se dvěma výjimkami, viz níže |
| demo auto a záznamy | |

- **Oprávnění**: Android 12 a novější se ptají na přístup k *zařízením v okolí*. Bez něj se nelze spojit s žádným
  adaptérem Bluetooth. Pokud jste odmítli, povolte ho v nastavení aplikace v Androidu.
- **Poloha**: do Androidu 11 systém ukazuje nová zařízení Bluetooth jen tehdy, když aplikace smí používat polohu a
  poloha je zapnutá. Caruspex nezjišťuje, kde jste. Už spárované adaptéry fungují i bez toho.
- **Adaptéry Wi-Fi** nemají internet. Když se Android zeptá, jestli zůstat připojený, potvrďte.
- **Na pozadí**: spuštěný [palubní počítač](Live-values.md#more-measuring-pages) a
  [kalibrace](Garage-and-backup.md#calibration) běží dál, když přepnete do jiné aplikace nebo vypnete obrazovku. Ukazuje to tiché
  oznámení. Všechny ostatní stránky se zastaví. **Pokračovat v běhu na pozadí** v nastavení tohle vypne.
- **Soubory**: záznamy a protokoly jsou ve vlastní složce dokumentů aplikace. Zprávy jsou stránky HTML.
- **Aktualizace**: aplikace ukáže, že existuje nová verze, a prohlížeč stáhne APK; otevřením se nainstaluje.

Rozhraní CAN a ENET přes Wi-Fi jsou zatím vyzkoušené jen se simulovanými zařízeními, na Androidu i na iPhonu.

## iPhone a iPad

Aplikace se testuje přes [TestFlight](https://testflight.apple.com/join/R3R5avF2) a **v App Storu zatím není**.

| Funguje | Nefunguje |
|---|---|
| adaptéry Bluetooth LE, například Vgate iCar Pro BLE, vLinker s LE, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite (ten je ověřený v autě) | klasický Bluetooth: levné zástrčky s PINem, **OBDLink LX** |
| adaptéry Wi-Fi | USB, kabely KKL a síťové, rozhraní CAN na kabelu |
| rozhraní CAN (SLCAN, GVRET) a adaptéry ENET s vlastní Wi-Fi | |
| demo auto a záznamy | |
| OBDLink MX+, se skutečným zatím nevyzkoušeno, viz níže | |

- iOS se jednou zeptá na **Bluetooth** a jednou na **místní síť**. Potřeba je obojí, podle adaptéru.
- **ENET přes Wi-Fi**: zadejte adresu auta. Aplikace na iPhonu nesmí kvůli ní prohledávat síť.
- Nepárujte adaptér v nastavení iOS. Adaptéry Bluetooth LE se vyhledávají přímo v aplikaci. OBDLink CX a
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) požádají o párování při připojení.
- Výjimkou je **OBDLink MX+**: nejdřív ho spárujte v nastavení iPhonu v části Bluetooth a potom ho vyhledejte v Caruspexu. Verze z TestFlightu ho umí použít, se skutečným MX+ to ale zatím nikdo nevyzkoušel. Forky a vlastní sestavení ho použít nemohou, o to byste museli požádat OBDLink sami.
- Soubory jsou v aplikaci Soubory pod "Na mém iPhonu", "Caruspex".

## Pomoc s testováním

Pro [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) i pro
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes) je k dispozici pětiminutový testovací list.

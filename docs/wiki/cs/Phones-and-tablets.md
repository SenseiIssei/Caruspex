<!-- en: 0dab13ce -->
# Telefony a tablety

Aplikace pro telefon je stejný program jako na počítači, jen s rozložením pro malé obrazovky. **Ani aplikace pro
Android, ani pro iPhone zatím nebyla ověřena se skutečným adaptérem ve skutečném autě**, takže každá zpráva pomůže.

## Android

Potřebuje Android 7 nebo novější na 64bitovém zařízení ARM. Nainstalujte ji podle stránky [Instalace](Installation.md#android).

| Funguje | Nefunguje |
|---|---|
| Wi-Fi, klasický Bluetooth, Bluetooth LE | kabely KKL a CAN rozhraní |
| USB adaptéry na kabelu OTG (FTDI, CH340, CP210x, PL2303) | síťové kabely (ENET, DoIP) |
| demo auto a záznamy | měření na pozadí |

- **Oprávnění**: Android 12 a novější se ptají na přístup k *zařízením v okolí*. Bez něj se nelze spojit s žádným
  adaptérem Bluetooth. Pokud jste odmítli, povolte ho v nastavení aplikace v Androidu.
- **Poloha**: do Androidu 11 systém ukazuje nová zařízení Bluetooth jen tehdy, když aplikace smí používat polohu a
  poloha je zapnutá. Caruspex nezjišťuje, kde jste. Už spárované adaptéry fungují i bez toho.
- **Adaptéry Wi-Fi** nemají internet. Když se Android zeptá, jestli zůstat připojený, potvrďte.
- **Soubory**: záznamy a protokoly jsou ve vlastní složce dokumentů aplikace. Zprávy jsou stránky HTML.
- **Aktualizace**: aplikace ukáže, že existuje nová verze, a otevře stránku vydání.

## iPhone a iPad

Aplikace se testuje přes TestFlight a **v App Storu zatím není**.

| Funguje | Nefunguje |
|---|---|
| adaptéry Bluetooth LE, například Vgate iCar Pro BLE, vLinker s LE, OBDLink CX, Veepeak BLE | klasický Bluetooth: levné zástrčky s PINem, **OBDLink MX+ a LX** |
| adaptéry Wi-Fi | USB, kabely KKL a síťové, CAN rozhraní |
| demo auto a záznamy | |

- iOS se jednou zeptá na **Bluetooth** a jednou na **místní síť**. Potřeba je obojí, podle adaptéru.
- Nepárujte adaptér v nastavení iOS. Adaptéry Bluetooth LE se vyhledávají přímo v aplikaci. O párování požádá jen
  OBDLink CX.
- Soubory jsou v aplikaci Soubory pod "Na mém iPhonu", "Caruspex".

## Pomoc s testováním

Pro [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) i pro
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes) je k dispozici pětiminutový testovací list.

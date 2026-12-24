<!-- en: 0dab13ce -->
# Telefony i tablety

Aplikacja na telefon to ten sam program co na komputerze, z układem dla małych ekranów. **Ani aplikacja na Androida, ani na iPhone'a
nie została jeszcze potwierdzona z prawdziwym adapterem w prawdziwym aucie**, więc każdy raport pomaga.

## Android

Wymaga Androida 7 lub nowszego na 64-bitowym urządzeniu ARM. Zainstaluj ją tak, jak opisuje strona [Instalacja](Installation.md#android).

| Działa | Nie działa |
|---|---|
| Wi-Fi, klasyczny Bluetooth, Bluetooth LE | kable KKL i interfejsy CAN |
| adaptery USB na kablu OTG (FTDI, CH340, CP210x, PL2303) | kable sieciowe (ENET, DoIP) |
| samochód demo i nagrania | pomiar w tle |

- **Uprawnienie**: Android 12 i nowsze proszą o dostęp do *urządzeń w pobliżu*. Bez niego nie da się połączyć z żadnym adapterem Bluetooth.
  W razie odmowy przyznaj je w ustawieniach Androida dla tej aplikacji.
- **Lokalizacja**: do Androida 11 włącznie system pokazuje nowe urządzenia Bluetooth tylko wtedy, gdy aplikacja może używać lokalizacji i
  lokalizacja jest włączona. Caruspex nie odczytuje, gdzie jesteś. Sparowane już adaptery działają bez tego.
- **Adaptery Wi-Fi** nie mają internetu. Jeśli Android pyta, czy zostać połączonym, potwierdź.
- **Pliki**: nagrania i dzienniki są w folderze dokumentów aplikacji. Raporty to strony HTML.
- **Aktualizacje**: aplikacja pokazuje, że jest nowa wersja, i otwiera stronę wydań.

## iPhone i iPad

Aplikacja jest testowana przez TestFlight i **nie ma jej jeszcze w App Store**.

| Działa | Nie działa |
|---|---|
| adaptery Bluetooth LE, na przykład Vgate iCar Pro BLE, vLinker z LE, OBDLink CX, Veepeak BLE | klasyczny Bluetooth: tanie wtyczki z kodem PIN, **OBDLink MX+ i LX** |
| adaptery Wi-Fi | kable USB, KKL i sieciowe, interfejsy CAN |
| samochód demo i nagrania | |

- iOS pyta raz o **Bluetooth** i raz o **sieć lokalną**. Potrzebne są oba, zależnie od adaptera.
- Nie paruj adaptera w ustawieniach iOS. Adaptery Bluetooth LE są wyszukiwane w aplikacji. Tylko OBDLink CX prosi o
  parowanie.
- Pliki są w aplikacji Pliki pod "Na moim iPhonie", "Caruspex".

## Pomoc w testach

Jest pięciominutowa karta testu dla [Androida](../android.md#test-sheet-phone-and-adapter-in-five-minutes) i dla
[iPhone'a](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).

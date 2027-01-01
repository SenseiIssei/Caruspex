<!-- en: bf9a6848 -->
# Telefony i tablety

Aplikacja na telefon to ten sam program co na komputerze, z układem dla małych ekranów. Aplikacja na Androida odczytała już kilka prawdziwych aut
przez Bluetooth, zobacz [Przetestowane auta](Tested-cars.md). Aplikacja na iPhone'a połączyła się dotąd z **jednym prawdziwym autem**, przez Bluetooth LE. Dlatego
każdy raport pomaga.

## Android

Wymaga Androida 7 lub nowszego na 64-bitowym urządzeniu ARM. Zainstaluj ją tak, jak opisuje strona [Instalacja](Installation.md#android).

| Działa | Nie działa |
|---|---|
| Wi-Fi, klasyczny Bluetooth, Bluetooth LE | interfejsy CAN w gnieździe USB |
| adaptery USB na kablu OTG (FTDI, CH340, CP210x, PL2303) | kable sieciowe (ENET, DoIP) |
| kable KKL przez adapter OTG, tylko do odczytu (nowość w 0.36, jeszcze niesprawdzone w aucie) | kable K+DCAN do BMW |
| interfejsy CAN (SLCAN, GVRET) i adaptery ENET z własnym Wi-Fi | pomiar w tle, z dwoma wyjątkami, patrz niżej |
| samochód demo i nagrania | |

- **Uprawnienie**: Android 12 i nowsze proszą o dostęp do *urządzeń w pobliżu*. Bez niego nie da się połączyć z żadnym adapterem Bluetooth.
  W razie odmowy przyznaj je w ustawieniach Androida dla tej aplikacji.
- **Lokalizacja**: do Androida 11 włącznie system pokazuje nowe urządzenia Bluetooth tylko wtedy, gdy aplikacja może używać lokalizacji i
  lokalizacja jest włączona. Caruspex nie odczytuje, gdzie jesteś. Sparowane już adaptery działają bez tego.
- **Adaptery Wi-Fi** nie mają internetu. Jeśli Android pyta, czy zostać połączonym, potwierdź.
- **W tle**: uruchomiony [komputer pokładowy](Live-values.md#more-measuring-pages) i
  [kalibracja](Garage-and-backup.md#calibration) działają dalej, gdy przełączysz się na inną aplikację albo wyłączysz ekran. Pokazuje to ciche
  powiadomienie. Wszystkie inne strony się zatrzymują. **Działaj dalej w tle** w ustawieniach to wyłącza.
- **Pliki**: nagrania i dzienniki są w folderze dokumentów aplikacji. Raporty to strony HTML.
- **Aktualizacje**: aplikacja pokazuje, że jest nowa wersja, a przeglądarka pobiera plik APK; otwórz go, aby zainstalować.

Interfejsy CAN i ENET przez Wi-Fi są na razie sprawdzone tylko z symulowanymi urządzeniami, na Androidzie i na iPhonie.

## iPhone i iPad

Aplikacja jest testowana przez [TestFlight](https://testflight.apple.com/join/R3R5avF2) i **nie ma jej jeszcze w App Store**.

| Działa | Nie działa |
|---|---|
| adaptery Bluetooth LE, na przykład Vgate iCar Pro BLE, vLinker z LE, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite (ten potwierdzony w aucie) | klasyczny Bluetooth: tanie wtyczki z kodem PIN, **OBDLink LX** |
| adaptery Wi-Fi | kable USB, KKL i sieciowe, interfejsy CAN na kablu |
| interfejsy CAN (SLCAN, GVRET) i adaptery ENET z własnym Wi-Fi | |
| samochód demo i nagrania | |
| OBDLink MX+, jeszcze nie sprawdzony z prawdziwym, patrz niżej | |

- iOS pyta raz o **Bluetooth** i raz o **sieć lokalną**. Potrzebne są oba, zależnie od adaptera.
- **ENET przez Wi-Fi**: wpisz adres auta. Na iPhonie aplikacja nie może przeszukiwać sieci, żeby go znaleźć.
- Nie paruj adaptera w ustawieniach iOS. Adaptery Bluetooth LE są wyszukiwane w aplikacji. OBDLink CX i
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) proszą o parowanie przy łączeniu.
- Wyjątkiem jest **OBDLink MX+**: najpierw sparuj go w ustawieniach iPhone'a w sekcji Bluetooth, a potem wyszukaj w Caruspexie. Wersja z TestFlight może go używać, ale nikt jeszcze nie sprawdził tego z prawdziwym MX+. Forki i wersje zbudowane samodzielnie nie mogą go używać, o to trzeba samemu zapytać OBDLink.
- Pliki są w aplikacji Pliki pod "Na moim iPhonie", "Caruspex".

## Pomoc w testach

Jest pięciominutowa karta testu dla [Androida](../android.md#test-sheet-phone-and-adapter-in-five-minutes) i dla
[iPhone'a](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).

# Caruspex na iPhonie i iPadzie

Aplikacja jest bezpłatna i testowana przez TestFlight od Apple. Nie ma jej jeszcze w App Store.

[Dołącz w TestFlight](https://testflight.apple.com/join/R3R5avF2)

## Jak ją zainstalować

1. Zainstaluj [TestFlight](https://apps.apple.com/app/testflight/id899247664), bezpłatną aplikację Apple. Caruspex wymaga iOS 15 lub nowszego.
2. Otwórz [zaproszenie](https://testflight.apple.com/join/R3R5avF2) na tym samym urządzeniu i zainstaluj stamtąd Caruspex.
3. Uruchom Caruspex. Wbudowane auto demo działa bez adaptera.

Nowe wersje przychodzą przez TestFlight. Każda wersja testowa działa 90 dni.

## Które adaptery działają

| Działa | Nie działa |
|---|---|
| Bluetooth LE, na przykład Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Klasyczny Bluetooth: tanie wtyczki z kodem PIN, OBDLink LX |
| Adaptery Wi-Fi | Kable USB, KKL i sieciowe |
| OBDLink MX+, jeszcze nie sprawdzony z prawdziwym, patrz niżej | |

iOS pyta raz o Bluetooth i raz o sieć lokalną. Zależnie od adaptera Caruspex potrzebuje jednego z nich.

Nie paruj adaptera w ustawieniach iOS, Caruspex sam go znajdzie. Tylko OBDLink CX i WiCAN proszą o parowanie.

Wyjątkiem jest **OBDLink MX+**: najpierw sparuj go w ustawieniach iPhone'a w sekcji Bluetooth, a potem wyszukaj w Caruspexie. Wersja z TestFlight może go używać, ale nikt jeszcze nie sprawdził tego z prawdziwym MX+. Forki i wersje zbudowane samodzielnie nie mogą go używać, o to trzeba samemu zapytać OBDLink.

Jak dotąd aplikacja połączyła się z iPhone'a z jednym prawdziwym samochodem, przez Bluetooth LE. [Raport z testu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) pomaga wszystkim, także gdy coś nie działa.

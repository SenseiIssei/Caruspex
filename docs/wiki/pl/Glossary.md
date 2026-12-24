<!-- en: f85ff12c -->
# Słowniczek

Aplikacja też ma słowniczek, pod **Wiedza**.

## Usterki

| Pojęcie | Znaczenie |
|---|---|
| DTC | *Diagnostic trouble code* (diagnostyczny kod usterki): kod taki jak P0301. Pierwsza litera to obszar: P układ napędowy, C podwozie, B nadwozie, U sieć. |
| Usterka oczekująca | Zauważona raz i jeszcze niepotwierdzona. Kontrolka jeszcze się nie świeci. |
| Usterka trwała | Nie da się jej skasować ręcznie. Auto usunie ją, gdy jego własny test znów przejdzie pomyślnie. |
| MIL | *Malfunction indicator lamp* (lampka sygnalizująca usterkę): kontrolka silnika. |
| Freeze frame | Zamrożone dane: wartości z chwili pojawienia się usterki. |
| Monitory gotowości | Autotesty elementów układu oczyszczania spalin. Po kasowaniu zaczynają od nowa i wymagają trochę jazdy. |
| Cykl jezdny | Przejazd, w którym auto może dokończyć swoje autotesty. |
| Tryb 06 | Wyniki własnych testów podzespołów auta, z granicami. |
| Wypadanie zapłonu | Mieszanka w cylindrze się nie spaliła. Migająca kontrolka silnika przed tym ostrzega, bo może to zniszczyć katalizator. |

## Wartości

| Pojęcie | Znaczenie |
|---|---|
| PID | *Parameter ID* (identyfikator parametru): numer wartości na żywo, na przykład 0C to obroty silnika. |
| STFT, LTFT | Krótko- i długoterminowa korekta paliwa (*fuel trim*): o ile silnik poprawia mieszankę, w procentach. |
| Lambda | Stosunek powietrza do paliwa. 1 to ideał dla silnika benzynowego. |
| SOC | *State of charge* (stan naładowania) akumulatora. |
| SOH | *State of health* (stan zdrowia): ile zostało z pierwotnej pojemności akumulatora według szacunku auta. |

## Auto i sieć

| Pojęcie | Znaczenie |
|---|---|
| ECU | *Electronic control unit* (elektroniczny sterownik): jeden z wielu małych komputerów w aucie. |
| VIN | *Vehicle identification number* (numer identyfikacyjny pojazdu), 17 znaków. |
| OBD-II, EOBD | Standard diagnostyczny, który musi spełniać każde nowsze auto, i jego europejska wersja. |
| CAN | Sieć łącząca sterowniki. |
| CAN FD | Szybszy CAN z dłuższymi wiadomościami. |
| Linia K | Wolny pojedynczy przewód do diagnostyki w starszych autach. |
| Gateway | Sterownik między gniazdem diagnostycznym a pozostałymi sieciami. |
| UDS | *Unified Diagnostic Services* (ujednolicone usługi diagnostyczne): język nowoczesnych sterowników. |
| KWP1281, KWP2000 | Starsze języki diagnostyczne, głównie koncernu VW. |
| J1939 | Standard sieci w ciężarówkach i autobusach. |
| DoIP | Diagnostyka przez kabel sieciowy. |

## Adaptery

| Pojęcie | Znaczenie |
|---|---|
| ELM327 | Układ, lub jego liczne kopie, w większości tanich adapterów. |
| STN | Układ w adapterach OBDLink, który rozumie więcej niż ELM327. |
| Kabel KKL | Kabel USB z bezpośrednim połączeniem z linią K, nazywany też VAG 409.1. |
| Kabel ENET | Kabel sieciowy do BMW i Mini. |
| J2534, PassThru | Standard sterowników profesjonalnych interfejsów w Windows. |
| Bluetooth LE | *Low Energy* (niskie zużycie energii): nowszy Bluetooth bez parowania i jedyny, który iPhone udostępnia każdej aplikacji. |

## Warsztat

| Pojęcie | Znaczenie |
|---|---|
| Ustawienie podstawowe | Sterownik uczy się skrajnych położeń elementu, na przykład przepustnicy. |
| Adaptacja | Wartość korekcyjna zapisana w sterowniku. Ta wersja Caruspex tylko ją odczytuje. |
| Test wyjść | Sterownik porusza po kolei swoimi elementami, żeby można było je usłyszeć lub zobaczyć. |
| Kodowanie, flashowanie | Zmiana konfiguracji lub programu sterownika. Ta wersja nie potrafi kodować, a flashowania Caruspex nie robi nigdy. |

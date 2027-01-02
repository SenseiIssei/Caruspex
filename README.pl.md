# Caruspex

<!-- languages -->
[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · **Polski** · [Čeština](README.cs.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Türkçe](README.tr.md) · [العربية](README.ar.md) · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [हिन्दी](README.hi.md) · [Bahasa Indonesia](README.id.md)
<!-- /languages -->

[![Build](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml/badge.svg)](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml)
![Rust](https://img.shields.io/badge/Rust-2024-orange)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24c8db)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-lightgrey)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

Otwarta diagnostyka pojazdów dla Windows, Linuksa, macOS i Androida, napisana w Ruście, z interfejsem opartym na Tauri 2.
Jeden kabel lub adapter, jedna aplikacja: odczyt i kasowanie kodów usterek, podgląd danych z czujników na żywo,
sprawdzanie gotowości do badania emisji spalin i rozmowa ze sterownikami VW/Audi na poziomie pojedynczych bajtów przez kabel K-Line.

![Przegląd ze wskaźnikami na żywo](docs/screenshot-overview.png)

<!-- start -->
## Start w trzech krokach

**1. Adapter do gniazda diagnostycznego**

| Twój samochód | Co pasuje |
|---|---|
| Prawie każdy samochód: benzyna od 2001, diesel od 2004, w USA od 1996 | [Adapter ELM327](https://senseiissei.github.io/Caruspex/pl/elm327-bluetooth.html) przez USB, Bluetooth lub Wi-Fi albo [OBDLink](https://senseiissei.github.io/Caruspex/pl/obdlink-stn.html) |
| VW, Audi, Seat i Skoda od około 1990 do 2004 | [Kabel KKL](https://senseiissei.github.io/Caruspex/pl/kkl.html) (VAG 409.1), najlepiej z układem FTDI: dociera do wszystkich sterowników |
| BMW i Mini od serii F | Adapter ELM327 albo [kabel ENET](https://senseiissei.github.io/Caruspex/pl/enet.html) |

Nie masz jeszcze adaptera? Wbudowany samochód demo pokaże wszystko bez niego. Pozostałe kable są w dziale [adaptery i interfejsy](https://senseiissei.github.io/Caruspex/pl/interfaces.html).

**2. Pobierz, za darmo i bez konta**

[Windows](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) · [macOS (Apple Silicon)](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) · [Linux AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) · [Debian, Ubuntu](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) · [Android](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) · [iPhone, iPad (TestFlight)](https://testflight.apple.com/join/R3R5avF2) · [wszystkie pliki](https://github.com/SenseiIssei/Caruspex/releases/latest)

Pakiety nie są jeszcze podpisane, dlatego system zapyta raz. Windows: "Więcej informacji", potem "Uruchom mimo to". macOS: po pierwszej próbie Ustawienia systemowe, Prywatność i ochrona, "Otwórz mimo to". Android: otwórz plik i raz zezwól przeglądarce na instalowanie nieznanych aplikacji. Android pyta, bo aplikacja nie pochodzi ze Sklepu Play.

**3. Podłącz, włącz zapłon, "Szukaj adapterów"**

Caruspex pokazuje, co znalazł, jedno kliknięcie łączy. Tylko czyta; kasuje usterki lub porusza częścią dopiero po zapytaniu. Aplikacja na iPhone'a jest testowana przez [TestFlight](https://testflight.apple.com/join/R3R5avF2) i nie ma jej jeszcze w App Store. Dotąd sprawdzono go na niewielu prawdziwych samochodach, dlatego [raport z testu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) pomaga wszystkim.
<!-- /start -->

<!-- docs -->
**Dokumentacja:** [instalacja, pierwsze kroki, każdy adapter i interfejs, prywatność, najczęstsze pytania](https://senseiissei.github.io/Caruspex/pl/index.html), we wszystkich 18 językach.

**Wiki:** [wszystkie strony aplikacji, wszystkie adaptery, wiersz poleceń i budowa Caruspex](https://github.com/SenseiIssei/Caruspex/wiki/Home-pl).

**Bez instalacji:** [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=pl) odczytuje i kasuje kody błędów w Chrome lub Edge (prototyp), a [baza kodów błędów](https://senseiissei.github.io/Caruspex/pl/dtc/index.html) objaśnia ponad 3400 ogólnych kodów, każdy na osobnej stronie.
<!-- /docs -->

<!-- contrib -->
**Współtworzenie:** kod, tłumaczenia i raporty z testów są mile widziane, zobacz [CONTRIBUTING.md](CONTRIBUTING.md) (po angielsku). Pytania, pomysły i doświadczenia z własnym autem mają swoje miejsce w [Discussions](https://github.com/SenseiIssei/Caruspex/discussions).
<!-- /contrib -->

<!-- ask -->
**Pytanie albo problem?** Napisz maila na [dev@senseiissei.dev](mailto:dev@senseiissei.dev) albo napisz na [GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose)ie, obie drogi są dobre. Na GitHubie każdy może to przeczytać. Nie podawaj numeru VIN ani innych prywatnych danych, jeśli nie chcesz ich udostępniać.
<!-- /ask -->

Nazwa pochodzi od *haruspika*, rzymskiego wróża, który odczytywał znaki z wnętrzności. Caruspex odczytuje je z samochodu.

Aplikacja mówi w 20 językach, zarówno w interfejsie, jak i w każdym tekście kodu usterki: angielskim, niemieckim, hiszpańskim,
francuskim, portugalskim, włoskim, niderlandzkim, polskim, czeskim, rosyjskim, ukraińskim, tureckim, arabskim (od prawej do lewej), hebrajskim, chińskim (uproszczonym i tradycyjnym),
japońskim, koreańskim, hindi i indonezyjskim. Podąża za językiem systemu, można go zmienić w ustawieniach albo
wymusić dla jednego uruchomienia przez `--language fr` i tak dalej. Jak powstają i są sprawdzane tłumaczenia, opisano w
[translations/TRANSLATING.md](translations/TRANSLATING.md).

## Funkcje

### Zna samochód
- Po połączeniu Caruspex odczytuje VIN i mówi, jaki to samochód: marka, model, generacja, rok produkcji.
- Katalog ponad 8800 generacji modeli z 583 marek, od 1980 roku do dziś, także marek, które już nie istnieją.
- Dla każdej generacji: które złącze diagnostyczne, gdzie się znajduje, jaki protokół i czy zadziała OBD-II, kabel KKL, czy tylko własne narzędzia producenta.
- Sprawdzanie VIN dla dowolnego numeru: producent, kraj, rok produkcji, cyfra kontrolna, kod modelu.
- Garaż, który rozpoznaje każdy samochód po VIN i przechowuje historię jego kontroli i odczytów przebiegu.

![Pojazdy](docs/screenshot-vehicles.png)

### Kontrola kondycji jednym przyciskiem
- Odczytuje pamięć usterek, monitory gotowości i testy komponentów, a potem przez pół minuty obserwuje mieszankę, temperatury, sondy lambda i napięcie ładowania.
- Ocena od 0 do 100, w której każdy utracony punkt jest wyjaśniony prostymi słowami, razem z kolejnym krokiem.
- Gotowy do badania emisji spalin? Który monitor jest jeszcze otwarty i jak jechać, żeby go zakończyć.
- Raport z kontroli jako PDF, do wydruku lub dla warsztatu.

![Kontrola kondycji](docs/screenshot-health.png)

### Pamięć usterek
- Kody zapisane, oczekujące i trwałe; przy kilku sterownikach każdy kod pokazuje, kto go zgłosił (silnik, skrzynia biegów).
- Około 9400 kodów standardowych (P, C, B, U) oraz kody producentów dla VAG, Forda, GM, Toyoty, Hondy, Nissana, Hyundaia/Kii, Subaru i innych. Kod P1 jest czytany tak, jak rozumie go rozpoznana marka.
- Sygnalizacja świetlna przy każdym kodzie i pytanie, które każdy zadaje najpierw: czy mogę jechać dalej?
- Typowe przyczyny, rzeczy, które możesz sprawdzić sam, oraz orientacyjna klasa kosztów.
- Samochód w widoku przezroczystym pokazuje, gdzie znajduje się dana część.
- Kasowanie z wyraźnym ostrzeżeniem i automatycznym ponownym odczytem; eksport do CSV.
- Po naprawie pyta, co to w końcu było. Odpowiedź zostaje przy samochodzie, a jeśli chcesz, możesz się nią podzielić.

![Pamięć usterek](docs/screenshot-faults.png)

### Co mam teraz zrobić?
- Jedna strona, która porządkuje wszystko, co znalazł Caruspex, w trzech krokach: zatrzymać się od razu, wkrótce do warsztatu, może poczekać.
- Przy każdym punkcie jedno proste zdanie wyjaśniające dlaczego, orientacyjny przedział kosztów i notatka do pokazania w warsztacie (kod, sterownik, obszar, typowe przyczyny).
- OBD nie widzi, czy kontrolka silnika miga ani czy świeci czerwona kontrolka: pytają o to dwa pola wyboru, a migająca kontrolka z wypadaniem zapłonów przenosi punkt do "zatrzymać się od razu".

![Co mam teraz zrobić](docs/screenshot-todo.png)

### Sprawdź używany samochód
- Na oględziny przed zakupem: czy numer VIN w samochodzie zgadza się z dokumentami i katalogiem, czy przebieg zgadza się między sterownikami, czy usterki skasowano tuż przed (odległość i czas od skasowania)?
- Monitory gotowości, zapisane usterki, kontrola kondycji, a w samochodach elektrycznych stan baterii.
- Sygnalizator świetlny, pytania do sprzedawcy i plik PDF do zakupu.

![Sprawdź używany samochód](docs/screenshot-used-car.png)

### Widok rentgenowski w 3D
- Podłączony samochód jako szklany model, który można obracać: silnik lub silniki, skrzynia biegów, zbiornik lub bateria wysokiego napięcia, wydech, chłodnica, akumulator 12 V i gniazdo OBD, rozmieszczone według nadwozia i napędu rozpoznanego samochodu.
- Każdy sterownik znaleziony podczas skanowania leży tam, gdzie zwykle się znajduje, połączony swoimi liniami danych (CAN układu napędowego i komfortu); gdy Caruspex odczytuje dane, małe pakiety wędrują do pytanego sterownika.
- Usterki podświetlają swój obszar i zaczerwieniają odpowiedzialny sterownik, wartości na żywo leżą na części, do której należą, a "Sprawdź auto" kieruje kamerę na każdy wynik. Warstwy można wyłączać po kolei.
- Typowe wymiary dla nadwozia i epoki, nie replika dokładnego modelu: dane konstrukcyjne i schematy elektryczne producentów nie są swobodnie dostępne.

![Widok rentgenowski](docs/screenshot-xray.png)

![Samochody i motocykle z katalogu w widoku rentgenowskim](docs/xray-cars.png)

### Wartości na żywo
- Każda wartość trybu 01 z SAE J1979 aż do PID C4: 145 PID-ów z ponad 300 odczytami, pogrupowanych i z wyszukiwarką.
- Przebieg, bieg, temperatura oleju, zużycie paliwa, moment obrotowy, doładowanie, temperatury spalin, filtr cząstek stałych, AdBlue, NOx i akumulator hybrydy, o ile samochód je zgłasza.
- Ciągły wykres i nagrywanie do CSV.

![Wartości na żywo](docs/screenshot-live.png)

### Pomiary
- Komputer pokładowy: zużycie na żywo i średnie, koszt, CO2, dystans oraz ocena spokojnego stylu jazdy, także dla samochodów bez własnego komputera pokładowego.
- Osiągi: 0 do 100 km/h, 80 do 120, ćwierć mili i droga hamowania na podstawie sygnału prędkości (tylko na zamkniętych drogach).
- Akumulator i alternator: napięcie spoczynkowe, spadek przy rozruchu, napięcie ładowania z obciążeniem i bez, w czterech krokach z przewodnikiem.

### Kontrola
- Monitory gotowości prostymi słowami, zamrożona ramka, VIN.
- Monitorowanie komponentów w trybie 06 z wartością i limitami, liczniki wypadnięć zapłonu na cylinder.
- Nazwy sterowników, identyfikatory kalibracji i sumy kontrolne z trybu 09, dla każdego sterownika.
- Surowy terminal ELM327.

### Test adaptera
- Oryginalny ELM327 czy klon? Pyta o polecenia każdej wersji, mierzy czas odpowiedzi i uczciwie mówi, co z tego wynika.
- Rozpoznaje OBDLink i inne adaptery STN.
- Nigdy nic nie zapisuje do adaptera.

![Test adaptera](docs/screenshot-adapter.png)

### Każdy kabel, każda droga do samochodu
Caruspex sam sprawdza, co jest podłączone i w jakim języku mówi samochód.

| Interfejs | Przykłady | Jak |
|---|---|---|
| ELM327 przez USB, Bluetooth, Bluetooth LE, Wi-Fi | tani ELM327, Vgate, vLinker, Veepeak | port szeregowy, sparowany lub bezpośrednio BLE, TCP |
| Układy STN | OBDLink SX, EX, MX+, CX | jak ELM327, z szybszym taktowaniem |
| SAE J2534 PassThru | Tactrix OpenPort 2.0, Mongoose, VCX Nano, Scanmatik, Godiag, VAS 5054A w trybie J2534 | 64-bitowy sterownik producenta, CAN z ISO-TP obsługuje Caruspex |
| SLCAN / Lawicel | CANable, USBtin, CANUSB | port szeregowy, znajdowany przez automatyczne przeszukiwanie portów |
| candleLight (Windows, macOS) | CANable, CANtact | bezpośrednio przez USB, bez instalowania sterownika |
| GVRET | Macchina M2 i A0, ESP32RET | port szeregowy lub Wi-Fi, to drugie także na telefonie |
| SocketCAN (Linux) | PEAK PCAN-USB, Kvaser, CANable z candleLight, nakładki CAN do Raspberry Pi | can0 i podobne |
| Kabel KKL (VAG 409.1) | kable FTDI lub CP2102 | K-Line, KWP1281 i KWP2000 |
| Kabel ENET | BMW i Mini od serii F | HSFZ przez Ethernet |
| Kabel DoIP | wiele samochodów od około 2016 | ISO 13400 przez Ethernet |

Na każdym z nich działają te same funkcje: OBD-II i OBD na UDS, każdy sterownik przez UDS, adresowanie
BMW, nasłuch wartości rozgłaszanych (Tesla), nagrywanie i odtwarzanie.

candleLight, GVRET i CAN przez Wi-Fi sprawdzono dotąd tylko z symulowanymi urządzeniami, nie z prawdziwymi.

![Połącz](docs/screenshot-connect.png)

### Wszystkie sterowniki przez CAN (UDS)
- Ze zwykłym ELM327 Caruspex odpytuje po kolei każdy sterownik: silnik, skrzynię biegów, ABS, poduszki powietrzne, zegary, klimatyzację i inne, w większości samochodów od około 2008.
- Pamięć usterek dla każdego sterownika z rodzajem awarii (zwarcie, przerwa w obwodzie, wartość niewiarygodna ...), numerem części, wersją oprogramowania i sprzętu.
- Listy adresów dla VAG, BMW i Mini, Forda, Mazdy, GM, Toyoty, Nissana, Hyundaia/Kii, Renault i PSA; dla wszystkiego innego przeszukanie zwykłych adresów.
- BMW i Mini od serii F ze specjalnym rozszerzonym adresowaniem BMW przez 6F1, plus przeszukanie wszystkich 160 adresów diagnostycznych; kody usterek w formacie BMW, tak jak pokazuje je ISTA (np. 480A10).
- Kasowanie osobno dla każdego sterownika, z ostrzeżeniem.

![Wszystkie sterowniki](docs/screenshot-ecus.png)

### VW i Audi przez kabel KKL (KWP1281 i KWP2000)
- Adaptacja przepustnicy: prawdziwe ustawienie podstawowe w bloku pomiarowym 060 lub 098 (tylko przez KWP1281; przez KWP2000 i TP 2.0 na razie zablokowane, bo nie ma udokumentowanego bezpiecznego sposobu).
- Skanowanie wszystkich sterowników, także ABS, poduszek powietrznych, zegarów i komfortu, z raportem do wydruku.
- Kanały adaptacji i testy wyjść, celowo tylko do odczytu.

### Wartości producenta i własne
- Akumulatory samochodów elektrycznych: stan zdrowia, naładowanie, napięcia ogniw z rozrzutem, temperatury, dla Hyundaia Kona i Ioniq, Kii e-Niro, Renault Zoe, Nissana Leaf oraz Tesli Model 3 i Y (przez nasłuch na magistrali CAN); każda wartość z udokumentowanym źródłem.
- Wartości producenta dla około 640 kolejnych pojazdów z projektu [OBDb](https://github.com/OBDb) (bateria, ciśnienie w oponach, olej, licznik przebiegu i więcej), oferowane automatycznie dla rozpoznanego samochodu; każde równanie jest sprawdzane dekoderem samego OBDb.
- Wczytaj własne wartości w powszechnie używanym formacie Torque CSV, z kompletnym interpreterem równań Torque.

![Akumulator i ładowanie](docs/screenshot-battery.png)

### Nagrywanie i odtwarzanie
- Nagraj sesję z samochodem do pliku i odtwórz ją później bez samochodu, przydatne przy szukaniu usterek.

### Bez samochodu i adaptera
- Wbudowany samochód demo: jeździ, rozgrzewa się, ma zapisanych kilka usterek i rozmawia jak prawdziwy ELM327 przez CAN.
- Leksykon wszystkich kodów offline, z filtrem według marki.

### Wygląd i obsługa
- Nowy interfejs w stylu Odysync: spokojny, ciemny, z płynnymi przejściami.
- Łączenie krok po kroku z automatycznym przeszukiwaniem wszystkich portów, a gdy się nie uda, krótka lista kontrolna dla danego rodzaju połączenia (sterownik, parowanie, zapłon, prędkość transmisji, klony adapterów) z tym, co Caruspex już ustalił.
- Tryb początkującego i profesjonalny: początkujący widzą strony na co dzień, narzędzia warsztatowe (KKL, adaptacja, surowe polecenia, adresy) pojawiają się w trybie profesjonalnym.
- 20 języków; ustawienia działają od razu.
- Informuje, gdy jest nowa wersja: przy starcie pyta GitHub o najnowsze wydanie i o nic więcej (żadnych danych
  o Tobie ani o samochodzie); można to wyłączyć w ustawieniach.

## Obsługiwane pojazdy

Każdy pojazd z OBD-II lub EOBD: w Europie samochody benzynowe od 2001 roku i diesle od 2004, w USA od 1996. Starsze VW, Audi, Seat i Skoda od około 1990 działają przez kabel KKL. Strona Pojazdy podpowiada, która droga działa dla danego samochodu.

| Epoka | Magistrala | Przykłady |
|---|---|---|
| do około 1995 | specyficzna dla producenta | VAG z KKL przez wtyki 2x2, w pozostałych tylko narzędzia warsztatowe |
| 1996 do około 2003 | K-Line (ISO 9141-2, KWP2000) | Audi A2, VW Golf IV, Toyota, Renault |
| od około 2004 | CAN (ISO 15765-4) | Audi A4 B7, VW Golf V, nowoczesne samochody japońskie |
| USA do około 2005 | SAE J1850 PWM i VPW | Ford, Chevrolet |
| najnowsze samochody | OBD na UDS (SAE J1979-2) | w USA wymagane od roku modelowego 2027, już w niektórych nowszych samochodach; rozpoznawane i tłumaczone automatycznie |
| BMW i Mini od serii F | ENET (HSFZ przez Ethernet) lub D-CAN z adresowaniem 6F1 | każdy sterownik |
| wiele samochodów od około 2016 | DoIP (ISO 13400) z kablem DoIP | OBD przez Ethernet, znajdowany automatycznie |
| Tesla Model 3 i Y | bez OBD: ramki CAN rozgłaszane | akumulator, ogniwa, temperatury, prędkość, przebieg przez nasłuch (kabel adaptera z tyłu konsoli środkowej, nie do złącza diagnostycznego) |

Samochody czysto elektryczne nie muszą udostępniać danych emisyjnych OBD-II. Niektóre mimo to odpowiadają częściowo; dla samochodów bez żadnej odpowiedzi, ale z ruchem na magistrali, Caruspex łączy się w trybie nasłuchu i odczytuje to, co znają wbudowane pakiety (jak dotąd Tesla Model 3 i Y).

## Obsługiwane adaptery

- Dowolny adapter zgodny z **ELM327**: USB, klasyczny Bluetooth (bezpośrednio przez RFCOMM w Windows i Linuksie po sparowaniu lub przez jego port COM), **Bluetooth LE**
  (Vgate iCar Pro BLE, vLinker, OBDLink CX, Veepeak BLE i inne adaptery ze zwykłymi usługami GATT; znajdowane przez
  skanowanie, bez parowania) lub Wi-Fi przez TCP
- **Kabel ENET** (OBD na RJ45) dla BMW i Mini od serii F: Caruspex znajduje samochód w sieci
  (HSFZ, porty 6811 i 6801) i odczytuje każdy sterownik przez Ethernet, bez układu adaptera po drodze. Komputer
  potrzebuje adresu automatycznego (169.254.x.x), który Windows, macOS i Linux przydzielają same, gdy nie odpowiada żaden DHCP.
  Tutaj Caruspex też tylko czyta; kodowanie i flashowanie zostają przy E-Sys, ISTA lub narzędziach do tuningu.
- Dowolny **kabel KKL (VAG 409.1)**. Kable oparte na FTDI lub CP2102 są znacznie pewniejsze na K-Line niż
  najtańsze klony; dla KWP1281 zaleca się oryginalny FTDI FT232RL.
  Także na telefonie z Androidem z adapterem OTG, tylko do odczytu (nowość w 0.36, jeszcze niesprawdzone w aucie).
- Otwartoźródłowy **adapter OpenDIAG** (ESP32-S3): ELM327 przez USB i Bluetooth LE oraz jego sterownik J2534. Firmware w [opendiag-firmware](https://github.com/maximus64/opendiag-firmware), płytka w [opendiag-hardware](https://github.com/maximus64/opendiag-hardware). Sprawdzone na samochodach przez USB i Bluetooth LE, przez J2534 jeszcze nie.

Interfejsy własnościowe, takie jak Delphi DS150E, Autocom czy VAS 5054A, nie są obsługiwane, bo nie mówią ELM327.

| Funkcja | ELM327 | KKL 409.1 |
|---|---|---|
| Odczyt i kasowanie usterek silnika | tak | tak |
| Wartości na żywo, zamrożona ramka, gotowość | tak | tak |
| ABS, poduszki powietrzne, zegary, komfort | przez CAN, od około 2008 | tak |
| Bloki pomiarowe producenta | **nie** | tak |
| **Adaptacja przepustnicy** | **nie** | tak |

To ograniczenie sprzętowe, nie programowe: KWP1281 to protokół blokowy, w którym każdy bajt jest
potwierdzany przez drugą stronę. Firmware ELM327 obsługuje tylko całe pary żądanie/odpowiedź.
Kabel KKL przepuszcza K-Line w postaci surowej, więc Caruspex może sam mówić tym protokołem.

### Dwa protokoły VAG, rozpoznawane automatycznie

| Protokół | Typowy dla | Ustawienia podstawowe |
|---|---|---|
| KWP1281 (protokół blokowy) | silniki 1.4 MPI | osobne polecenie (blok 0x28) |
| KWP2000 (ISO 14230) | 1.6 FSI z Bosch MED | na razie zablokowane, brak udokumentowanego bezpiecznego sposobu |

Kanały adaptacji i testy wyjść są obecnie zaimplementowane na ścieżce KWP1281; przy KWP2000
aplikacja mówi o tym, zamiast zawieść po cichu.

VW, Audi, Seat i Skoda z lat około 2004 do 2012 używają VW TP 2.0 przez CAN. Aplikacja dociera tam do wszystkich sterowników przez surowy interfejs CAN (J2534, SLCAN, SocketCAN, PCAN, Kvaser). Program wiersza poleceń (`caruspex_cli tp20`) robi to także przez adapter ELM327 lub STN, tylko do odczytu. Na razie sprawdzono to na symulowanych sterownikach, nie na samochodzie.

## Najważniejsze cechy

- **Dwa kompletne stosy diagnostyczne**: standardowy OBD-II/EOBD przez dowolny adapter ELM327 oraz diagnostyka
  producenta VW/Audi (KWP1281 i KWP2000) przez surowy kabel KKL K-Line.
- **Protokoły napisane od zera**: KWP1281 potwierdza każdy pojedynczy bajt jego dopełnieniem do jedności,
  czego firmware ELM327 nie potrafi. Caruspex steruje K-Line samodzielnie, łącznie z adresem wybudzenia 5 bodów,
  wysyłanym bit po bicie przez przełączanie sygnału break portu szeregowego, z czasem opartym na terminach, dzięki czemu
  drgania harmonogramu systemu operacyjnego nie sumują się w ciągu dziesięciu bitów.
- **Automatyczne rozpoznawanie protokołu**: po wybudzeniu dwa bajty klucza sterownika pokazują, czy mówi on
  KWP1281, czy KWP2000 (ISO 14230); Caruspex odpowiednio się przełącza.
- **Modularny workspace w Ruście**: jeden crate na obszar (łącza adapterów, protokoły, sieć i CAN, pojazdy, dane,
  nagrania, analiza, samochód demo, narzędzie wiersza poleceń) oraz aplikacja Tauri na wierzchu. Rdzeń nic nie wie
  o interfejsie, więc aplikacja i narzędzie wiersza poleceń działają na dokładnie tym samym kodzie.
- **Testy bez samochodu**: symulowane sterowniki (`crates/caruspex-protocols/tests/common/`) odtwarzają
  uzgadnianie bajt po bajcie, fałszywe bramy zastępują ENET i DoIP, fałszywy sterownik J2534 obejmuje ścieżkę PassThru,
  a symulator ELM327 w Pythonie pozwala na uruchomienia aplikacji od końca do końca.
- **Jeden zestaw tłumaczeń**: rdzeń i interfejs korzystają z tych samych plików tłumaczeń w
  `translations/<code>/`, w 20 językach. Rdzeń wyszukuje teksty po tekście angielskim, interfejs buduje
  swoje katalogi z tych samych plików.
- **Rozpoznaje każdy samochód**: dekoder VIN z 1280 kodami producentów i katalog ponad 8800
  generacji modeli od 1980 roku pokazują, który samochód jest podłączony i co z nim działa.
- **Wbudowany samochód demo**: ELM327 w tym samym procesie z silnikiem i skrzynią biegów na CAN, dzięki czemu wszystko
  można wypróbować bez sprzętu.
- **Dane generowane, nie pisane ręcznie**: około 16000 kodów usterek, wiele z nich wyliczanych z regularnych rodzin kodów
  (na cylinder, na rząd cylindrów, na sondę lambda) przez `tools/gen_dtc.py`.

## Technologie

| Obszar | Technologia |
|---|---|
| Język | Rust (edycja 2024) |
| Interfejs | Tauri 2 z React 19 i TypeScript, budowany przez Vite |
| Biblioteki | `serialport` (porty szeregowe), `btleplug` (Bluetooth LE), `libloading` (sterowniki J2534) |
| Lokalizacja | Jeden zestaw plików JSON w `translations/` dla rdzenia i interfejsu, 20 języków |
| Budowanie | Workspace Cargo, npm dla interfejsu |
| Testy | `cargo test` na symulowanych sterownikach, fałszywych bramach i fałszywym sterowniku J2534 |
| Narzędzia | Python 3 (generatory kodu i tabel, kontrola tłumaczeń, symulator ELM327) |
| Platformy | Windows 10 i 11, Linux, macOS, Android |

<!-- tested -->
## Sprawdzone z

To, co naprawdę wypróbowano dotąd z Caruspex, uczciwie wypisane. Wszystko inne jest zbudowane według norm i przetestowane z symulowanymi sterownikami, fałszywymi bramkami i fałszywymi sterownikami urządzeń, ale jeszcze nie w prawdziwym samochodzie.

| Samochód | Interfejs | Działa | Jeszcze otwarte | Wersja, raport |
| --- | --- | --- | --- | --- |
| Acura TL II, 2000, V6 | ELM327 v1.5, Bluetooth | wartości na żywo, gotowość i błędy przez OBD (auto nie podaje VIN) | zmienione w 0.34.1, jeszcze niepotwierdzone na aucie | 0.34.0, [#414](https://github.com/SenseiIssei/Caruspex/issues/414) |
| Audi A4 B7, 2007, 2.0 TDI | OBDLink EX, USB | • VIN, gotowość i błędy przez OBD<br>• odczytane błędy: silnik, ABS, poduszki powietrzne, klimatyzacja, zestaw wskaźników, immobilizer, układ komfortu | sprawdzono z własną kompilacją zgłaszającego, jeszcze nie z wydaną wersją | 0.40.0, [#615](https://github.com/SenseiIssei/Caruspex/issues/615) |
| Audi A4 B8, 2010, 2.0 TDI (CAHB) | OBD-Diag AGV4000B v1.3 | VIN, gotowość i błędy przez OBD | pojedyncze sterowniki | 0.29.0, [#137](https://github.com/SenseiIssei/Caruspex/issues/137) |
| Audi A6 C5 Avant, 2001, 1.8T (AWT) | Kabel KKL, VAG 409.1, FTDI FT232R | • odczytane błędy: silnik, ABS, poduszki powietrzne, zestaw wskaźników<br>• odpowiada: immobilizer<br>• bloki pomiarowe | • nie znaleziono: klimatyzacja<br>• zmienione w 0.30.0, jeszcze niepotwierdzone na aucie | 0.29.0, [#69](https://github.com/SenseiIssei/Caruspex/issues/69) |
| Audi TT 8N, 1.8T (BAM) | Kabel KKL, FTDI FT232R | • odczytane błędy: silnik, ABS, poduszki powietrzne, zestaw wskaźników<br>• odpowiada: immobilizer<br>• bloki pomiarowe | • odpowiada tylko czasami: ABS<br>• nie znaleziono: klimatyzacja<br>• zmienione w 0.30.0, jeszcze niepotwierdzone na aucie | 0.29.0 ([a2aaf94d](https://github.com/SenseiIssei/Caruspex/commit/a2aaf94d)), [#72](https://github.com/SenseiIssei/Caruspex/issues/72), [#110](https://github.com/SenseiIssei/Caruspex/issues/110), [#133](https://github.com/SenseiIssei/Caruspex/issues/133), z logiem |
| BMW i4 G26 | Kabel sieciowy ENET | • sterowniki z ich błędami: 28<br>• akumulator wysokiego napięcia i licznik przebiegu | wartości OBD przez ten kabel | 0.28.0 ([84e3c5b5](https://github.com/SenseiIssei/Caruspex/commit/84e3c5b5)), [#117](https://github.com/SenseiIssei/Caruspex/issues/117), [#119](https://github.com/SenseiIssei/Caruspex/issues/119), z logiem |
| Fiat Doblo, 2013, 1.6 Multijet | Vgate iCar Pro 2S, Bluetooth | wartości na żywo, gotowość i błędy przez OBD (auto nie podaje VIN) | pojedyncze sterowniki | 0.34.0, [#427](https://github.com/SenseiIssei/Caruspex/issues/427) |
| Ford E-350, 1999, V10 | ELM327 v1.5, Bluetooth | wartości na żywo, gotowość i błędy przez OBD (auto nie podaje VIN) |  | 0.34.0, [#366](https://github.com/SenseiIssei/Caruspex/issues/366) |
| Ford F-150, 2017, 2.7 EcoBoost | OBDLink MX+, Bluetooth | • VIN, gotowość i błędy przez OBD<br>• sterowniki z ich błędami: 15 |  | 0.41.0, [#713](https://github.com/SenseiIssei/Caruspex/issues/713) |
| Opel Combo E, 2020 | OpenDIAG, USB and Bluetooth LE | • VIN, gotowość i błędy przez OBD<br>• odczytane błędy: silnik, ABS | odpowiada tylko czasami: ABS | 0.41.0, [#690](https://github.com/SenseiIssei/Caruspex/issues/690), [#692](https://github.com/SenseiIssei/Caruspex/issues/692) |
| Opel Zafira B, 2012 | OpenDIAG, USB and Bluetooth LE | VIN, gotowość i błędy przez OBD | pojedyncze sterowniki | 0.41.0, [#687](https://github.com/SenseiIssei/Caruspex/issues/687), [#689](https://github.com/SenseiIssei/Caruspex/issues/689) |
| VW Golf IV, 2001, 1.6 (AZD) | Kabel KKL, VAG 409.1, CH340 | • odczytane błędy: silnik, ABS, poduszki powietrzne, klimatyzacja, zestaw wskaźników, układ komfortu<br>• usterki skasowane: silnik, ABS, poduszki powietrzne, klimatyzacja, układ komfortu | • odpowiada tylko czasami: poduszki powietrzne, klimatyzacja<br>• sprawdzono z własną kompilacją zgłaszającego, jeszcze nie z wydaną wersją | 0.39.0, [#605](https://github.com/SenseiIssei/Caruspex/issues/605) |
| brak, test adaptera bez samochodu | OBDLink z układem STN2232 | układ, firmware i polecenia rozpoznane |  |  |
|  | wszystkie inne adaptery i interfejsy |  | jeszcze nie testowane w prawdziwym samochodzie |  |

Wypróbowałeś Caruspex w swoim samochodzie? Wyślij [raport z testu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml): każdy raport trafia na tę listę, według marki i interfejsu.
<!-- /tested -->

<!-- help -->
## Jak możesz pomóc

Caruspex to hobbystyczny projekt, nad którym pracuję w wolnym czasie. Niektórych rzeczy nie dam rady zrobić sam, a każda z nich pomaga wszystkim użytkownikom:

- **Wypróbuj go w swoim samochodzie.** Poza samochodem demonstracyjnym prawie wszystko było dotąd testowane tylko z symulowanymi sterownikami. Krótki [raport z testu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) z informacją o samochodzie, adapterze i o tym, co zadziałało, a co nie, to najcenniejsza pomoc ze wszystkich. Szczególnie potrzebuję:
  - samochodów z K-Line, na przykład z koncernu VW do około 2005 roku lub BMW serii E, z kablem KKL lub OBDLink;
  - diesli z koncernu VW: czy sterownik silnika pozwala na rozszerzoną sesję diagnostyczną dla wartości sadzy, na biegu jałowym i podczas jazdy;
  - nowszych samochodów z DoIP (VW MEB, Volvo, Mercedes z MBUX): listy sterowników, które znajduje skanowanie;
  - samochodów elektrycznych, przede wszystkim Tesli Model S i X, BYD, Xpeng i NIO.
- **Udostępnij nagranie.** Nagraj sesję w aplikacji i użyj **Udostępnij nagranie**: usuwa to dane osobowe i pokazuje, co zostanie, zanim cokolwiek opuści twój komputer. Nagrania pokazują dokładnie, jak samochód odpowiada, i dzięki nim mogę dodać jego obsługę, choć nie mam go u siebie.
- **Wskaż mi wolne źródła.** Kody usterek producentów (na przykład BMW, Opel, Renault, PSA i Volvo), dokładne położenie gniazda OBD i sygnały dla kolejnych samochodów trafiają do projektu tylko ze źródeł, z których wolno swobodnie korzystać (CC0, CC BY, CC BY-SA, MIT lub domena publiczna). Jeśli znasz takie źródło, otwórz issue z linkiem. Pomaga też informacja, gdzie znajduje się gniazdo w twoim samochodzie.
- **Popraw tłumaczenie.** Caruspex mówi w 20 językach, a większości z nich nie sprawdził jeszcze żaden rodzimy użytkownik języka. Jeśli coś brzmi dziwnie w twoim języku, [translations/TRANSLATING.md](translations/TRANSLATING.md) pokazuje, jak to poprawić.
- **Kod.** Pull requesty są mile widziane, zobacz [CONTRIBUTING.md](CONTRIBUTING.md).
- **Postaw mi kawę.** Caruspex jest darmowy i taki pozostanie. Jeśli oszczędził ci wizyty w warsztacie, możesz go wesprzeć na [GitHub Sponsors](https://github.com/sponsors/SenseiIssei), [PayPal](https://paypal.me/DevMercySF) lub [Ko-fi](https://ko-fi.com/senseiissei).

[![Sponsors](https://senseiissei.github.io/Caruspex/sponsors.svg)](https://github.com/sponsors/SenseiIssei)
<!-- /help -->

## Pobieranie

Gotowe pakiety są na [stronie wydań](https://github.com/SenseiIssei/Caruspex/releases):

| System | Plik | Uwagi |
|---|---|---|
| Windows 10 i 11, 64-bit | `Caruspex-<version>-windows-x64-setup.exe` | Instaluje się bez uprawnień administratora i może dodać `caruspex_cli` do ścieżki wyszukiwania. Aktualizuje zainstalowaną wersję 0.8 w miejscu i instaluje środowisko WebView2 tylko wtedy, gdy go brakuje |
| Windows 10 i 11, 64-bit | `Caruspex-<version>-windows-x64.zip` | Wersja przenośna, rozpakuj i uruchom. Wymaga środowiska WebView2, które Windows 10 i 11 już mają |
| macOS 13 i nowszy, Apple Silicon | `Caruspex-<version>-macos.dmg` | Przeciągnij aplikację do Programów |
| Linux, x86_64 | `Caruspex-<version>-linux-x86_64.AppImage` | `chmod +x` i uruchom |
| Debian i Ubuntu, 64-bit | `Caruspex-<version>-linux-amd64.deb` | Instalacja przez `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |
| Android 8 i nowszy (ARM, 64-bit) | `Caruspex-<version>-android-arm64.apk` | Otwórz plik i raz zezwól przeglądarce na instalowanie nieznanych aplikacji. Android pyta, bo aplikacja nie pochodzi ze Sklepu Play. |
| Tylko narzędzie wiersza poleceń | `caruspex_cli-<version>-windows-x64.zip`, `caruspex_cli-<version>-linux-x86_64.tar.gz`, `caruspex_cli-<version>-macos.tar.gz` | Do skryptów i serwerów, bez interfejsu |

Pakiety nie są jeszcze podpisane, dlatego system zapyta raz. Windows: "Więcej informacji", potem "Uruchom mimo to". macOS: po pierwszej próbie Ustawienia systemowe, Prywatność i ochrona, "Otwórz mimo to".

## Budowanie

Wymagania: stabilny toolchain Rusta (edycja 2024, Rust 1.94 lub nowszy), Node 26 z npm oraz Python 3 dla
generatorów i kontroli tłumaczeń. W Linuksie pakiety systemowe potrzebne interfejsowi i łączom adapterów
(nazwy dla Debiana i Ubuntu):

```bash
sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config
```

Windows potrzebuje narzędzi C++ z Visual Studio (pakiet roboczy "Desktop development with C++" z [Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)) i środowiska WebView2 (część Windows 10 i 11), a macOS narzędzi wiersza poleceń Xcode (`xcode-select --install`).

Zainstaluj zależności interfejsu jednorazowo, a potem zbuduj narzędzie wiersza poleceń i aplikację:

```bash
npm --prefix app ci
```

```bash
cargo build --release -p caruspex-cli
```

```bash
npm --prefix app run tauri -- build
```

`npm --prefix app run dev:app` uruchamia aplikację z przeładowaniem na żywo podczas pracy nad nią. Sam
interfejs, bez okna Tauri, działa w zwykłej przeglądarce z wbudowanym samochodem demo:

```bash
npm --prefix app run dev
```

Otwórz `http://localhost:5287/?demo`, aby od razu połączyć się z samochodem demo. `?lang=de` wybiera język, a
`?theme=light` jasny motyw, na przykład `?demo&lang=de&theme=light`. Bez powłoki Tauri nie ma
dostępu do adapterów, więc wersja przeglądarkowa zna tylko samochód demo.

### Uprawnienia do portu szeregowego w Linuksie

Aby korzystać z adaptera bez `sudo`:

```bash
sudo usermod -aG dialout $USER
```

Potem wyloguj się i zaloguj ponownie.

## Wyniki budowania

| Wynik | Opis |
|---|---|
| `target/release/caruspex` / `caruspex.exe` | Aplikacja z interfejsem Tauri (`tauri build` zapisuje też instalatory i pakiety w `target/release/bundle/`) |
| `target/release/caruspex_cli` / `caruspex_cli.exe` | Skryptowalne narzędzie wiersza poleceń na tym samym rdzeniu, zobacz [Narzędzie wiersza poleceń](#narzędzie-wiersza-poleceń) |

### Pakiety i wydania

`bash tools/package.sh` buduje pakiety bieżącego systemu w `dist/`: instalator i dwa archiwa zip w
Windows (instalator wymaga [Inno Setup 6](https://jrsoftware.org/isinfo.php)), plik dmg i archiwum narzędzia wiersza poleceń
w macOS, AppImage, plik `.deb` i archiwum narzędzia wiersza poleceń w Linuksie. `bash tools/smoke_test.sh` następnie instaluje lub
otwiera je tak, jak zrobiłby to użytkownik, uruchamia oba programy i je usuwa. CI robi jedno i drugie przy każdym przebiegu.

Wydanie powstaje ze znacznika. `bash tools/release.sh <version>` przygotowuje je na osobnej gałęzi, nic nie wypychając:
ustawia wersję w `Cargo.toml` i `app/package.json`, tworzy `changelog/<version>.md` (niemiecki i angielski),
uruchamia kontrole, testy, pakowanie i test dymny oraz odświeża zrzuty ekranu w README (`tools/screenshots.sh de` i
`tools/screenshots.sh en`). Po scaleniu pull requesta utwórz znacznik `v<version>` i wypchnij go. CI buduje wszystkie
trzy systemy i publikuje wydanie z pakietami i listą zmian.

CI (`.github/workflows/build.yml`) najpierw uruchamia formatowanie, sprawdzenie wygenerowanych tabel, kontrolę tłumaczeń, budowanie
interfejsu i clippy w Linuksie, a potem testuje, pakuje i sprawdza testem dymnym Windows, Linux i macOS.
Drugi workflow (`.github/workflows/data-check.yml`) raz w miesiącu szuka nowych kodów VIN, pojazdów i plików DBC
w źródle i otwiera zgłoszenie z tym, co nowe.

## Testy

```bash
cargo test --workspace
```

Około 2000 testów działa w kilka minut, wszystkie bez samochodu. Obejmują parser odpowiedzi ELM327, dekodowanie kodów usterek,
konwersję PID, profile pojazdów i dekoder VIN, usługi OBD-II i UDS na samochodzie demo,
pełne sesje KWP1281 i KWP2000 na symulowanych sterownikach, ENET (HSFZ) i DoIP na fałszywych bramach,
SLCAN i ścieżkę J2534 na fałszywym sterowniku, nagrania i odtwarzanie oraz analizę (kontrola kondycji, test akumulatora,
komputer pokładowy, stoper osiągów). Testy narzędzia wiersza poleceń uruchamiają zbudowane `caruspex_cli` i porównują jego wynik z
plikami wzorcowymi w `crates/caruspex-cli/tests/golden/`, które zawierają to, co wcześniejsza wersja w C++ drukowała dla tych samych
poleceń, więc każda różnica względem starego narzędzia wychodzi na jaw.

Kontrole, które CI uruchamia poza testami:

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
python tools/i18n_rust.py --strict
```

```bash
npm --prefix app run build
```

Pierwsze dwie to formatowanie i lint. `tools/i18n_rust.py --strict` kończy się błędem, gdy tekstu z rdzenia brakuje w
plikach tłumaczeń albo brakuje tłumaczenia w jednym z 20 języków; budowanie interfejsu sprawdza własne
teksty w ten sam sposób, gdy ustawiono `I18N_STRICT=1`. Uruchom `python tools/gen_dtc.py`, `gen_vehicles.py`, `gen_ecus.py` i
`gen_pids.py`, aby odświeżyć wygenerowane tabele; CI kończy się błędem, jeśli różnią się od tego, co jest w repozytorium.

## Wypróbuj bez samochodu

Najszybciej przez wbudowany samochód demo: wybierz "Samochód demo" na stronie Połącz albo uruchom z

```bash
target/release/caruspex --demo --language en
```

`caruspex --help` wypisuje wszystkie opcje aplikacji: `--tcp`, `--port`, `--bluetooth`, `--enet`, `--can`,
`--replay`, `--report`, `--language`, `--theme`, `--page`, `--shot` i `--size`.

Symulator w Pythonie gra silnik Audi A2 na K-Line albo, z `--can`, samochód z CAN z silnikiem
i skrzynią biegów (nagłówki, ISO-TP, tryby 06 i 09 dla każdego sterownika):

```bash
python tools/mock_elm327.py --can
```

Potem połącz aplikację (w Windows plik to `target/release/caruspex.exe`):

```bash
target/release/caruspex --tcp 127.0.0.1:35000 --language en
```

Narzędzie wiersza poleceń działa też z symulatorem:

```bash
target/release/caruspex_cli read --tcp 127.0.0.1:35000
```

### Narzędzie wiersza poleceń

`caruspex_cli <command>` z `--demo`, `--tcp HOST[:PORT]`, `--port NAME [--baud N]`, `--enet HOST|auto`,
`--can SPEC` lub `--replay FILE`:

| Polecenie | Co robi |
|---|---|
| `read` | Kontrolka ostrzegawcza, gotowość i kody usterek, z objaśnieniem dla marki, jeśli zdradza ją VIN |
| `vin` | VIN, co mówi (producent, kraj, rok produkcji, cyfra kontrolna) i pasujący samochód z katalogu |
| `freeze` | Każda zamrożona ramka, po jednej na zapisaną usterkę |
| `lifetime` | Przebieg, paliwo i czas pracy silnika od nowości, tak jak nowe auta w UE muszą je podawać od 2021 roku. Niepotwierdzone: budowę odpowiedzi sprawdzono tylko na jednym aucie |
| `health` | Kontrola kondycji: usterki, gotowość, tryb 06 i seria pomiarów na żywo (`--seconds N`, domyślnie 15) |
| `probe` | Test adaptera: czym naprawdę jest ELM327, jakie polecenia zna, czasy odpowiedzi |
| `uds` | UDS na CAN: identyfikacja i pamięć usterek każdego sterownika (`--ids A,B,...` dla własnych adresów) |
| `custom` | Wartości producenta i własne z wbudowanego pakietu (`--pack NAME`) lub z Torque CSV (`--csv FILE`), jednorazowo |
| `log` | Wartości na żywo jako CSV, wiersz po wierszu do pliku albo na standardowe wyjście (`--pids 0C,0D`, `--every MS`, `--seconds N`), po całym dniu z równie małym zużyciem pamięci jak po minucie |
| `pids` | Wartości na żywo, które oferuje auto (tryb 01), jako CSV albo z `--json` jako JSON. W CSV nie ma numeru VIN |
| `live`, `info`, `clear`, `ecus`, `ports`, `kklcheck` | Wartości na żywo, VIN i pierwsza zamrożona ramka, kasowanie, wszystko dla każdego sterownika, porty szeregowe, autotest kabla KKL |
| `enet`, `interfaces` | Szuka w sieci samochodów BMW i Mini oraz samochodów z DoIP; wypisuje interfejsy CAN tego komputera (sterowniki J2534, SocketCAN) |
| `mcp` | Serwer MCP: programy AI, takie jak Claude Desktop, Claude Code, VS Code czy Cursor, odczytują auto przez Caruspex, zobacz [docs/mcp.md](docs/mcp.md) |
| `version`, `help` | Wersja programu, pełna lista poleceń i opcji |

`--json` wypisuje `read`, `clear`, `live`, `vin`, `health`, `probe`, `freeze`, `info`, `ecus`, `uds` i `custom` jako JSON dla skryptów, `--record FILE`
zapisuje całą sesję z adapterem na potrzeby `--replay`, `--fast-timing` przełącza adapter na agresywne adaptacyjne
taktowanie, `-v` zapisuje w logu każde polecenie do adaptera (razem z `--json` na stderr). `caruspex_cli help` wypisuje wszystko.
`--no-can` trzyma Toyotę 4Runner z 2003 lub 2004 roku z dala od CAN (nawet sama próba może rozstroić jej układ stabilizacji).

```bash
target/release/caruspex_cli health --demo --json > health.json
```

Zrzuty ekranu na tej stronie pochodzą z samochodu demo, zrobione przez samą aplikację:
`--demo --page faults --shot shot.png --size 1440x920` otwiera stronę, po kilku sekundach zapisuje obraz okna
i kończy działanie (`tools/screenshots.sh` robi cały zestaw).

## Struktura projektu

```
crates/caruspex-i18n/       Języki: niemiecki i angielski w kodzie, pozostałe 17 z translations/
crates/caruspex-vehicles/   Dekoder VIN i katalog pojazdów (marki, modele, generacje, złącza, magistrale)
crates/caruspex-data/       Kody usterek, PID-y, adresy sterowników, przyporządkowanie kodu do komponentu
crates/caruspex-link/       Drogi do adaptera (szeregowa, TCP, Bluetooth LE), sterownik ELM327, test adaptera
crates/caruspex-protocols/  OBD-II, UDS, KWP2000 i KWP1281 (K-Line, bajt po bajcie)
crates/caruspex-net/        BMW ENET (HSFZ), DoIP, SLCAN, GVRET, candleLight, SocketCAN, J2534 PassThru
crates/caruspex-record/     Nagrania i odtwarzanie, wartości własne (Torque CSV, pakiety PID), zapis JSON
crates/caruspex-analysis/   Kontrola kondycji, przewodnik po cyklu jazdy, komputer pokładowy, stoper osiągów, test akumulatora
crates/caruspex-demo/       Wbudowany samochód demo: ELM327 z symulowanymi sterownikami
crates/caruspex-local/      Lokalny kanał, którym aplikacja użycza swojego połączenia poleceniu caruspex_cli mcp
crates/caruspex-mcp/        Serwer MCP dla programów AI (caruspex_cli mcp)
crates/caruspex-cli/        Narzędzie wiersza poleceń, z testami na plikach wzorcowych
app/src/                    Interfejs: React 19 i TypeScript (strony, powłoka, stan, raport, i18n)
app/src-tauri/              Aplikacja Tauri: okno, polecenia, sprawdzanie aktualizacji, opcje wiersza poleceń
translations/               Wspólne pliki tłumaczeń dla rdzenia i interfejsu, 20 języków
data/                       Katalog pojazdów jako ręcznie utrzymywany CSV, źródła sterowników i PID-ów
tools/                      Generatory, kontrola tłumaczeń, skrypty pakowania, wydań i zrzutów ekranu, symulator ELM327
docs/                       Zrzuty ekranu do README
packaging/                  Skrypt instalatora Windows, plik pulpitu Linuksa, Info.plist dla macOS
changelog/                  Uwagi do wydań dla każdej wersji, niemiecki i angielski
```

Baza kodów usterek jest generowana: `tools/gen_dtc.py` rozwija regularne rodziny kodów EOBD i
wyselekcjonowane listy w `tools/dtc/` do `crates/caruspex-data/src/generated/*.rs`. Uruchom go ponownie po zmianie danych:

```bash
python tools/gen_dtc.py
```

Katalog pojazdów działa tak samo: edytuj pliki CSV w `data/vehicles/`, a potem uruchom

```bash
python tools/gen_vehicles.py
```

Adresy sterowników i pakiety PID mają `tools/gen_ecus.py` i `tools/gen_pids.py`. Tłumaczenia opisano
w [translations/TRANSLATING.md](translations/TRANSLATING.md); po dodaniu tekstu w kodzie
`python tools/i18n_rust.py` wypisuje, co jeszcze trzeba przetłumaczyć.

## Uwaga o kasowaniu kodów

Tryb OBD 04 kasuje pamięć usterek, zamrożoną ramkę i monitory gotowości. Zaraz potem
samochód nie przejdzie badania emisji spalin, dopóki nie zakończy kilku pełnych cykli jazdy, a kod, którego przyczyna
nadal istnieje, wróci po krótkiej jeździe. Kasowanie to nie naprawa.

<!-- people -->
## Współtwórcy

Kod, dane i tłumaczenia:

<a href="https://github.com/SenseiIssei"><img src="https://github.com/SenseiIssei.png?size=96" width="48" height="48" alt="SenseiIssei" title="SenseiIssei"></a>
<a href="https://github.com/lkusinski"><img src="https://github.com/lkusinski.png?size=96" width="48" height="48" alt="lkusinski" title="lkusinski"></a>
<a href="https://github.com/davidelang"><img src="https://github.com/davidelang.png?size=96" width="48" height="48" alt="davidelang" title="davidelang"></a>
<a href="https://github.com/a0548499477"><img src="https://github.com/a0548499477.png?size=96" width="48" height="48" alt="a0548499477" title="a0548499477"></a>
<a href="https://github.com/iceyy-y"><img src="https://github.com/iceyy-y.png?size=96" width="48" height="48" alt="iceyy-y" title="iceyy-y"></a>
<a href="https://github.com/mhdwasi"><img src="https://github.com/mhdwasi.png?size=96" width="48" height="48" alt="mhdwasi" title="mhdwasi"></a>
<a href="https://github.com/matt2005"><img src="https://github.com/matt2005.png?size=96" width="48" height="48" alt="matt2005" title="matt2005"></a>
<a href="https://github.com/peter9811"><img src="https://github.com/peter9811.png?size=96" width="48" height="48" alt="peter9811" title="peter9811"></a>
<a href="https://github.com/MauroKinjuk"><img src="https://github.com/MauroKinjuk.png?size=96" width="48" height="48" alt="MauroKinjuk" title="MauroKinjuk"></a>
<a href="https://github.com/janokary"><img src="https://github.com/janokary.png?size=96" width="48" height="48" alt="janokary" title="janokary"></a>
<a href="https://github.com/pgibertini"><img src="https://github.com/pgibertini.png?size=96" width="48" height="48" alt="pgibertini" title="pgibertini"></a>

[SenseiIssei](https://github.com/SenseiIssei) · [lkusinski](https://github.com/lkusinski) · [davidelang](https://github.com/davidelang) · [a0548499477](https://github.com/a0548499477) · [iceyy-y](https://github.com/iceyy-y) · [mhdwasi](https://github.com/mhdwasi) · [matt2005](https://github.com/matt2005) · [peter9811](https://github.com/peter9811) · [MauroKinjuk](https://github.com/MauroKinjuk) · [janokary](https://github.com/janokary) · [pgibertini](https://github.com/pgibertini)

Zgłoszenia z prawdziwych aut i komputerów, które doprowadziły do poprawki: [harrifi](https://github.com/harrifi), [FranzBranntvino](https://github.com/FranzBranntvino), [rb9b45n62s-spec](https://github.com/rb9b45n62s-spec), [San0M](https://github.com/San0M), [tolgakurtuluss](https://github.com/tolgakurtuluss), [xiaolong100](https://github.com/xiaolong100), [Frosty-Teh-Snowman](https://github.com/Frosty-Teh-Snowman), [pgibertini](https://github.com/pgibertini)
<!-- /people -->

<!-- legal -->
## Bezpieczeństwo i odpowiedzialność

Caruspex to wolny projekt hobbystyczny dostarczany bez żadnej gwarancji, jak mówi [licencja MIT](LICENSE). Używasz go na własne ryzyko.

- Nigdy nie obsługuj go podczas jazdy. Konfiguruj go na postoju; pasażer może śledzić wartości na żywo.
- Kasowanie błędów, testy elementów wykonawczych i ustawienia podstawowe sprawiają, że samochód coś robi. Caruspex pyta przed każdym z nich; wykonuj je tylko na postoju w zabezpieczonym samochodzie i tylko w pojazdach, przy których wolno ci pracować.
- Caruspex nie zastępuje warsztatu. Kod błędu wskazuje objaw, nie zawsze przyczynę. Hamulce, poduszki powietrzne, układ kierowniczy i wszystko, co ważne dla bezpieczeństwa, należy powierzyć fachowcom.
- Kasowanie to nie naprawa. Skasowane błędy i wyzerowane testy gotowości mogą sprawić, że badanie spalin lub przegląd techniczny nie zostaną zaliczone.
- Caruspex nie zmienia przebiegu, immobilizera, kluczyków, układu oczyszczania spalin ani tachografu, a projekt nie przyjmuje zmian, które by to robiły. Manipulowanie licznikami przebiegu, układem oczyszczania spalin lub tachografami jest w wielu krajach zabronione.

## Znaki towarowe

Nazwy producentów pojazdów, modeli, adapterów, programów i norm (na przykład Volkswagen, Audi, BMW, Mercedes-Benz, Tesla, OBDLink, ELM327, VCDS czy ISTA) są znakami towarowymi ich właścicieli. Pojawiają się tylko po to, by powiedzieć, z jakimi samochodami, adapterami i interfejsami działa Caruspex. Caruspex jest niezależnym projektem i nie jest powiązany, polecany ani sponsorowany przez żadnego producenta pojazdów, producenta adapterów ani dostawcę oprogramowania. Aplikacja i to repozytorium nie używają logo tych firm.

## Licencja i źródła

Kod jest na licencji MIT, zobacz [LICENSE](LICENSE). Biblioteki zawarte w programach i ich licencje są wymienione w [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); aplikacja pokazuje je w ustawieniach. Dane wbudowane w programy:

- Wartości producentów dla około 640 pojazdów, przekształcone z [OBDb](https://github.com/OBDb), jak OBDb na licencji CC BY-SA 4.0: oddzielone od kodu w [data/obdb](data/obdb) z licencją i listą źródeł ([ATTRIBUTION.md](data/obdb/ATTRIBUTION.md)).
- Definicje sygnałów CAN z [opendbc](https://github.com/commaai/opendbc) (comma.ai) i [model3dbc](https://github.com/joshwardell/model3dbc), licencja MIT ([data/opendbc](data/opendbc), [data/tesla](data/tesla)).
- Wartości akumulatora dla Hyundaia Ioniq i Kona, Kii e-Niro, Nissana Leaf i Renault Zoe według OBDb (CC BY-SA 4.0, jak te pakiety), [Open Vehicle Monitoring System](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3) i [evDash](https://github.com/nickn17/evDash) (oba na licencji MIT): [data/pids](data/pids) ([ATTRIBUTION.md](data/pids/ATTRIBUTION.md)).
- Kody silników z artykułów Wikipedii, CC BY-SA 4.0 ([data/engines](data/engines), z artykułem i wersją w każdym wierszu).
- Kody producenta z numeru VIN sprawdzone w [NHTSA vPIC](https://vpic.nhtsa.dot.gov) (domena publiczna) i [Wikidata](https://www.wikidata.org) (CC0); kody, które ma tylko [lista WMI w Wikibooks](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_%28VIN_codes%29/World_Manufacturer_Identifier_%28WMI%29), są na licencji CC BY-SA 4.0 i leżą osobno w [data/wmi](data/wmi). Modele z numeru VIN pochodzą ze zliczeń w otwartych rejestrach pojazdów Nowej Zelandii (NZTA Waka Kotahi), Finlandii (Traficom), Ukrainy (Ministerstwo Spraw Wewnętrznych) i Hiszpanii (DGT), CC BY; numery ramy aut na rynek japoński także z list japońskiego ministerstwa transportu [MLIT](https://www.mlit.go.jp/jidosha/), opracowane, Public Data License 1.0.
- Wymiary pojazdów z [Wikidanych](https://www.wikidata.org) / [RDW Open Data](https://opendata.rdw.nl), CC0.
- Chińskie, japońskie i koreańskie nazwy marek i modeli z [Wikidanych](https://www.wikidata.org), CC0; znaki tradycyjne i uproszczone z [bazy danych Unihan](https://www.unicode.org/reports/tr38/), Unicode License V3.
- Czcionki na licencji SIL Open Font License 1.1: JetBrains Mono ([OFL.txt](resources/fonts/OFL.txt)), Inter ([OFL-Inter.txt](resources/fonts/OFL-Inter.txt)), Plus Jakarta Sans ([OFL-PlusJakartaSans.txt](resources/fonts/OFL-PlusJakartaSans.txt)).
<!-- /legal -->

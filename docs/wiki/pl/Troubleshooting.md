<!-- en: de5d4a3d -->
# Rozwiązywanie problemów

Najpierw wypróbuj [samochód demo](Demo-car.md). Jeśli działa, Caruspex jest w porządku, a problem leży między komputerem a autem.

## Szybka lista kontrolna

1. Czy zapłon jest **włączony**? Inaczej większość sterowników śpi.
2. Czy adapter jest wciśnięty do końca? Czy świeci się jego lampka?
3. Czy z adaptera korzysta inny program diagnostyczny lub aplikacja na telefonie? Zamknij je.
4. Wyciągnij adapter, poczekaj dziesięć sekund i włóż ponownie.
5. Wypróbuj inną kolejność protokołów w [ustawieniach](Settings.md#connection-and-measuring).

## Adapter nie został znaleziony

### Nie pojawia się żaden port

- Niektóre kable tylko ładują. Spróbuj innego.
- Windows: otwórz Menedżera urządzeń. Adapter powinien być pod **Porty (COM i LPT)**. Jeśli jest pod *Inne urządzenia*,
  brakuje sterownika. FTDI i CH340 zwykle instalują się same; dla CP210x i PL2303 pobierz go od producenta układu.
- Linux: twój użytkownik musi być w grupie `dialout`, zobacz [Instalacja](Installation.md#linux).

### Bluetooth

- Adapterów Bluetooth LE nie paruje się w systemie, tylko wyszukuje w Caruspex. OBDLink CX i
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) proszą o parowanie przy łączeniu.
- Adapter łączy się, ale nie odpowiada: zamknij inne aplikacje OBD. Na Androidzie usuń parowanie, włóż adapter ponownie i
  sparuj go jeszcze raz.
- Klasyczne adaptery najpierw paruje się w systemie, PIN to zwykle `1234` albo `0000`.
- Adapter rozmawia tylko z jednym urządzeniem. Wyłącz Bluetooth w telefonie, który używał go wcześniej.
- iPhone: OBDLink MX+ najpierw sparuj w ustawieniach iPhone'a, wymaga wersji z TestFlight. Inne adaptery z klasycznym Bluetooth, jak OBDLink LX, nie mogą działać, zobacz
  [Telefony i tablety](Phones-and-tablets.md#iphone-and-ipad).

### Wi-Fi

- Najpierw połącz się z siecią adaptera. Komunikat "Brak internetu" jest tam normalny.
- Większość używa `192.168.0.10:35000`. Jeśli zostawisz to bez zmian, Caruspex spróbuje też innych znanych adresów, ale tylko
  w sieci, w której jest twoje urządzenie. Jeśli twój ma inny adres, wpisz go.
- iPhone: zezwól na dostęp do sieci lokalnej. Android: zostań w sieci, choć nie ma internetu.

## Adapter odpowiada, auto nie

- Zapłon włączony? To raz uruchom silnik: niektóre auta odpowiadają dopiero wtedy.
- Czy to w ogóle auto z OBD-II? Zobacz [Pojazdy i zakres obsługi](Vehicles-and-coverage.md).
- Klonowi może brakować protokołu twojego auta. Strona **Adapter** w trybie profesjonalnym to sprawdzi.
- VW, Audi, Seat i Skoda sprzed około 2004 roku często potrzebują [kabla KKL](Older-VW-and-BMW-cars.md).
- Czy bezpiecznik gniazda diagnostycznego lub zapalniczki jest przepalony? Wtedy lampka adaptera też się nie świeci.

## Interfejs CAN mówi, że na magistrali jest cisza

- Czy zapłon jest włączony? Uśpione auto nic nie wysyła.
- Wiele nowszych aut nic nie mówi na gnieździe diagnostycznym, dopóki się ich nie zapyta. Naciśnij **Połącz z 500 kbit/s**.
- Jeśli wybrałeś prędkość transmisji, a auto pracuje z inną, Caruspex nic nie wysyła i podaje właściwą.

## Połączenie się zrywa

- Przez Bluetooth i Wi-Fi Caruspex sam próbuje połączyć się ponownie, po czterech pierwszych próbach co minutę. Można to
  zakończyć przyciskiem.
- USB: bez huba, inny kabel. Bluetooth i Wi-Fi: przysuń komputer bliżej.
- Dla powolnego klonu zwiększ w ustawieniach **Cierpliwość wobec adaptera**.
- Po wyłączeniu zapłonu wiele aut kończy rozmowę. To normalne. Caruspex pyta wtedy coraz rzadziej i po 15 minutach przestaje.

## Kabel sieciowy niczego nie znajduje

- Po podłączeniu poczekaj do minuty, aż komputer dostanie adres zaczynający się od `169.254`.
- Zapora może blokować wyszukiwanie. Wpisz adres auta albo zezwól Caruspex na sieć lokalną.

## Wartości na żywo są wolne lub ich brakuje

- Zaznacz mniej wartości. Auta na linii K dają radę tylko z kilkoma na sekundę.
- To auto decyduje, jakie wartości podaje. Czego nie ma na liście, tego nie oferuje.

## System odmawia uruchomienia

Windows i macOS ostrzegają, bo pakiety nie mają płatnego certyfikatu. Co kliknąć, opisuje strona
[Instalacja](Installation.md#windows).

## Nic nie pomaga

Zrób nagranie i [zgłoś problem](Reporting-a-problem.md).

<!-- en: 3b5147e8 -->
# Pierwsze połączenie

Potrzebujesz auta, [adaptera](Choosing-an-adapter.md) i około pięciu minut. Nie masz auta pod ręką? Użyj
[samochodu demo](Demo-car.md).

## Krok po kroku

1. **Znajdź gniazdo.** Jest w zasięgu kierowcy, zwykle pod deską rozdzielczą przy kolumnie kierownicy. Kreator
   konfiguracji pokazuje rysunek; dla {{sockets}} generacji modeli zna dokładne miejsce. Rysunek zawsze pokazuje auto z kierownicą po
   lewej stronie. Jeśli twoja jest po prawej, szukaj po tej stronie.
2. **Włóż adapter.**
3. **Włącz zapłon.** Silnik może pracować, ale nie musi.
4. W Caruspex otwórz **Połącz** i naciśnij **Szukaj adapterów**. Caruspex wypisze, co znalazł na USB i Bluetooth.
5. **Kliknij swój adapter.** Caruspex próbuje po kolei protokołów auta.

<img src="../screenshot-connect.png" alt="Strona Połącz" width="700">

Przy pierwszym uruchomieniu kreator prowadzi cię przez te same kroki. Każdy krok można pominąć, a kreator można
otworzyć ponownie w ustawieniach i na stronie Połącz.

## Według rodzaju adaptera

| Adapter | Co zrobić |
|---|---|
| USB | Podłącz go do komputera; port zostaw ustawiony automatycznie. |
| Bluetooth LE | Wyszukaj i wybierz. Bez parowania, z dwoma wyjątkami: OBDLink CX przyjmuje nowe urządzenie tylko przez pierwsze pięć minut po włożeniu do gniazda, a [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) pyta o sześć cyfr. |
| Klasyczny Bluetooth | Na komputerze najpierw sparuj go w ustawieniach systemu, PIN to zwykle `1234` albo `0000`. Na iPhonie działa to tylko z OBDLink MX+, zobacz [Telefony i tablety](Phones-and-tablets.md#iphone-and-ipad). |
| Wi-Fi | Najpierw połącz się z siecią adaptera. Większość używa adresu `192.168.0.10` i portu `35000`, który jest ustawiony domyślnie. Zostaw go bez zmian, a Caruspex spróbuje też innych znanych adresów w tej sieci. |
| ENET lub DoIP | Podłącz kabel, poczekaj do minuty na automatyczny adres, wybierz **Kabel sieciowy** i zostaw pole puste. |
| ENET z własnym Wi-Fi | Połącz się z jego siecią. Na telefonie wybierz **ENET przez Wi-Fi**, na komputerze **Kabel sieciowy**. Na iPhonie wpisz adres auta. |
| Interfejs CAN | Wybierz **Interfejs CAN**, wskaż urządzenie i 500 kbit/s. [Niektóre interfejsy](Adapters-and-systems.md#can-sticks-listen-first) najpierw słuchają i przyjmują prędkość transmisji auta. |
| Interfejs CAN z Wi-Fi | Połącz się z jego siecią, wybierz **Interfejs CAN przez Wi-Fi** i sprawdź adres. Większość używa `192.168.4.1:23`. |
| Kabel KKL | Ma własne strony w trybie profesjonalnym, zobacz [Starsze auta VW i BMW](Older-VW-and-BMW-cars.md). |

Jeśli Caruspex nie zna nazwy urządzenia Bluetooth, pyta, czy to twój adapter OBD. Potwierdź tylko wtedy, gdy to ten w gnieździe.
Na liście mogą się też znaleźć lampy i drukarki z pobliża.

## Co się dzieje po połączeniu

Caruspex odczytuje VIN i mówi, jakie to auto. Jeśli pasuje kilka modeli, pyta. Auto dostaje swój wpis w
[garażu](Garage-and-backup.md), także [bez VIN](Garage-and-backup.md#cars-without-a-vin), a Caruspex zapamiętuje adapter, port
i protokół, więc następnym razem idzie szybciej.

Potem naciśnij **Odczytaj wszystko** na stronie startowej. Program odczytuje po kolei auto, jego usterki i każdy sterownik. Tylko
odczytuje i niczego nie zmienia. Jeśli jakiś krok nie dostaje odpowiedzi, po chwili przechodzi do następnego. Na koniec możesz utworzyć raport z testu, który pomija VIN i numer rejestracyjny.

## Co dalej

- [Usterki i co robić](Faults-and-what-to-do.md)
- [Kontrola kondycji](Health-check.md)
- [Jak się poruszać po aplikacji](Finding-your-way-around.md)

## Jeśli nie łączy

Caruspex pokazuje krótką listę kontrolną z tym, co już udało mu się ustalić. Najczęstsze przyczyny to wyłączony zapłon, brak
sterownika USB i inny program, który zajmuje adapter. Więcej na stronie [Rozwiązywanie problemów](Troubleshooting.md).

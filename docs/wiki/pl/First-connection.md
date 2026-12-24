<!-- en: 03184d66 -->
# Pierwsze połączenie

Potrzebujesz auta, [adaptera](Choosing-an-adapter.md) i około pięciu minut. Nie masz auta pod ręką? Użyj
[samochodu demo](Demo-car.md).

## Krok po kroku

1. **Znajdź gniazdo.** Jest w zasięgu kierowcy, zwykle pod deską rozdzielczą przy kolumnie kierownicy. Kreator
   konfiguracji pokazuje rysunek; dla {{sockets}} generacji modeli zna dokładne miejsce.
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
| Bluetooth LE | Wyszukaj i wybierz. Bez parowania, z wyjątkiem OBDLink CX: przyjmuje nowe urządzenie tylko przez pierwsze pięć minut po włożeniu do gniazda. |
| Klasyczny Bluetooth | Na komputerze najpierw sparuj go w ustawieniach systemu, PIN to zwykle `1234` albo `0000`. |
| Wi-Fi | Najpierw połącz się z siecią adaptera. Większość używa adresu `192.168.0.10` i portu `35000`, który jest ustawiony domyślnie. |
| ENET lub DoIP | Podłącz kabel, poczekaj do minuty na automatyczny adres, wybierz **Kabel sieciowy** i zostaw pole puste. |
| Interfejs CAN | Wybierz **Interfejs CAN**, wskaż urządzenie i 500 kbit/s. |
| Kabel KKL | Ma własne strony w trybie profesjonalnym, zobacz [Starsze auta VW i BMW](Older-VW-and-BMW-cars.md). |

## Co się dzieje po połączeniu

Caruspex odczytuje VIN i mówi, jakie to auto. Jeśli pasuje kilka modeli, pyta. Auto dostaje swój wpis w
[garażu](Garage-and-backup.md), a Caruspex zapamiętuje adapter, port i protokół, więc następnym razem idzie szybciej.

Potem naciśnij **Odczytaj wszystko** na stronie startowej. Program odczytuje po kolei auto, jego usterki i każdy sterownik. Tylko
odczytuje i niczego nie zmienia. Na koniec możesz utworzyć raport z testu, który pomija VIN i numer rejestracyjny.

## Co dalej

- [Usterki i co robić](Faults-and-what-to-do.md)
- [Kontrola kondycji](Health-check.md)
- [Jak się poruszać po aplikacji](Finding-your-way-around.md)

## Jeśli nie łączy

Caruspex pokazuje krótką listę kontrolną z tym, co już udało mu się ustalić. Najczęstsze przyczyny to wyłączony zapłon, brak
sterownika USB i inny program, który zajmuje adapter. Więcej na stronie [Rozwiązywanie problemów](Troubleshooting.md).

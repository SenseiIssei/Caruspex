<!-- en: 8d2e8137 -->
# Sterowniki

Auto ma wiele małych komputerów. Prosty czytnik pyta tylko silnik. Strona **Wszystkie sterowniki** (tryb profesjonalny) pyta każdy,
do którego potrafi dotrzeć: ABS, poduszkę powietrzną, zestaw wskaźników, klimatyzację i inne.

<img src="../screenshot-ecus.png" alt="Lista sterowników z ich usterkami" width="800">

## Skanowanie

1. Połącz się z włączonym zapłonem i otwórz **Wszystkie sterowniki**.
2. Rozpocznij skanowanie. Tylko odczytuje.
3. Każdy sterownik pokazuje nazwę, numer części, wersję oprogramowania i usterki z rodzajem błędu, na przykład zwarcie.

Caruspex bierze listę adresów wykrytej marki. Możesz też przeszukać wszystkie typowe adresy, co trwa dłużej. Każde
pełne skanowanie zostaje w [garażu](Garage-and-backup.md) i jest porównywane z poprzednim.

## Dobrze wiedzieć

- **Sterownik, który nie odpowiada**, może po prostu nie być zamontowany albo śpi. Niektóre sterowniki milczą przez około pięć sekund po pytaniu
  skierowanym do wszystkich sterowników. Jeśli brakuje któregoś, który powinien tam być, Caruspex czeka i pyta go jeszcze raz.
- **Czas odpowiedzi i milczenie**: gdy sterownik odpowiedział dopiero na ponowne pytanie, jego szczegóły mogą pokazywać, jak długo
  milczał i jak szybko odpowiada, łącznie z czasem, którego potrzebuje adapter. To milczenie nie jest usterką.
- **Sterownik, który odmawia**, jest pokazywany jako "nie do odczytu", nigdy jako "brak usterek". Wynik wymienia sterowniki, których nie udało się odczytać.
- **Gdy połączenie się urwie** w trakcie skanu, dalsze sterowniki są pokazywane jako "nie pytano", a nie jako "niezamontowany".
- **Auta bez CAN** często pozwalają układowi ELM327 dotrzeć tylko do silnika. Usterki silnika, wartości na żywo i gotowość nadal tam działają.
- **Alarm**: w kilku autach zapytanie określonego sterownika może uruchomić alarm. Caruspex pomija ten sterownik i o tym informuje.
  Pyta go tylko wtedy, gdy naciśniesz **Odpytaj mimo to**.
- **Dodatkowe sieci**: z pasującym adapterem OBDLink można też odpytać sterowniki nadwozia Forda (MS-CAN) i General Motors
  (SW-CAN).
- **Kasowanie** działa dla pojedynczego sterownika i tylko dla tych, które znalazło ostatnie skanowanie. Caruspex najpierw pyta.

## Którą drogą dokąd

| Auto | Droga |
|---|---|
| większość aut od około 2008 | ELM327 lub OBDLink przez CAN (UDS) |
| VW, Audi, Seat, Skoda, od około 2004 do 2012 | VW TP 2.0 przez adapter lub interfejs CAN |
| VW, Audi, Seat, Skoda, od około 1990 do 2004 | OBDLink, kabel KKL, zobacz [Starsze auta VW i BMW](Older-VW-and-BMW-cars.md) |
| BMW i Mini od serii F | kabel ENET lub ELM327 |
| auta z DoIP, od około 2016 | kabel sieciowy; listy adresów są jeszcze krótkie |
| ciężarówki i autobusy | SAE J1939 |

{{units}} sterowników w {{unit-families}} rodzinach marek jest znanych z nazwy i adresu. Niektóre nowsze auta nie przepuszczają przez
swój gateway nikogo poza narzędziami producenta. Caruspex nie próbuje tego obejść.

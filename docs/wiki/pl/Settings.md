<!-- en: 8199679d -->
# Ustawienia

Wszystko działa od razu, oprócz języka i wyglądu, które zmieniają się przy następnym uruchomieniu.

## Ustawienia codzienne

| Ustawienie | Co robi |
|---|---|
| Tryb | Początkujący albo Profesjonalny, zobacz [Jak się poruszać po aplikacji](Finding-your-way-around.md) |
| Otwórz kreator konfiguracji | prowadzi ponownie od adaptera do pierwszego połączenia |
| Wysoki kontrast, rozmiar czcionki | łatwiej czytać, także w słońcu |
| Przy uruchomieniu łącz z ostatnio używanym portem | oszczędza kliknięcie, jeśli zawsze używasz tego samego adaptera |
| Pilnuj nowych kodów usterek podczas pomiaru | pyta co 30 sekund, na początku wyłączone |

## Połączenie i pomiar

To ustawienia dla kłopotliwych adapterów. Domyślne pasują prawie wszystkim.

| Ustawienie | Domyślnie | Kiedy zmienić |
|---|---|---|
| Szybkość transmisji adaptera | automatycznie | znasz szybkość i chcesz łączyć się szybciej |
| Kolejność protokołów | najpierw linia K | *najpierw CAN* trochę szybciej znajduje nowsze auta |
| Cierpliwość wobec adaptera | 100 % | więcej dla powolnego klonu |
| Sterowanie czasem | standardowe | *szybsze* tylko z dobrym adapterem |
| Odstęp między dwoma żądaniami | 20 ms | 0 oznacza tak szybko, jak adapter potrafi |
| Okno czasowe wykresu | 60 s | do jednej godziny |
| Rozszerzona sesja diagnostyczna | włączony | wyłącz, jeśli jej nie chcesz, zobacz [Wartości na żywo](Live-values.md#values-of-the-maker) |
| Próby trwałego kasowania | 5 | |
| Pytaj przed skasowaniem | włączony | zostaw włączone |
| Działaj dalej w tle (tylko Android) | włączone | wyłącz, jeśli komputer pokładowy i kalibracja mają się zatrzymać, gdy aplikacja nie jest na ekranie |

## Okno i język

- **Język**: 20 języków albo język systemu. **Wygląd**: ciemny, jasny lub jak w systemie.
- Sprawdzanie nowej wersji i **Instaluj aktualizacje automatycznie**, zobacz
  [Aktualizacje i sprawdzanie pobranych plików](Updates-and-verifying-downloads.md).

- **Jednostki** i **Waluta**: według regionu albo wybrane ręcznie, na przykład mile, °F, galony i mpg.

## Co należy do jednego auta

Paliwo, pojemność silnika, pojemność zbiornika, tablice i własne wartości nie są w ustawieniach. Caruspex przechowuje je przy każdym aucie w
[garażu](Garage-and-backup.md) i sam je zmienia, gdy łączysz się z innym autem. Są częścią kopii zapasowej.

## AI czyta

Program AI na tym komputerze może korzystać z połączenia Caruspex, tylko do odczytu i tylko do chwili zamknięcia Caruspex. Jest
to wyłączone, dopóki tego nie włączysz. Co to oznacza, opisuje strona [Programy AI](AI-programs.md).

## Twoje dane

- **Dziennik**: dziennik można też zapisywać do pliku. W odróżnieniu od okna plik niczego nie ukrywa i może zawierać pełny VIN.
- **Otwórz miejsce przechowywania** pokazuje folder ze wszystkim, co zapisał Caruspex.
- **Usuń wszystkie dane** usuwa garaż, dane kalibracji, ustawienia i raporty na tym urządzeniu. Tego nie da się cofnąć. W aucie nic się nie
  zmienia. Pliki zapisane przez ciebie zostają.

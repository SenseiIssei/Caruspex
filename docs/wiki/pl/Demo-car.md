<!-- en: 26a48e48 -->
# Samochód demo

Samochód demo jest wbudowany w Caruspex. To symulowany adapter z symulowanym autem za nim, więc każdą stronę można wypróbować
bez auta, adaptera i internetu.

## Uruchamianie

- W aplikacji: **Połącz**, potem **Samochód demo**.
- Z terminala: `caruspex --demo` albo narzędziem wiersza poleceń `caruspex_cli read --demo`.

## Co symuluje

- Nowoczesne auto benzynowe z CAN, które odpala, rozgrzewa się na biegu jałowym, a potem powtarza przejazd: przyspieszanie, stała jazda, hamowanie, postój.
- Sterownik silnika i skrzyni biegów z zapisanymi i oczekującymi usterkami, zamrożonymi danymi, gotowością i testami podzespołów.
- ABS, poduszkę powietrzną, zestaw wskaźników i klimatyzację, które odpowiadają tylko przez UDS, jak w prawdziwym aucie.
- Kasowanie: usterki znikają, a monitory gotowości zaczynają od zera, tak jak w rzeczywistości.
- Ciężarówkę z pięcioma sterownikami na SAE J1939.
- Dla stron KKL i BMW na liście portów są symulowane auta: Audi A2, BMW E46 i BMW E60.

To auto jest zmyślone. Jego usterki i wartości nic nie mówią o żadnym prawdziwym modelu.

## Dla programistów

| Przełącznik | Co robi |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` lub `obdlink-ex` | adapter demo odpowiada jak OBDLink z dodatkowymi sieciami |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | po tym czasie wyciąga kabel, żeby zobaczyć, jak wygląda utrata połączenia |

Tak samo można odtworzyć prawdziwą sesję, zobacz [nagrania](Reports-and-recordings.md#recordings).

## Pakiety pojazdów

Zamiast wbudowanego auta tryb demo może wczytać pakiet pojazdu. To plik JSON, który opisuje auto: protokół, sterowniki,
wartości, VIN i usterki. Jest przeznaczony dla osób, które testują Caruspex albo na nim budują.

Na stronie **Połącz** wybierz samochód demonstracyjny, a potem pakiet z listy pod nim. Pole **Ziarno** przyjmuje liczbę albo `random`.
To samo ziarno powtarza przebieg.

| Wbudowany pakiet | Co to jest |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, bez VIN, poziom paliwa tylko z własnego zapytania producenta |
| `j1850-vpw` | J1850 VPW z VIN i poziomem paliwa |
| `iso9141-no-vin` | ISO 9141-2, bez VIN, tylko kilka wartości |
| `can29-two-units` | CAN z 29 bitami, dwa sterowniki odpowiadają na to samo zapytanie |
| `kwp-fast` | KWP2000 z fast init |
| `multi-ecu-legacy` | J1850 VPW, odpowiedzi dwóch sterowników się zderzają |
| `refuel-and-disconnect` | o ustalonej porze bak zostaje zatankowany, a połączenie się urywa |
| `intermittent-faults` | usterki i cisza, które pojawiają się losowo |
| `wrong-fuel-sender` | CAN, czujnik paliwa, który pokazuje 75 % przy rzeczywistym poziomie 50 %, z chlupotaniem, oraz zużycie paliwa pod 015E |
| `random-drive-car` | CAN, samochód, którego trasa i fizyka są losowe i zapisane jako wzory |
| `tank-sim-random-van` | J1850 PWM, furgon z losowym zbiornikiem i tankowaniem oraz realistycznym szumem; poziom paliwa tylko przez 2216C1 |
| `tank-sim-random-van-low-noise` | J1850 PWM, ten sam furgon z niewielkim szumem |

### Uruchamianie pakietu bez tej strony

| Wiersz poleceń | Aplikacja | Co robi |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | wczytuje wbudowany pakiet albo plik |
| `--demo-variant <name>` | | stosuje nazwaną odmianę pakietu (można powtarzać) |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | ustawia ziarno |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | naprawia drobne błędy w pakiecie i je wypisuje |

### Pakiet z własnego nagrania

`caruspex_cli pack-from-recording <recording> -o <pack.json>` zamienia [nagranie](Reports-and-recordings.md#recordings) w
pakiet, który odpowiada tak jak nagrane auto.

- VIN, numery seryjne, kody warsztatów i adresy są zastępowane zmyślonymi. Z `--include-vin` zostają.
- Podsumowanie pokazuje każdą zastąpioną wartość obok oryginału. Zachowaj je dla siebie.
- Istniejący plik jest zastępowany tylko z `--force`. Nagranie nigdy nie jest zmieniane.

### Pisanie pakietu

- **Wartości** mogą być stałe, podążać za wbudowaną jazdą albo być rampą, krzywą, schodkami, sekwencją lub szumem. `sequence`
  przesuwa się dalej przy każdym odczycie; z `repeat` false zostaje na ostatniej wartości.
- **Zdarzenia** następują o ustalonym czasie (`at_s`), po pewnej liczbie zapytań (`at_request`) albo losowo (`chance_per_request`,
  `rate_per_minute`, ograniczone przez `cooldown_s`, `max_times`, `after_s` i `before_s`). Zrywają połączenie, uciszają
  sterownik albo zmieniają jego usterki.
- **Kolizje**: `collision` sprawia, że odpowiedź przychodzi jako `data_error`, `garbled` albo `duplicate`.
- **Po przerwie** spowodowanej zdarzeniem ponowne połączenie kontynuuje ten sam przebieg. Jeśli sam się rozłączysz albo wybierzesz
  inny pakiet lub ziarno, przebieg zaczyna się od nowa.
- **Powtarzanie przebiegu**: zdarzenia zależne od czasu mogą na wolniejszym komputerze trafić w inne zapytanie.
- **Notatki (`note`)**: każdy obiekt w pakiecie może mieć łańcuch `"note"`, czyli komentarz dla osób czytających pakiet. Nie jest zapisywany, niczego nie zmienia podczas działania pakietu, nie jest pokazywany w aplikacji i nie jest tłumaczony. Inne nieznane pola są nadal zgłaszane.
- Zgodnie z konwencją sygnały pośrednie, które nie należą do tego, co zgłasza samochód, nazywają się `tmp_<część>_...`, gdzie `<część>` oznacza część pakietu, do której należą, na przykład `tmp_trip_`, `tmp_tank_` lub `tmp_noise_`, a sygnały każdej części stoją w pliku razem. Sygnał pośredni czytany tylko przez jeden wzór jest przy wczytywaniu pakietu wstawiany do tego wzoru.
- W `random-drive-car` sygnały `starts` (dotychczasowe uruchomienia silnika) i `litres_used` (paliwo zużyte od początku przebiegu) służą do podglądu podczas testowania; nic w pakiecie ich nie czyta.
- **Ograniczenia**: plik ma najwyżej 1 MB. Nieznane pola, wartości odwołujące się do siebie w kółko i łańcuchy dłuższe niż
  16 wartości są odrzucane. Każdy błąd jest podany razem z miejscem, na przykład `signals.fuel.then[1].clamp`.

<!-- en: cf380211 -->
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

## Zegar samochodu demo

Uruchomiona z `--demo-clock`, aplikacja prowadzi samochód demo lub nagranie na jednym zegarze, którym możesz sterować.
Bez tej opcji aplikacja działa jak dotychczas. Tak uruchomiona instancja nie oferuje prawdziwych adapterów ani połączeń
sieciowych.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

Pojazd lub nagranie wybiera się przez `--demo-vehicle`, `--demo`, `--demo-pack` lub `--replay`, albo w pliku
konfiguracji startowej podanym przez `--demo-config`. Tylko ten jeden jest oferowany na stronie **Połącz**. Pozostaje w
pamięci po rozłączeniu, więc ponowne połączenie kontynuuje ten sam przebieg w bieżącym czasie.

Pasek tytułu pokazuje czas przebiegu. Otwiera panel sterowania czasem, który wstrzymuje zegar, dopóki jest otwarty.
Panel pokazuje ustawienie wstępne i ustawienia czasu oraz oferuje:

- tempo: pole liczbowe, przyciski 0.25, 0.5, 1, 2 i 10 oraz **Tak szybko, jak to możliwe**;
- **Wstrzymaj** i **Wznów**;
- przewijanie do przodu o liczbę sekund lub do czasu przebiegu, które wykonuje każde zdarzenie po drodze;
- skok o liczbę sekund, który przechodzi dalej bez wykonywania zdarzeń pomiędzy i zniekształca symulację.

| Opcja | Co robi |
|---|---|
| `--demo-rate <r>` lub `--demo-rate max` | tempo początkowe lub tak szybko, jak to możliwe |
| `--demo-preset <name>` | jedno z `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` |
| `--demo-sim-latency none\|grouped\|per-item` | jak symulator nadaje czas swoim odpowiedziom |
| `--demo-app-processing real\|encoded\|zero` | zmierzony, stały lub żaden czas przetwarzania w aplikacji |
| `--demo-idle paced\|skip` | odczekać czas bezczynności lub przejść od razu do następnego zdarzenia |
| `--demo-start-date <date>` | data kalendarzowa czasu przebiegu 0 |
| `--demo-script <file>` | wykonać polecenia środowiska testowego w podanych czasach przebiegu |
| `--demo-record-costs <file>` | zapisz zmierzone czasy przetwarzania do pliku, przy rzeczywistym przetwarzaniu |
| `--demo-log-scheduling` | zapisać dziennik planowania symulatora |
| `--demo-debug-clock-events` | tylko do diagnostyki zegara aplikacji: wysyłaj każde zdarzenie zegara. Bardzo dużo komunikatów i generuje dużo danych; domyślnie wyłączone |
| `--replay-pacing realtime\|fast` | początkowe odtwarzanie nagrania |

Narzędzie wiersza poleceń uruchamia te same skrypty środowiska testowego za pomocą `caruspex_cli log --demo-clock --demo-script <file>` i zapisuje koszty za pomocą `--demo-record-costs <file>`. Nie ma okna i odrzuca polecenia skryptu, które sterują panelem sterowania czasem. Jeśli polecenie skryptu się nie powiedzie, narzędzie wiersza poleceń kończy działanie z błędem.

Zwykle aplikacja nie wysyła zdarzeń `demo_clock`. Interfejs odczytuje bieżący stan zegara pięć razy na sekundę.
Używaj `--demo-debug-clock-events` lub `"debug_clock_events": true` w pliku konfiguracji startowej `--demo-config`
tylko po to, aby ustalić, dlaczego zegar działa nieprawidłowo. Ten tryb diagnostyczny generuje bardzo dużo
komunikatów i dużo danych. Jest domyślnie wyłączony. Narzędzie wiersza poleceń przyjmuje to samo pole konfiguracji,
ale nie zapisuje zdarzeń zegara.

Podczas odtwarzania nagrania ten sam panel pokazuje numer przebiegu nagrania. Odtwarzanie w czasie rzeczywistym działa z
tempem 1, szybkie tak szybko, jak to możliwe, a każde inne tempo można wybrać. Nagranie nie ustawia zegara: jego
odpowiedzi są planowane na czasie przebiegu, a gdy jeden przebieg nagrania się kończy, zaczyna się następny.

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

### Uruchamianie pakietu bez tej strony

| Wiersz poleceń | Aplikacja | Co robi |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | wczytuje wbudowany pakiet albo plik |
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
- **Ograniczenia**: plik ma najwyżej 1 MB. Nieznane pola, wartości odwołujące się do siebie w kółko i łańcuchy dłuższe niż
  16 wartości są odrzucane. Każdy błąd jest podany razem z miejscem, na przykład `signals.fuel.then[1].clamp`.

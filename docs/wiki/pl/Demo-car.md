<!-- en: 78ec6ef8 -->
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

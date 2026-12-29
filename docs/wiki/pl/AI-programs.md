<!-- en: 92619711 -->
# Programy AI

Program AI na twoim komputerze może odczytać auto przez Caruspex. Pytasz własnymi słowami, na przykład „Co jest nie tak z moim
autem?”, AI wybiera pytanie, a Caruspex wykonuje odczyt. Działa to z każdym programem, który obsługuje *Model Context
Protocol* (MCP).

**Na razie przetestowano to tylko z samochodem demo, z nagraniami i z symulowanymi adapterami, nie w prawdziwym aucie.**

## Zanim zaczniesz

- **Odpowiedzi trafiają do wybranej przez ciebie AI**, w większości programów na serwery jej producenta. Dlatego VIN jest
  skracany, a numery seryjne pomijane. Garaż nigdy nie jest odczytywany.
- **Tylko przy zaparkowanym aucie**, nigdy podczas jazdy.
- **AI może się mylić.** Caruspex mówi, co zostało zmierzone. To, co AI z tego zrobi, to już jej sprawa. Kod usterki wskazuje
  obwód, a nie część do kupienia.

## Konfiguracja

1. Potrzebujesz [narzędzia wiersza poleceń](Command-line.md) `caruspex_cli`. Instalator dla Windows ma je w zestawie.
2. Wpisz je w swoim programie AI jako serwer lokalny: pełna ścieżka do `caruspex_cli` jako polecenie i `mcp` jako argument.
   Dokładny wpis dla każdego programu znajdziesz w [docs/mcp.md](../mcp.md#setting-it-up).
3. Wypróbuj bez auta: poproś AI o połączenie z samochodem demo.

Program AI sam uruchamia Caruspex i go zamyka. Nie jest otwierany żaden port sieciowy.

## Co potrafi AI

| Potrafi | Potrzebne auto |
|---|---|
| objaśnić kod usterki, znaleźć model i jego gniazdo diagnostyczne, wymienić adaptery | nie |
| odczytać usterki, wartości na żywo, gotowość monitorów, sterowniki i kontrolę stanu | tak |
| skasować usterki silnika i skrzyni biegów, tylko jeśli pozwoliłeś na to na początku | tak |

Nie ma tam kodowania, testu elementów wykonawczych ani ręcznie wpisywanych komend. Te narzędzia tam nie istnieją.

## Czytanie razem z aplikacją

Gdy Caruspex jest otwarty i połączony, AI może korzystać z tego połączenia, także z adapterami Bluetooth LE, których sama nie
potrafi otworzyć. Włącz to w [ustawieniach](Settings.md) pod **AI czyta**. Kończy się, gdy zamkniesz Caruspex.

- AI może tam tylko odczytywać. Kasowanie w ten sposób nie jest możliwe.
- To, co ty klikniesz, ma pierwszeństwo. Możesz zminimalizować Caruspex albo pracować w innym oknie, AI czyta dalej.
- W aucie bez VIN model wybrany przez ciebie w Caruspex liczy się także dla AI.
- Pasek tytułu pokazuje, że to jest włączone i co jest odczytywane. **Co odczytała AI** wymienia ostatnie zapytania.

## Pozwolenie na kasowanie usterek

Bez argumentu `--allow-clear` i folderu AI nie może niczego skasować. Z nim Caruspex najpierw zapisuje kody w tym folderze.
Potem twój program AI pokazuje pytanie od Caruspex z tymi kodami. Liczy się tylko twoje tak w tym miejscu i tylko raz.
Najpierw przeczytaj, [co robi kasowanie](Faults-and-what-to-do.md#clearing-faults).

## Warto wiedzieć

- Adapter obsługuje jeden program naraz. Najpierw rozłącz aplikację albo pozwól AI czytać razem z nią.
- Na adapter Wi-Fi pod innym adresem niż `192.168.0.10:35000` trzeba pozwolić za pomocą `--wifi`.
- **Toyota 4Runner z 2003 i 2004 roku:** dodaj `--no-can`, zobacz
  [Protokoły](Protocols.md#a-car-that-must-not-be-asked-over-can).
- Wszystkie argumenty i pomoc przy problemach są w [docs/mcp.md](../mcp.md).

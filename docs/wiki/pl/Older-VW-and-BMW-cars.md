<!-- en: 9d8f9f58 -->
# Starsze auta VW i BMW

Te strony są dla aut starszych niż diagnostyka przez CAN. Są w trybie profesjonalnym pod **Starsze auta (K-Line)** i używają
kabla z układem szeregowym zamiast ELM327. Działają na komputerze, nie na telefonie.

## VW, Audi, Seat i Skoda z kablem KKL

Kabel KKL (VAG 409.1) dociera do każdego sterownika w autach z lat około 1990 do 2004. Caruspex mówi w KWP1281 i KWP2000 i
sam ustala, którego używa dany sterownik.

| Strona | Co robi |
|---|---|
| Pierwszy test w aucie | sprawdza kabel i auto krok po kroku, tylko odczytuje, najlepsze miejsce na początek |
| Sterowniki przez KKL | skanowanie, usterki, bloki pomiarowe |
| Przepustnica | podstawowe ustawienie przepustnicy |
| Adaptacja i testy wyjść | odczytuje kanały adaptacji, uruchamia test wyjść |

### Konfiguracja kabla

1. Jeśli możesz, weź kabel z oryginalnym układem FTDI. Najtańsze klony gubią bajty.
2. W Windows ustaw **licznik opóźnienia** (latency timer) portu na 1 ms: Menedżer urządzeń, Porty, twój kabel, Ustawienia portu, Zaawansowane.
3. Podłącz go bezpośrednio do komputera, bez huba USB, i zamknij inne programy diagnostyczne.
4. Sprawdź go bez auta: `caruspex_cli kklcheck --port COM3`

### Co jest ograniczone i dlaczego

- **Podstawowe ustawienie** przepustnicy: tylko przez KWP1281, tylko dla silnika, tylko bloki 060 i 098. Przez KWP2000 i
  TP 2.0 jest zablokowane, bo nie ma udokumentowanego bezpiecznego sposobu. Nie używaj go przez te protokoły w wersjach przed 0.32.
- **Test wyjść**: tylko dla silnika (01), klimatyzacji (08) i centralnej elektryki (09). Porusza prawdziwymi częściami, więc dla
  poduszek powietrznych, hamulców, układu kierowniczego i całej reszty pozostaje zablokowany.
- **Kanały adaptacji** są tylko do odczytu. Zła wartość w złym kanale może unieruchomić auto.

Wszystko, co porusza jakąś częścią, najpierw pyta. Zaparkuj auto, wyłącz silnik, trzymaj ręce z dala od komory silnika.

## BMW serii E przez linię K

Z **kablem K+DCAN** w położeniu K-line strona **BMW przez K-Line** pyta sterowniki modeli od E36 do E90 do
około marca 2007 przez DS2, KWP2000 i BMW-FAST. Skanowanie trwa około pół minuty.

- Pokazywane są sterowniki z identyfikacją i usterkami. BMW nie publikuje opisów tych kodów, więc większość to same numery.
- Kasowanie jest możliwe po potwierdzeniu. Nie ma tu kodowania, adaptacji ani testów wyjść.
- Położenie D-CAN kabla nie jest obsługiwane.

> Ta część była dotąd testowana tylko na symulowanych autach, nie na prawdziwym BMW. [Raport](Reporting-a-problem.md) pomaga.

Do BMW i Mini od serii F użyj kabla ENET lub ELM327, zobacz [Sterowniki](Control-units.md).

Więcej o kablach: [KKL](https://senseiissei.github.io/Caruspex/en/kkl.html),
[K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html), [ENET](https://senseiissei.github.io/Caruspex/en/enet.html).

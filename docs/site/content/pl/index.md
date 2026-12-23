# Caruspex

Caruspex to darmowy program diagnostyczny do samochodów i motocykli. Działa na Windows, Linux i macOS, mówi w 18 językach i współpracuje z adapterami, które ludzie naprawdę mają: tanią wtyczką ELM327, OBDLinkiem, kablem KKL do starszych aut z koncernu Volkswagena, kablem ENET do BMW i profesjonalnymi interfejsami CAN.

![Przegląd ze wskaźnikami na żywo](screenshot-overview.png)

{{start}}

## Co potrafi

- Odczytuje i kasuje kody błędów, wyjaśnia je prostymi słowami i mówi, czy możesz jechać dalej.
- Pokazuje wartości na żywo: temperatury, prędkość, skład mieszanki, ciśnienie doładowania, napięcie akumulatora i wiele więcej, jako liczby i jako wykresy.
- Odpytuje każdy sterownik w aucie, nie tylko silnika, na tyle, na ile pozwala samochód i adapter.
- Sprawdza auto używane przed zakupem: czy VIN się zgadza, czy przebiegi są zgodne, czy krótko wcześniej skasowano błędy?
- Pokazuje auto jako szklany model, w którym usterki i wartości świecą tam, gdzie ich miejsce.
- Mówi, co zrobić dalej: zatrzymać się od razu, wkrótce jechać do warsztatu albo może poczekać.

## Od czego zacząć

1. [Zainstaluj Caruspex](install.md) na swoim komputerze.
2. Przejdź [pierwsze kroki](first-steps.md): wypróbuj samochód demo, potem podłącz własny.
3. Znajdź swój adapter w dziale [adaptery i interfejsy](interfaces.md).
4. Przeczytaj w dziale [prywatność](privacy.md), co Caruspex zapisuje i wysyła. W skrócie: nic nie opuszcza twojego komputera, chyba że sam to udostępnisz.

> Caruspex głównie odczytuje. Zapisuje tylko po zapytaniu cię o zgodę: kasowanie kodów błędów oraz, przez kabel VAG KKL, test elementów wykonawczych i podstawowe ustawienie przepustnicy (tylko przez KWP1281). Nigdy nie koduje sterowników, nigdy nie zmienia przebiegu i nigdy nie rusza immobilizera.

## Bez instalacji

- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=pl) odczytuje i kasuje kody błędów bezpośrednio w przeglądarce, przez adapter ELM327 na USB lub Bluetooth LE. Działa w Chrome i Edge. To prototyp, dotąd testowany tylko z emulatorem Caruspex.
- [Baza kodów błędów](https://senseiissei.github.io/Caruspex/pl/dtc/index.html) objaśnia ponad 3400 ogólnych kodów, każdy na osobnej stronie: znaczenie, pilność, częste przyczyny i to, co można sprawdzić samemu.

## Uczciwy stan

Caruspex jest zbudowany według specyfikacji i testowany na symulowanych sterownikach, udawanych bramkach i udawanych sterownikach urządzeń. Na prawdziwym sprzęcie sprawdzono do tej pory: OBDLink z układem STN2232, bez samochodu, oraz kabel KKL w Audi A6 C5 (2001), w którym odpowiedziały silnik, ABS i poduszki powietrzne. Jeśli wypróbujesz Caruspex na swoim aucie, wyślij proszę [raport z testu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml): każdy raport wydłuża listę przetestowanych aut.

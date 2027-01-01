# Najczęściej zadawane pytania

## Czy Caruspex coś kosztuje?

Nie. Caruspex to wolne oprogramowanie na licencji MIT, bez reklam, kont i płatnych dodatków.

## Jaki adapter kupić?

Dla większości osób najlepszym startem jest ELM327 na USB z układem FTDI lub CH340 albo OBDLink (Bluetooth lub USB). Do VW, Audi, Seata i Skody sprzed około 2004 roku dokup [kabel KKL](kkl.md); do BMW i Mini od serii F [kabel ENET](enet.md). [Przegląd interfejsów](interfaces.md) je porównuje.

## Czy zadziała z moim autem?

Każde auto z OBD-II lub EOBD działa w zakresie silnika: w Europie benzynowe od 2001 roku i diesle od 2004, w USA od 1996, w Japonii nowe modele od października 2008. Starsze auta koncernu VW od około 1990 roku działają przez kabel KKL. Strona **Pojazdy** mówi, która droga działa dla danego auta. Motocykle od Euro 5 działają z kablem adaptera do ich wtyczki diagnostycznej.

## Czy przetestowano go na moim aucie?

Caruspex jest testowany na symulowanych sterownikach. {{tested-cars}} Pomóż proszę [raportem z testu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml).

## Czy Caruspex może zepsuć mi auto?

Caruspex głównie odczytuje. Zapisuje tylko po zapytaniu cię o zgodę: kasowanie kodów błędów oraz, przez kabel VAG KKL, test elementów wykonawczych i podstawowe ustawienie przepustnicy (tylko przez KWP1281). Nigdy nie koduje, nigdy nie programuje i nigdy nie zmienia wartości adaptacji. Nie używaj go podczas jazdy.

## Czy może zmienić przebieg, immobilizer albo dokodować funkcje?

Nie i nie będzie tego robić. To samo dotyczy kluczy, danych poduszek powietrznych i zderzeń, hamulców, układu kierowniczego, oczyszczania spalin i flashowania. To sprawa prawnie drażliwa albo niebezpieczna i nie do tego służy to narzędzie. Funkcji też nie koduje.

Co jest na razie: Caruspex potrafi skasować przypomnienie o przeglądzie we wbudowanym samochodzie demo. Najpierw pyta, zapisuje starą wartość, odczytuje to, co zapisał, i potrafi cofnąć zmianę. W prawdziwym samochodzie odmawia. Nigdy nie wypróbowano tego na prawdziwym samochodzie.

## Dlaczego adapter podaje wersję 2.1, a niektóre rzeczy nie działają?

Wiele tanich adapterów podaje nowszą wersję ELM327, niż naprawdę mają. **Test adaptera** sprawdza, jakie polecenia adapter naprawdę zna.

## Dlaczego wartości w moim starszym aucie są wolne?

Auta na K-Line (w Europie mniej więcej od 2001 do 2007 roku) odpowiadają z natury wolno. Auta z CAN są dużo szybsze.

## Czy Caruspex gdzieś wysyła moje dane?

Nie. Tylko sprawdzanie aktualizacji pyta GitHuba o najnowszą wersję, i to dopiero po twoim "tak"; można to zmienić w każdej chwili. Zobacz [prywatność](privacy.md).

## Jak mogę pomóc?

Wyślij raport z testu swojego auta, udostępnij nagranie, zgłaszaj błędy albo popraw tłumaczenie: przewodnik to [TRANSLATING.md](https://github.com/SenseiIssei/Caruspex/blob/main/translations/TRANSLATING.md), a przycisk **Popraw tłumaczenie** w ustawieniach go otwiera.

Kod też jest mile widziany: [CONTRIBUTING.md](https://github.com/SenseiIssei/Caruspex/blob/main/CONTRIBUTING.md) wyjaśnia (po angielsku), jak zbudować Caruspex i czego potrzebuje pull request.

## Pytanie albo problem? {#contact}

Napisz maila na [dev@senseiissei.dev](mailto:dev@senseiissei.dev) albo napisz na [GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose)ie, obie drogi są dobre. Na GitHubie każdy może to przeczytać. Nie podawaj numeru VIN ani innych prywatnych danych, jeśli nie chcesz ich udostępniać.

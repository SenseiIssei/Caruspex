# Prywatność

Caruspex działa na twoim komputerze. Nie ma konta, chmury ani śledzenia.

## Co jest zapisywane

Wszystko zostaje na twoim komputerze:

| Co | Kiedy | Gdzie |
|---|---|---|
| Ustawienia | zawsze | folder ustawień twojego systemu (pokazuje go przycisk **Otwórz miejsce przechowywania** w ustawieniach) |
| Garaż: VIN, auto, kontrole, stany licznika, ostatnie dziesięć skanowań wszystkich sterowników (numery części, wersje oprogramowania, kody usterek), ostatnie dwadzieścia wyników testów podzespołów (tryb 06), ostatnie działające połączenie, to, co odróżnia auta bez VIN (numer seryjny i oprogramowanie sterowników), adaptery przypisane do auta | po podłączeniu auta | obok ustawień, w folderze danych Caruspex |
| Co Caruspex zapisał w samochodzie (na razie tylko demo): czas, VIN, numer części sterownika, stara i nowa wartość, kody usterek przed i po | tylko gdy zlecisz zapis | folder `writes` obok garażu |
| Nagrania i pliki CSV | tylko gdy je uruchomisz | tam, gdzie je zapiszesz |
| Ostatnie minuty wartości na żywo, najwyżej dziesięć | podczas pomiaru wartości na żywo | tylko w pamięci, do podłączenia następnego auta lub zamknięcia Caruspex |
| Plik kalendarza z terminami serwisu: nazwa auta, czynności serwisowe z notatkami, bez VIN | tylko gdy go zapiszesz | tam, gdzie go zapiszesz |
| Plik dziennika | tylko jeśli włączysz go w ustawieniach | ścieżka, którą wybierzesz |
| Raporty awarii | tylko jeśli Caruspex się zawiesi | folder `crash-reports` obok garażu |
| Raporty o problemach | tylko gdy zgłoszenie musi czekać na internet, oraz numery wysłanych zgłoszeń | folder `problem-reports` obok garażu |
| Własne wartości na żywo | tylko gdy zaimportujesz listę | `custom_pids.csv`, `kept_values.json`, obok ustawień |
| Raporty z pierwszego testu KKL | tylko gdy zapiszesz raport | folder `test-reports` w folderze ustawień; numer VIN i numer immobilizera są skracane, chyba że zaznaczysz pole |
| Dane kalibracji czujnika | tylko po dodaniu krzywej w garażu | folder `calibration` obok `garage.json`, bez daty, położenia i numeru VIN |

Każdy z tych plików możesz w dowolnej chwili usunąć. Na telefonie kopia zapasowa systemu (Google, iCloud) może zawierać ich kopię.

## Co jest wysyłane

Przy każdej instalacji, także po aktualizacji ze starszej wersji, Caruspex pyta raz, czy ma szukać aktualizacji. Dopiero po odpowiedzi "tak" pyta GitHub, czy jest nowsza wersja, przy starcie i co sześć godzin, dopóki działa. Nic o tobie ani o aucie nie jest przy tym wysyłane. Bez "tak" żadne zapytanie nie trafia do GitHuba. Możesz to zmienić w każdej chwili w ustawieniach, w sekcji **Okno i język**. Poza tym Caruspex łączy się z internetem tylko wtedy, gdy wysyłasz zgłoszenie problemu albo plik z pełnego sprawdzenia (zobacz niżej). Komunikacja z adapterem Wi-Fi, kablem ENET czy autem DoIP zostaje w twojej sieci lokalnej.

Od wersji 0.42 jest jeszcze jedno zapytanie, i to tylko wtedy, gdy w komputerze pokładowym wybierzesz kraj dla ceny paliwa. Caruspex pobiera wtedy, najwyżej raz dziennie, mały plik ze średnimi cenami wszystkich krajów ze swojej strony, która działa na GitHubie. Wybrany kraj nie jest wysyłany. GitHub widzi twój adres IP i wersję Caruspex.

Aktualizacji szukają tylko wydania opublikowane na GitHubie; kopia zbudowana samodzielnie nigdy tego nie robi. Gdy Caruspex szuka aktualizacji lub ją pobiera, GitHub widzi, jak przy każdym pobieraniu, adres IP komputera i wersję Caruspex; sam Caruspex nie wysyła ani nie zapisuje nic więcej, a nikt inny, także projekt, tego nie widzi. Obowiązuje przy tym oświadczenie o prywatności GitHuba. Aktualizacje są pobierane tylko z wydań repozytorium Caruspex. Przyciski takie jak **Zgłoś na GitHubie** tylko otwierają przeglądarkę; to, co tam opublikujesz, zależy od ciebie. Zainstalowany z F-Droida Caruspex nie pyta i nigdy nie szuka aktualizacji: dostarcza je F-Droid.

## iPhone i iPad

Caruspex prosi o Bluetooth, aby połączyć się z adapterem Bluetooth LE, i o sieć lokalną, aby połączyć się z adapterem Wi-Fi. Nigdy nie prosi o lokalizację. Od wersji 0.42 wersja z TestFlight pyta raz, czy może szukać nowych wersji w GitHubie, jak opisano wyżej. Poza tym aplikacja łączy się z internetem tylko wtedy, gdy wysyłasz zgłoszenie problemu albo plik z pełnego sprawdzenia; nowe wersje przychodzą przez Apple. Jeśli zainstalujesz wersję testową przez TestFlight, Apple przekazuje projektowi raporty o awariach, dane o użyciu i wysłane przez ciebie opinie. Obowiązuje wtedy polityka prywatności Apple.

## Android

Do Androida 11 system pozwala aplikacji znaleźć adaptery Bluetooth LE tylko z uprawnieniem do lokalizacji. Caruspex prosi o nie wyłącznie z tego powodu i nigdy nie odczytuje twojej lokalizacji. Od Androida 12 prosi zamiast tego o uprawnienie Bluetooth, oznaczone jako nigdy nieużywane do lokalizacji. Jeśli adapter z klasycznym Bluetooth odrzuca połączenie, Caruspex sprawdza, czy zainstalowana jest aplikacja Torque, bo może ona zajmować adapter. Służy to tylko do wyświetlenia wskazówki na ekranie.

## Raporty o problemach tylko na życzenie

Jeśli coś nie działa lub Caruspex się zawiesi, **Zgłoś problem** tworzy raport na twoim komputerze: wersja, system, język, otwarta strona, błąd, rodzaj adaptera i czy jest połączony, ile sterowników i kodów znaleziono, protokół, marka, model i rocznik auta oraz ostatnie zapytania do auta z odpowiedziami. Jest w nim też, z czasem, które strony zostały otwarte, które przyciski naciśnięte i co program właśnie robił, ale nigdy to, co zostało wpisane. Wycinane są ostatnie siedem znaków VIN, numery seryjne, numer immobilizera, adresy, nazwa adaptera, twoje notatki z garażu i folder domowy. **Co zostanie wysłane?** pokazuje dokładnie ten tekst. Możesz go skopiować, zapisać albo zgłosić na GitHubie, gdzie jest publiczny. Na Androidzie, iPhonie i Macu jest w nim też informacja, czy Caruspex może używać Bluetooth. W przypadku urządzenia Bluetooth LE są w nim też techniczne numery jego usług, bez nazwy i adresu. Możesz go też wysłać e-mailem; projekt widzi wtedy twój adres e-mail. Na GitHubie widać przy nim nazwę twojego konta.

**Sprawdź całe auto** odczytuje wszystko jeden raz i zapisuje każde zapytanie do adaptera i auta z odpowiedzią i czasem, także gdy dziennik jest wyłączony. Caruspex robi z tego jeden plik: ten dziennik i raport jak wyżej, z kodami usterek. Usuwane są te same dane. Okno pokazuje, co jest w środku, a plik nigdzie nie trafia, chyba że naciśniesz **Wyślij plik** albo zapiszesz go i samodzielnie przekażesz dalej. Nieoczyszczony dziennik jest usuwany, gdy tylko plik jest gotowy, a plik po zamknięciu okna. Na twoim urządzeniu zostaje tylko to, co zapisano.

**Wyślij anonimowo** i **Wyślij plik** wysyłają raport lub plik na serwer projektu, i to tylko wtedy, gdy je naciśniesz. Serwer prowadzi twórca Caruspex (SenseiIssei, dev@senseiissei.dev), a stoi on w firmie IONOS SE w Niemczech. Raporty i pliki leżą tam najwyżej 30 dni, a potem są usuwane. Aby naprawić błąd, kopia może trafić na komputer projektu; ona też jest usuwana najpóźniej po 180 dniach. Przesyłanie jest szyfrowane. Serwer widzi przy tym twój adres IP, trzyma go przez kilka minut w pamięci jako ochronę przed zalewem zapytań i nigdzie go nie zapisuje. Jeśli wysyłanie akurat się nie udaje, raport czeka na twoim urządzeniu najwyżej 30 dni i wychodzi, gdy tylko się da; do tego czasu możesz go usunąć w ustawieniach, w sekcji **Moje zgłoszenia**. Plik nie czeka. Twój adres e-mail jest w raporcie tylko wtedy, gdy sam go wpiszesz, bo chcesz odpowiedzi; raport nie jest już wtedy anonimowy.

Po naprawie Caruspex pyta, co to było. Odpowiedź zostaje na twoim urządzeniu. Gdy naciśniesz **Udostępnij**, okno pokazuje tekst, zanim cokolwiek wyjdzie: kod usterki, rodzaj auta, część i własne zdanie. Możesz go wysłać anonimowo na podany wyżej serwer albo otworzyć GitHub w przeglądarce lub e-mail; nic nie wysyła się samo.

## Administrator i twoje prawa

Administratorem danych, które trafiają do projektu, jest:

Jakob Hollwedel<br>
c/o Impressumservice Dein-Impressum<br>
Stettiner Str. 41<br>
35410 Hungen, Deutschland<br>
dev@senseiissei.dev

Caruspex to hobbystyczny projekt osoby prywatnej, a nie firma.

**Podstawa prawna:** Raporty i pliki przetwarzam za twoją zgodą (art. 6 ust. 1 lit. a RODO), którą wyrażasz, naciskając przycisk. To, że serwer krótko trzyma adres IP w pamięci, opiera się na prawnie uzasadnionym interesie, jakim jest ochrona go przed zalewem zapytań (art. 6 ust. 1 lit. f RODO). Nie musisz niczego wysyłać, Caruspex działa także bez tego.

**Twoje prawa:** Możesz zażądać dostępu do swoich danych, ich sprostowania, usunięcia lub ograniczenia przetwarzania, otrzymać je w powszechnie używanym formacie i sprzeciwić się przetwarzaniu. Zgodę możesz w każdej chwili wycofać na przyszłość. W tym celu napisz na adres podany wyżej i podaj numer swojego raportu. Bez numeru anonimowego raportu nie da się nikomu przypisać.

**Skarga:** Możesz złożyć skargę do organu nadzorczego ds. ochrony danych, na przykład właściwego dla twojego miejsca zamieszkania.

## Programy AI (serwer MCP)

Od wersji 0.33 narzędzie wiersza poleceń `caruspex_cli` może działać jako serwer MCP dla programów AI, takich jak Claude Desktop. Działa tylko wtedy, gdy samodzielnie je tam wpiszesz. Caruspex nadal niczego nie wysyła do internetu, ale przekazuje swoje odpowiedzi programowi AI, a większość takich programów przesyła je dalej do dostawcy AI.

Te odpowiedzi zawierają kody usterek, wartości bieżące, markę, model i rocznik auta, numery części oraz skrócony VIN. Pełny VIN i numery seryjne są w nich tylko wtedy, gdy uruchomisz serwer z `--full-ids`. Garaż nigdy nie jest odczytywany. Co dostawca AI robi z odpowiedziami, opisuje jego własna polityka prywatności.

Aplikacja może użyczyć temu serwerowi swojego połączenia, ale tylko wtedy, gdy włączysz w ustawieniach **AI czyta**, i tylko do zamknięcia Caruspex. Te same odpowiedzi trafiają wtedy do AI, zawsze ze skróconym numerem VIN, także z `--full-ids`. Znak na pasku tytułu pokazuje, że to jest włączone i co jest właśnie odczytywane. Ostatnie 20 zapytań jest tylko w pamięci operacyjnej.

## Udostępnianie nagrań bez danych osobowych

Nagrania z prawdziwych aut pomagają ulepszać Caruspex dla większej liczby aut. **Udostępnij nagranie** przygotowuje kopię i dokładnie pokazuje, co zostaje, a co znika:

- **Usuwane**: ostatnie cyfry numeru VIN (wszędzie w pliku), nazwa portu i adres Bluetooth lub sieciowy adaptera, godzina, numery seryjne i kody warsztatów, numery immobilizera i adaptera.
- **Nigdy w nagraniu**: twoja lokalizacja i dane użytkownika.
- **Zostaje**: zapytania i odpowiedzi, typ adaptera, protokół i data. Jeśli producent trzyma numer seryjny we własnym miejscu, może on nadal być w odpowiedzi.

Plik zostaje na twoim komputerze, dopóki sam go nie zapiszesz i nie dołączysz do zgłoszenia na GitHubie. Nic nie jest wysyłane automatycznie.

## Program testów

[Formularz raportu z testu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) pyta o auto, rok, silnik i adapter. Prosi tylko o skrócony VIN; nigdy nie publikuj pełnego numeru VIN, numeru rejestracyjnego ani swojego nazwiska.

## Caruspex Web

Caruspex Web działa w całości w przeglądarce. Strona wczytuje tylko własne pliki z GitHub Pages; jak przy każdej stronie internetowej, GitHub widzi adres IP. Adapter rozmawia tylko z otwartą kartą, kody błędów nie są nigdzie wysyłane, a po wizycie nic nie zostaje zapisane: bez konta, bez plików cookie, bez liczenia. Polityka bezpieczeństwa strony blokuje połączenia z każdym innym adresem. Kody błędów są kasowane dopiero po potwierdzeniu.

<!-- en: 018936df -->
# Usterki i co robić

## Pamięć usterek

Strona **Pamięć usterek** odczytuje to, co zapisały sterowniki, i wyjaśnia to prostymi słowami.

<img src="../screenshot-faults.png" alt="Pamięć usterek z wyjaśnieniami" width="800">

Przy każdym kodzie widzisz:

- czy jest **zapisany**, **oczekujący** czy **trwały** i który sterownik go zgłosił,
- jak pilna jest sprawa, tak samo na każdej stronie. Najpilniejsza usterka jest na górze i od razu otwarta,
- częste przyczyny, co możesz sprawdzić samodzielnie i orientacyjny przedział kosztów,
- gdzie w aucie znajduje się ta część.

| Rodzaj | Znaczenie |
|---|---|
| Oczekujące | Zauważone raz, jeszcze niepotwierdzone. Kontrolka jeszcze się nie świeci. |
| Zapisany | Potwierdzony. Kontrolka silnika zwykle się świeci. |
| Usterka trwała | Nie da się jej skasować ręcznie. Auto usunie ją, gdy samo stwierdzi, że usterka zniknęła. |

Niektóre auta, na przykład Forda, wypisują też każdy kod, którego test po prostu jeszcze się nie odbył. To nie są usterki, więc Caruspex
je pomija.

Przy hamulcach, układzie kierowniczym, poduszce powietrznej i ABS Caruspex nie obiecuje, że możesz jechać dalej. Kod usterki
nie może tego wiedzieć.

Kody producenta, takie jak P1xxx, oznaczają co innego u każdej marki. Caruspex używa znaczenia dla wykrytej
marki. Gdy znaczenie podaje tylko jedno źródło, informuje o tym.

## Co robić?

Ta strona sortuje wszystko, co znalazł Caruspex, na trzy stopnie:

| Stopień | Znaczenie |
|---|---|
| **Zatrzymaj się** | Nie jedź dalej, wyłącz silnik, wezwij pomoc. |
| **Wkrótce do warsztatu** | Można jechać dalej, ale w najbliższych tygodniach zleć sprawdzenie. |
| **Może poczekać** | Do następnego przeglądu albo minie samo. |

Przy każdym punkcie jest napisane dlaczego, ile to może kosztować i co powiedzieć w warsztacie. Przez gniazdo diagnostyczne nie da się sprawdzić, czy kontrolka
silnika *miga* albo czy świeci czerwona lampka ostrzegawcza, dlatego pytają o to dwa pola.

<img src="../screenshot-todo.png" alt="Co robić, posortowane na trzy stopnie" width="800">

> Kod usterki nazywa objaw, nie zawsze uszkodzoną część. Hamulce, poduszki powietrzne i układ kierowniczy powinny trafić w ręce fachowca.

## Kasowanie usterek

Caruspex pyta przed kasowaniem, a potem ponownie odczytuje pamięć.

- **Kasowanie to nie naprawa.** Usterka, której przyczyna nadal istnieje, wróci.
- Zeruje też **monitory gotowości**. Dopóki auto nie zaliczy kilku przejazdów, badanie emisji spalin może się nie udać.
- Zamrożone dane, które pokazują moment pojawienia się usterki, przepadają. Najpierw zapisz [raport](Reports-and-recordings.md).
- **Skasuj trwale** próbuje kilka razy. Liczbę prób ustawia się w ustawieniach.

Pojedynczy sterownik można skasować tylko wtedy, gdy znalazło go ostatnie skanowanie, zobacz [Sterowniki](Control-units.md).

### Czy naprawa się trzyma?

Po skasowaniu garaż zapamiętuje kody. Po każdym odczycie strona usterek mówi, co się z nimi stało: wróciły, jeszcze
nieprzetestowane albo na razie nie wróciły. Pyta też **Co to było w końcu?** Wybierasz część, a odpowiedź zostaje przy aucie.
Jeśli kod wróci, widzisz, co to było ostatnim razem. Jeśli chcesz, udostępniasz odpowiedź: wychodzą tylko kod, rodzaj auta,
część i twoje zdanie. Gdy opowie o tym dość osób, Caruspex pokaże, czym dany kod zwykle był.

## Ciężarówki

W ciężarówkach i autobusach Caruspex odczytuje usterki aktywne i wcześniejsze przez SAE J1939, razem z powiązanymi z nimi kontrolkami.

## Leksykon

**Leksykon kodów usterek** w trybie profesjonalnym wyjaśnia kody bez auta. Szukaj według kodu lub słowa, na przykład `P0301` albo
"sonda lambda", i filtruj według marki. Kody ogólne są też na
[stronie internetowej](https://senseiissei.github.io/Caruspex/en/dtc/index.html), każdy na osobnej stronie.

## Zapisywanie listy

Listę można zapisać jako CSV, a wszystko razem jako [raport](Reports-and-recordings.md).

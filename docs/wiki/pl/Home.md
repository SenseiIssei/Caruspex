<!-- en: 842b7778 -->
# Caruspex

**Caruspex odczytuje to, co twoje auto ma zapisane, i tłumaczy to prostymi słowami.** To darmowy program diagnostyczny do samochodów,
motocykli i ciężarówek: włóż adapter do gniazda diagnostycznego, połącz się i zobacz usterki, co oznaczają, jak
są pilne i co robić dalej. Działa na Windows, Linux, macOS i Androidzie, mówi w 18 językach i działa
bez konta, bez reklam i bez internetu. Aplikacja na iPhone'a jest w testach.

To wiki opisuje wersję **{{version}}**.

<img src="../screenshot-overview.png" alt="Strona startowa Caruspex z samochodem demo" width="800">

## Dla kogo to jest

- **Właściciele aut**, którzy chcą wiedzieć, co znaczy kontrolka, zanim pojadą do warsztatu.
- **Kupujący używane auto**, którzy chcą zajrzeć za świeżo skasowaną pamięć usterek.
- **Majsterkowicze**, którzy potrzebują wartości na żywo, wszystkich sterowników i bloków pomiarowych starszych aut koncernu Volkswagen.
- **Programiści**, którzy chcą otwartego rdzenia diagnostycznego w Rust, narzędzia w wierszu poleceń albo darmowych danych o autach.

## Od czego zacząć

| Chcę ... | Strona |
|---|---|
| zainstalować program | [Instalacja](Installation.md) |
| wiedzieć, jaki adapter kupić | [Wybór adaptera](Choosing-an-adapter.md) |
| połączyć się z autem pierwszy raz | [Pierwsze połączenie](First-connection.md) |
| rozejrzeć się bez auta | [Samochód demo](Demo-car.md) |
| zrozumieć kod usterki | [Usterki i co robić](Faults-and-what-to-do.md) |
| wiedzieć, czy moje auto jest obsługiwane | [Pojazdy i zakres obsługi](Vehicles-and-coverage.md) |
| naprawić połączenie, które nie działa | [Rozwiązywanie problemów](Troubleshooting.md) |
| użyć go w skrypcie | [Wiersz poleceń](Command-line.md) |
| zbudować go lub zmienić | [Budowanie i testy](Building-and-testing.md) |

## Wszystko w tym wiki

{{map}}

## Przeczytaj to najpierw

- **Do tej pory wypróbowano tylko kilka prawdziwych aut.** Większość Caruspex jest testowana na symulowanych sterownikach. Uczciwa
  lista jest na stronie [Przetestowane auta](Tested-cars.md), a raport z twojego auta bardzo pomaga.
- **Caruspex głównie odczytuje.** Co może zmienić w aucie i czego nigdy nie robi, opisuje strona
  [Bezpieczeństwo i ograniczenia](Safety-and-limits.md).
- **Nigdy nie obsługuj go podczas jazdy.** Ustaw wszystko, gdy auto stoi na parkingu.

## Inne miejsca

- [Pobierz najnowsze wydanie](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [Strona z dokumentacją](https://senseiissei.github.io/Caruspex/en/index.html) w 18 językach
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html), prototyp dla Chrome i Edge, który nie wymaga instalacji
- [Baza kodów usterek](https://senseiissei.github.io/Caruspex/en/dtc/index.html), jedna strona na każdy kod ogólny
- Pytania: [zapytaj w dyskusjach](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) albo napisz na [dev@senseiissei.dev](mailto:dev@senseiissei.dev)

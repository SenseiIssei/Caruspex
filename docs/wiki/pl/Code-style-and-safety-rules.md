<!-- en: e91fa862 -->
# Styl kodu i zasady bezpieczeństwa

## Zasady bezpieczeństwa

Dotyczą wszystkiego, co rozmawia z autem, i nie podlegają dyskusji w pull requeście.

- **Domyślnie odczyt.** Łączenie, skanowanie i odczytywanie nigdy niczego w aucie nie zmieniają.
- **To, co każe autu coś zrobić, najpierw pyta**, prostymi słowami, i nigdy nie uruchamia się samo.
- **Najpierw porozmawiaj ze mną** o kodowaniu i zapisywaniu wartości adaptacji. Bez tego żadnych pull requestów na ten temat.
- **Nigdy** flashowania, zapisu do pamięci ani kodowania hamulców lub układu kierowniczego.
- **Nigdy** niczego związanego z immobilizerem, kluczykami, przebiegiem, danymi poduszek powietrznych i danymi o wypadkach,
  tachografami ani wyłączaniem kontroli emisji, także ukrytego ani do testów.
- **Nigdy** obchodzenia chronionego dostępu ani zbierania lub odgadywania kodów dostępu.
- **Zachowaj czasy.** Przerwy, których potrzebują prawdziwe sterowniki, zostają.
- **Prywatne dane zostają prywatne.** Żaden VIN, miejsce ani nazwisko nie opuszcza urządzenia bez działania użytkownika.

## Zasady domu

- Małe pull requesty: jedna poprawka albo jedna funkcja.
- Komentarze wyjaśniają *dlaczego*, a nie co robi następna linia.
- Proste słowa w interfejsie. Mówią do właściciela auta, nie do inżyniera.
- Mów uczciwie, co przetestowano, a czego nie.
- Bez długich myślników (U+2014 i U+2013) w kodzie, komentarzach i tekstach.
- Bez kodu z projektów GPL ani bez jasnej licencji.
- Nowa zależność potrzebuje liberalnej licencji. Potem uruchom `python tools/gen_notices.py`.

## Rust i TypeScript

- `cargo fmt` i żadnych ostrzeżeń z `clippy`.
- Błędy to `Result<T, String>` z komunikatem, który użytkownik może przeczytać.
- `unsafe` tylko tam, gdzie wymaga tego system operacyjny, w modułach, które już to mają.
- Parser nigdy nie może wywołać paniki, cokolwiek odpowie auto.
- Akcje w workflow są przypięte do commita, z wersją w komentarzu.

Więcej w [CONTRIBUTING.md](../../CONTRIBUTING.md#house-rules) i [crates/README.md](../../crates/README.md).

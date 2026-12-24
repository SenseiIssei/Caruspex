<!-- en: 7be16d1a -->
# Proces wydawania

Wydania robię tylko ja, opiekun projektu. Ta strona pokazuje jak, żebyś wiedział, skąd pochodzą pakiety.

1. `bash tools/release.sh <version>` przygotowuje gałąź: wersję, listę zmian po niemiecku i angielsku, wszystkie kontrole, pakiety,
   szybki test działania i nowe zrzuty ekranu. Niczego nie publikuje.
2. Gałąź staje się pull requestem jak każdy inny.
3. Po scaleniu wypycham tag `v<version>`. Tylko tag uruchamia wydanie.
4. CI buduje pakiety w Windows, Linux i macOS, instaluje każdy z nich i uruchamia.
5. Zadanie wydające czeka na audyt zależności i sanitizery. Sprawdza wersję, podpisuje pakiety aktualizacji
   i publikuje wszystko z sumami kontrolnymi, dowodem pochodzenia budowy i listami składników.
6. Aplikacja na Androida jest podpisywana w osobnym zadaniu. Aplikacja na iPhone'a trafia do TestFlight.

Pull requesty i forki nigdy nie widzą klucza do podpisywania.

## Co z tego mają użytkownicy

- Aktualizator przyjmuje tylko pakiety podpisane jednym z dwóch kluczy wbudowanych w aplikację.
- Każdy może sprawdzić plik, zobacz [Aktualizacje i sprawdzanie pobranych plików](Updates-and-verifying-downloads.md).

Listy zmian wszystkich wersji są w [changelog](../../changelog), lista kontrolna w
[docs/cra/release-checklist.md](../cra/release-checklist.md).

<!-- en: b0cf326a -->
# Aktualizacje i sprawdzanie pobranych plików

## Aktualizacje w aplikacji

Caruspex pyta **raz**, czy może sprawdzać aktualizacje. Dopiero po "tak" pyta GitHuba o najnowszą wersję, przy
uruchomieniu i co sześć godzin podczas działania. Nic o tobie ani twoim aucie nie jest przy tym wysyłane. Zdanie możesz zmienić w każdej
chwili w [ustawieniach](Settings.md#window-and-language).

Nowa wersja zapala przycisk na pasku tytułu i nigdy ci nie przerywa.

| Pakiet | Jak się aktualizuje |
|---|---|
| Windows, AppImage, macOS | jednym kliknięciem w aplikacji albo samodzielnie, jeśli to włączysz |
| .deb | aplikacja pokazuje, że jest nowsza wersja, i otwiera stronę wydań |
| Android | aplikacja pokazuje, że jest nowa wersja, a przeglądarka pobiera plik APK; otwórz go, aby zainstalować |
| wersja testowa na iPhone'a | aplikacja pokazuje to i otwiera TestFlight |

Aktualizacja jest instalowana tylko wtedy, gdy jej podpis pasuje do jednego z **dwóch kluczy publicznych wbudowanych w aplikację**: klucza wydań albo
klucza zapasowego, który jest trzymany offline na wypadek utraty pierwszego. Kopia, którą zbudujesz sam, nigdy nie szuka aktualizacji.

Poprawki dostaje tylko najnowsze wydanie. Nie ma osobnych poprawek dla starszych wersji.

## Ręczne sprawdzanie pobranego pliku

Każde wydanie ma obok pakietów te pliki:

| Plik | Co to jest |
|---|---|
| `SHA256SUMS` | suma kontrolna każdego pliku |
| `Caruspex-<version>-provenance.sigstore.json` | podpisany przez GitHub zapis, jak zbudowano pliki; APK ma osobny z `-provenance-android` |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | lista składników oprogramowania: każda biblioteka z wersją |
| `*.sig` | podpisy, które sprawdza aktualizator |

### Suma kontrolna

W Linuksie, z plikami w jednym folderze:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

W Windows i macOS porównaj wynik z linią w `SHA256SUMS`:

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### Gdzie zbudowano plik

Przez [GitHub CLI](https://cli.github.com/) możesz sprawdzić, że plik zbudował workflow wydań tego
repozytorium:

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Certyfikat Androida

Każda wersja aplikacji jest podpisana tym samym kluczem. `apksigner verify --print-certs <file>.apk` musi pokazać ten SHA-256
certyfikatu:

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

Jak sprawdzić podpis aktualizacji przez `minisign` i jak weryfikować offline, opisuje
[SECURITY.md](../../SECURITY.md#checking-a-download).

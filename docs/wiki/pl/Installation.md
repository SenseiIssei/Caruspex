<!-- en: 93ca5945 -->
# Instalacja

Każda wersja jest na [stronie wydań](https://github.com/SenseiIssei/Caruspex/releases/latest). Poniższe linki zawsze
pobierają najnowszą. Pobieraj Caruspex tylko stamtąd: kopie z innych miejsc mogły zostać zmienione.

| System | Plik | Uwagi |
|---|---|---|
| Windows 10 i 11 | [Instalator](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | nie wymaga uprawnień administratora |
| macOS 13 i nowszy, Apple Silicon | [Obraz dysku](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | brak wersji dla Intela |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | działa na prawie każdej dystrybucji |
| Debian, Ubuntu | [Pakiet .deb](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 8 i nowszy | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64-bitowy ARM, czyli prawie każdy telefon |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | w testach przez TestFlight, nie ma go w App Store |

Pakiety dla Windows i macOS **nie są podpisane płatnym certyfikatem**, więc system pyta raz przed pierwszym
uruchomieniem. Jak się upewnić, że plik jest prawdziwy, opisuje strona
[Aktualizacje i sprawdzanie pobranych plików](Updates-and-verifying-downloads.md).

Wszystkie paczki pochodzą z GitHuba, który nie zawsze jest dostępny z Chin kontynentalnych. Jeśli pobieranie się urwie, spróbuj ponownie
później albo przez inną sieć. Nigdzie indziej nie ma oficjalnej kopii. Jeśli dostałeś plik od kogoś innego, sprawdź go, zanim go otworzysz.

## Windows

1. Uruchom instalator. Może on też dodać narzędzie wiersza poleceń `caruspex_cli` do ścieżki wyszukiwania, a środowisko
   WebView2 od Microsoftu instaluje tylko wtedy, gdy go brakuje.
2. Jeśli SmartScreen pisze, że aplikacja jest nieznana, kliknij **Więcej informacji**, a potem **Uruchom mimo to**.

Na stronie wydań jest też przenośne archiwum zip: rozpakuj je i uruchom `caruspex.exe`.

Adaptery USB potrzebują sterownika do układu w środku. Windows zwykle znajduje go sam. Jeśli nie pojawia się żaden port COM, zobacz
[Rozwiązywanie problemów](Troubleshooting.md#no-port-appears).

## macOS

1. Otwórz obraz dysku i przeciągnij Caruspex do folderu **Aplikacje**.
2. Pierwsze uruchomienie zostanie zablokowane. Otwórz **Ustawienia systemowe**, **Prywatność i ochrona** i na dole kliknij
   **Otwórz mimo to**. Wystarczy to zrobić raz.

## Linux

Plikowi AppImage trzeba nadać prawo wykonywania, potem się uruchamia i później sam się aktualizuje:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

Pakiet .deb instaluje się przez `apt`:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Adaptery szeregowe należą do grupy `dialout`. Dodaj się do niej raz, potem wyloguj się i zaloguj ponownie:

```bash
sudo usermod -aG dialout $USER
```

## Android

Otwórz plik APK i pozwól przeglądarce jednorazowo instalować nieznane aplikacje. Android pyta o to, bo aplikacja nie pochodzi ze
Sklepu Play. Co działa na telefonie, a co nie, opisuje strona [Telefony i tablety](Phones-and-tablets.md).

## iPhone i iPad

Aplikacja istnieje i jest testowana przez [TestFlight](https://testflight.apple.com/join/R3R5avF2) od Apple. **Nie ma jej jeszcze w App Store**.
Co umie, a czego nie, opisuje strona [Telefony i tablety](Phones-and-tablets.md#iphone-and-ipad).

## Tylko narzędzie wiersza poleceń

`caruspex_cli` jest w instalatorze dla Windows, a także jako osobne archiwum dla Windows, Linux i macOS na stronie
wydań. Zobacz [Wiersz poleceń](Command-line.md).

## Usuwanie Caruspex

1. Jeśli chcesz usunąć też swoje dane, najpierw naciśnij **Usuń wszystkie dane** w [ustawieniach](Settings.md).
2. Windows: **Ustawienia**, **Aplikacje**. macOS: przeciągnij Caruspex z folderu **Aplikacje** do kosza. Linux: usuń plik AppImage albo uruchom
   `sudo apt remove caruspex`. Telefon: odinstaluj aplikację, co usuwa też jej dane.

Raporty i nagrania, zapisane przez ciebie zostają tam, gdzie zostały zapisane.

## Ile potrzebuje podczas działania

W spoczynku wszystkie procesy razem zajmują około 220 do 330 MB pamięci, z czego większość to widok WWW systemu, który rysuje
interfejs. Sam program zajmuje mniej niż 10 MB, a procesor praktycznie nic nie robi. Jak to zmierzono, opisuje
[docs/performance.md](../performance.md).

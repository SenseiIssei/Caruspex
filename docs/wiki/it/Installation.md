<!-- en: 93ca5945 -->
# Installazione

Tutte le versioni sono nella [pagina delle release](https://github.com/SenseiIssei/Caruspex/releases/latest). I link qui sotto
scaricano sempre la più recente. Scarica Caruspex solo da lì: le copie prese altrove potrebbero essere state modificate.

| Sistema | File | Note |
|---|---|---|
| Windows 10 e 11 | [Installer](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | non servono diritti di amministratore |
| macOS 13 e successivi, Apple Silicon | [Immagine disco](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | nessuna versione Intel |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | gira su quasi tutte le distribuzioni |
| Debian, Ubuntu | [Pacchetto .deb](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 8 e successivi | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | ARM a 64 bit, cioè quasi tutti i telefoni |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | in test tramite TestFlight, non nell'App Store |

I pacchetti per Windows e macOS **non sono firmati con un certificato a pagamento**, quindi il sistema chiede conferma una
volta prima del primo avvio. Come assicurarti che un file sia quello vero è spiegato in
[Aggiornamenti e verifica dei download](Updates-and-verifying-downloads.md).

Tutti i pacchetti arrivano da GitHub, che non sempre è raggiungibile dalla Cina continentale. Se il download si interrompe, riprova
più tardi o con un'altra rete. Non esiste nessuna copia ufficiale altrove. Se hai ricevuto un file da qualcun altro, controllalo prima di aprirlo.

## Windows

1. Esegui l'installer. Può anche mettere lo strumento da riga di comando `caruspex_cli` nel percorso di ricerca, e installa
   il runtime WebView2 di Microsoft solo se manca.
2. Se SmartScreen dice che l'app è sconosciuta, clicca su **Ulteriori informazioni**, poi su **Esegui comunque**.

Nella pagina delle release c'è anche uno zip portatile: estrailo e avvia `caruspex.exe`.

Gli adattatori USB richiedono un driver per il chip che contengono. Di solito Windows lo trova da solo. Se non compare nessuna
porta COM, vedi [Risoluzione dei problemi](Troubleshooting.md#no-port-appears).

## macOS

1. Apri l'immagine disco e trascina Caruspex in **Applicazioni**.
2. Il primo avvio viene rifiutato. Apri **Impostazioni di Sistema**, **Privacy e sicurezza**, e in fondo clicca su
   **Apri comunque**. Serve una volta sola.

## Linux

L'AppImage va resa eseguibile, poi si avvia e in seguito si aggiorna da sola:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

Il pacchetto .deb si installa con `apt`:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Gli adattatori seriali appartengono al gruppo `dialout`. Aggiungiti una volta, poi esci dalla sessione e rientra:

```bash
sudo usermod -aG dialout $USER
```

## Android

Apri l'APK e consenti una volta al browser di installare app sconosciute. Android lo chiede perché l'app non viene dal
Play Store. Cosa funziona su un telefono e cosa no è spiegato in [Telefoni e tablet](Phones-and-tablets.md).

## iPhone e iPad

L'app esiste ed è in test tramite [TestFlight](https://testflight.apple.com/join/R3R5avF2) di Apple. **Non è ancora nell'App Store**.
Cosa può e non può fare è spiegato in [Telefoni e tablet](Phones-and-tablets.md#iphone-and-ipad).

## Solo lo strumento da riga di comando

`caruspex_cli` arriva con l'installer di Windows e anche come archivio a sé per Windows, Linux e macOS nella pagina delle
release. Vedi [Riga di comando](Command-line.md).

## Rimuovere Caruspex

1. Se vuoi eliminare anche i tuoi dati, premi prima **Elimina tutti i dati** nelle [impostazioni](Settings.md).
2. Windows: **Impostazioni**, **App**. macOS: trascina Caruspex fuori da **Applicazioni**. Linux: cancella l'AppImage oppure
   esegui `sudo apt remove caruspex`. Telefono: disinstalla l'app, così si cancellano anche i suoi dati.

I rapporti e le registrazioni che hai salvato tu restano dove li hai salvati.

## Cosa richiede mentre è in funzione

A riposo, tutti i processi insieme occupano circa da 220 a 330 MB di memoria, in gran parte la web view del sistema che
disegna l'interfaccia. Il programma in sé occupa meno di 10 MB, e il processore è praticamente fermo. Come viene misurato è
spiegato in [docs/performance.md](../performance.md).

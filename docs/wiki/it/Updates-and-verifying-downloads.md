<!-- en: b0cf326a -->
# Aggiornamenti e verifica dei download

## Aggiornamenti nell'app

Caruspex chiede **una volta** se può cercare aggiornamenti. Solo dopo un sì chiede a GitHub la versione più recente, all'avvio
e ogni sei ore mentre è in funzione. Con la richiesta non viene inviato nulla su di te o sulla tua auto. Puoi cambiare idea in
qualsiasi momento nelle [impostazioni](Settings.md#window-and-language).

Una nuova versione fa illuminare un pulsante nella barra del titolo e non ti interrompe mai.

| Pacchetto | Come si aggiorna |
|---|---|
| Windows, AppImage, macOS | un clic nell'app, oppure da solo se attivi questa opzione |
| .deb | l'app segnala che esiste una versione più recente e apre la pagina delle release |
| Android | l'app segnala che c'è una nuova versione e il browser scarica l'APK; aprilo per installarla |
| versione di prova per iPhone | l'app lo segnala e apre TestFlight |

Un aggiornamento viene installato solo se la sua firma corrisponde a una delle **due chiavi pubbliche incorporate nell'app**:
la chiave di rilascio, oppure una chiave di riserva conservata offline nel caso la prima vada persa. Una copia compilata da te
non cerca mai aggiornamenti.

Solo l'ultima versione riceve correzioni. Non ci sono correzioni separate per le versioni precedenti.

## Verificare un download a mano

Ogni release porta questi file accanto ai pacchetti:

| File | Cos'è |
|---|---|
| `SHA256SUMS` | il checksum di ogni file |
| `Caruspex-<version>-provenance.sigstore.json` | il documento firmato da GitHub su come sono stati compilati i file; l'APK ne ha uno proprio con `-provenance-android` |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | la distinta dei componenti software: ogni libreria con la sua versione |
| `*.sig` | le firme che l'aggiornamento automatico controlla |

### Il checksum

Su Linux, con i file in un'unica cartella:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Su Windows e macOS, confronta il risultato con la riga in `SHA256SUMS`:

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### Dove è stato compilato il file

Con la [GitHub CLI](https://cli.github.com/) puoi verificare che un file sia stato compilato dal workflow di rilascio di
questo repository:

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Il certificato Android

Ogni versione dell'app è firmata con la stessa chiave. `apksigner verify --print-certs <file>.apk` deve mostrare questo
SHA-256 del certificato:

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

Come verificare la firma di un aggiornamento con `minisign` e come fare il controllo offline è spiegato in
[SECURITY.md](../../SECURITY.md#checking-a-download).

<!-- en: cfdd6d38 -->
# Riga di comando

`caruspex_cli` fa senza finestra quello che l'app fa con una finestra: per script, server e chi ama il terminale. Arriva con
l'installer di Windows e come archivio a sé per Windows, Linux e macOS.

## Primi esempi

```bash
# Senza auto
caruspex_cli read --demo

# Trova la porta, poi leggi errori e prontezza
caruspex_cli ports
caruspex_cli read --port COM5

# Un adattatore Wi-Fi, e una BMW con cavo di rete
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Un rapporto in PDF, in tedesco
caruspex_cli report --port COM5 --lang de report.pdf
```

Su Linux una porta si chiama `/dev/ttyUSB0`, su macOS `/dev/cu.usbserial-...`.

## Altri esempi

```bash
# Valori in tempo reale in CSV: regime, velocità e liquido di raffreddamento, due volte al secondo per un minuto
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Per altri programmi
caruspex_cli read --port COM5 --json

# Prova un cavo KKL senza auto, poi scansiona una Volkswagen meno recente
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Valori del costruttore per un modello
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Registra una sessione e riproducila più tardi
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Trasforma una registrazione in un'auto per la demo
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# Una segnalazione di un problema, o il testo di una issue che la contiene
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# Un camion
caruspex_cli j1939 --port COM5
```

## Tutti i comandi e le opzioni

Questo è l'output di `caruspex_cli help`:

```text
{{cli-usage}}
```

## Da sapere

- `clear` e `j1939 --clear` cancellano la memoria errori solo dopo che hai risposto `y`. `--yes` salta la domanda, per gli script. Leggi
  prima [cosa fa la cancellazione](Faults-and-what-to-do.md#clearing-faults). Tutti gli altri comandi leggono soltanto; con
  `mcp` la cancellazione va prima consentita.
- `caruspex_cli mcp` è pensato per i [programmi di IA](AI-programs.md). In un terminale resta solo in attesa.
- `ecus --json` restituisce `null` con un motivo per `status` e `misfires` quando non è stato possibile leggerli.
- `-v` nasconde il VIN, i numeri di serie e gli indirizzi, così puoi pubblicare le sue righe. Con `--include-vin` mostra tutto.
- `log` non sovrascrive mai un file esistente.
- Con `--json` o CSV sull'output standard, le righe di `-v` vanno sull'output degli errori.
- `--did` richiede `--ids`, e `--groups` richiede `--address`.

## Codici di uscita

| Codice | Significato |
|---|---|
| 0 | è andato tutto bene |
| 1 | comando o opzione sbagliati, oppure il file per `log` esiste già |
| 2 | impossibile aprire la porta o il collegamento |
| 3 | l'adattatore o la centralina non risponde, o una scansione non ha potuto interrogare tutte le centraline |
| 4 | l'auto non ha risposto a questa richiesta |
| 5 | `log` è terminato perché il collegamento è caduto, oppure non è stato possibile scrivere il rapporto |

## Opzioni dell'app

Anche l'app ha delle opzioni. `caruspex --help` le elenca.

| Opzione | Cosa fa |
|---|---|
| `--demo` | si collega all'auto demo |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | si collega all'avvio |
| `--replay <file.jsonl>` | riproduce una registrazione |
| `--report <file>` | scrive un rapporto dopo il collegamento, poi si chiude |
| `--page <name>` | apre questa pagina, per esempio `faults` o `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | solo per questo avvio |
| `--shot <file.png>`, `--size <WxH>` | salva un'immagine della finestra, poi si chiude |

<!-- en: cf380211 -->
# Auto demo

L'auto demo è incorporata in Caruspex. È un adattatore simulato con dietro un'auto simulata, così ogni pagina si può provare
senza auto, senza adattatore e senza internet.

## Avviarla

- Nell'app: **Connetti**, poi **Auto demo**.
- Da un terminale: `caruspex --demo`, oppure con lo strumento da riga di comando `caruspex_cli read --demo`.

## Cosa simula

- Un'auto a benzina moderna su CAN che si avvia, si scalda al minimo e poi ripete un giro: accelera, viaggia, frena, si ferma.
- Una centralina motore e una del cambio con errori memorizzati e in sospeso, freeze frame, prontezza e test dei componenti.
- ABS, airbag, quadro strumenti e climatizzatore, che rispondono solo via UDS, come in un'auto vera.
- La cancellazione: gli errori spariscono e i monitor di prontezza ripartono da zero, proprio come nella realtà.
- Un camion con cinque centraline su SAE J1939.
- Per le pagine KKL e BMW ci sono auto simulate nell'elenco delle porte: una Audi A2, una BMW E46 e una BMW E60.

L'auto è inventata. I suoi errori e valori non dicono nulla su nessun modello reale.

## Per sviluppatori

| Variabile | Cosa fa |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` o `obdlink-ex` | l'adattatore demo risponde come un OBDLink con le sue reti aggiuntive |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | stacca il cavo dopo quel tempo, per vedere com'è un collegamento perso |

Allo stesso modo si può riprodurre una sessione vera, vedi [registrazioni](Reports-and-recordings.md#recordings).

## L'orologio dell'auto demo

Avviata con `--demo-clock`, l'app esegue l'auto demo o una registrazione su un orologio che puoi controllare. Senza
l'opzione l'app funziona come prima. Un'istanza avviata così non offre adattatori reali né connessioni di rete.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

Il veicolo o la registrazione si sceglie con `--demo-vehicle`, `--demo`, `--demo-pack` o `--replay`, oppure in un file
di configurazione di avvio indicato con `--demo-config`. Solo quello viene proposto nella pagina **Connetti**. Resta in
memoria quando ti disconnetti, quindi una nuova connessione continua la stessa esecuzione al tempo attuale.

La barra del titolo mostra il tempo di esecuzione. Apre il pannello di controllo del tempo, che mette in pausa l'orologio
finché è aperto. Il pannello mostra la preimpostazione e le impostazioni del tempo e offre:

- la velocità: un campo numerico, i pulsanti 0.25, 0.5, 1, 2 e 10, e **Il più veloce possibile**;
- **Pausa** e **Riprendi**;
- avanzamento rapido di un numero di secondi o fino a un tempo di esecuzione, che esegue ogni evento lungo il percorso;
- salto di un numero di secondi, che va avanti senza eseguire gli eventi intermedi e altera la simulazione.

| Opzione | Cosa fa |
|---|---|
| `--demo-rate <r>` o `--demo-rate max` | la velocità iniziale, o il più veloce possibile |
| `--demo-preset <name>` | una tra `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` |
| `--demo-sim-latency none\|grouped\|per-item` | come il simulatore assegna i tempi alle sue risposte |
| `--demo-app-processing real\|encoded\|zero` | tempo misurato, fisso o nullo per l'elaborazione nell'app |
| `--demo-idle paced\|skip` | attendere il tempo di inattività, o passare subito all'evento successivo |
| `--demo-start-date <date>` | la data del tempo di esecuzione 0 |
| `--demo-script <file>` | eseguire comandi del banco di prova a tempi di esecuzione dati |
| `--demo-record-costs <file>` | scrivere in un file i tempi di elaborazione misurati, con elaborazione reale |
| `--demo-log-scheduling` | scrivere il registro di pianificazione del simulatore |
| `--demo-debug-clock-events` | solo per il debug dell'orologio dell'app: invia ogni evento dell'orologio. Molto prolisso e genera molti dati; disattivato per impostazione predefinita |
| `--replay-pacing realtime\|fast` | la riproduzione iniziale di una registrazione |

Lo strumento da riga di comando esegue gli stessi script del banco di prova con `caruspex_cli log --demo-clock --demo-script <file>` e registra i costi con `--demo-record-costs <file>`. Non ha una finestra e rifiuta i comandi di script che controllano il pannello di controllo del tempo. Se un comando dello script non riesce, lo strumento da riga di comando si interrompe con un errore.

Normalmente l'app non invia eventi `demo_clock`. L'interfaccia legge lo stato attuale dell'orologio cinque volte al
secondo. Usa `--demo-debug-clock-events`, oppure `"debug_clock_events": true` nel file di configurazione iniziale
di `--demo-config`, solo per capire perché l'orologio non funziona correttamente. Questa modalità di debug è molto
prolissa e genera molti dati. È disattivata per impostazione predefinita. Lo strumento da riga di comando accetta
lo stesso campo di configurazione, ma non scrive eventi dell'orologio.

Durante la riproduzione di una registrazione lo stesso pannello mostra il numero del passaggio. La riproduzione in tempo
reale va a velocità 1, quella veloce il più veloce possibile, e si può scegliere qualsiasi altra velocità. La
registrazione non imposta l'orologio: le sue risposte sono pianificate sul tempo di esecuzione, e quando un passaggio
finisce inizia il successivo.

## Pacchetti veicolo

Al posto dell'auto integrata, la demo può caricare un pacchetto veicolo. È un file JSON che descrive un'auto: protocollo,
centraline, valori, VIN ed errori. È pensato per chi prova Caruspex o sviluppa a partire da esso.

Nella pagina **Connetti** scegli l'auto dimostrativa, poi il pacchetto nell'elenco sottostante. Il campo **Seme** accetta un numero o `random`.
Lo stesso seme ripete un'esecuzione.

| Pacchetto integrato | Che cos'è |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, senza VIN, livello del carburante solo dalla richiesta propria del costruttore |
| `j1850-vpw` | J1850 VPW con VIN e livello del carburante |
| `iso9141-no-vin` | ISO 9141-2, senza VIN, solo pochi valori |
| `can29-two-units` | CAN a 29 bit, due centraline rispondono alla stessa richiesta |
| `kwp-fast` | KWP2000 con inizializzazione rapida |
| `multi-ecu-legacy` | J1850 VPW, le risposte di due centraline si scontrano |
| `refuel-and-disconnect` | si fa il pieno e il collegamento si interrompe, a un momento fisso |
| `intermittent-faults` | errori e silenzi che arrivano a caso |
| `wrong-fuel-sender` | CAN, un sensore carburante che segna 75 % con un livello reale del 50 %, con sciabordio, e il consumo in 015E |

### Avviare un pacchetto senza la pagina

| Riga di comando | App | Che cosa fa |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | carica un pacchetto integrato o un file |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | imposta il seme |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | ripara piccoli errori nel pacchetto e li elenca |

### Un pacchetto dalla tua registrazione

`caruspex_cli pack-from-recording <recording> -o <pack.json>` trasforma una [registrazione](Reports-and-recordings.md#recordings) in un
pacchetto che risponde come l'auto registrata.

- Il VIN, i numeri di serie, i codici officina e gli indirizzi vengono sostituiti con altri inventati. Con `--include-vin` restano.
- Il riepilogo mostra ogni valore sostituito accanto all'originale. Tienilo per te.
- Un file esistente viene sostituito solo con `--force`. La registrazione non viene mai modificata.

### Scrivere un pacchetto

- I **valori** possono essere fissi, seguire il viaggio integrato, oppure essere una rampa, una curva, dei gradini, una sequenza o rumore. Una `sequence` avanza
  a ogni lettura; con `repeat` su false resta sull'ultimo valore.
- Gli **eventi** arrivano a un momento fisso (`at_s`), dopo un certo numero di richieste (`at_request`) o a caso (`chance_per_request`,
  `rate_per_minute`, limitati da `cooldown_s`, `max_times`, `after_s` e `before_s`). Interrompono il collegamento, zittiscono una
  centralina o ne cambiano gli errori.
- **Collisioni**: `collision` fa arrivare una risposta come `data_error`, `garbled` o `duplicate`.
- **Dopo un'interruzione** causata da un evento, ricollegandosi prosegue la stessa esecuzione. Se ti scolleghi tu o scegli un altro
  pacchetto o un altro seme, ricomincia da capo.
- **Ripetere un'esecuzione**: gli eventi che vanno a tempo possono capitare su un'altra richiesta in un computer più lento.
- **Limiti**: un file è al massimo di 1 MB. I campi sconosciuti, i valori che rimandano l'uno all'altro in cerchio e le catene di più di 16
  valori vengono rifiutati. Ogni errore è indicato con la sua posizione, per esempio `signals.fuel.then[1].clamp`.

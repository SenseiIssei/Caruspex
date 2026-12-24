<!-- en: 78ec6ef8 -->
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

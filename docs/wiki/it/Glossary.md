<!-- en: f85ff12c -->
# Glossario

Anche l'app ha un glossario, sotto **Conoscenza**.

## Errori

| Parola | Significato |
|---|---|
| DTC | *Diagnostic trouble code* (codice di guasto): un codice errore come P0301. La prima lettera è l'area: P gruppo motopropulsore, C telaio, B carrozzeria, U rete. |
| Errore in sospeso | Visto una volta e non ancora confermato. La spia è ancora spenta. |
| Errore permanente | Non si può cancellare a mano. L'auto lo toglie quando il suo test è stato di nuovo superato. |
| MIL | *Malfunction indicator lamp* (spia di malfunzionamento): la spia motore. |
| Freeze frame | I valori nel momento in cui è comparso un errore. |
| Monitor di prontezza | Autotest dei componenti legati alle emissioni. Dopo la cancellazione ripartono e richiedono un po' di guida. |
| Ciclo di guida | Un viaggio in cui l'auto può completare i suoi autotest. |
| Modo 06 | I risultati dei test dei componenti fatti dall'auto stessa, con i limiti. |
| Mancata accensione | La miscela in un cilindro non è bruciata. Una spia motore lampeggiante lo segnala, perché può distruggere il catalizzatore. |

## Valori

| Parola | Significato |
|---|---|
| PID | *Parameter ID* (identificativo del parametro): il numero di un valore in tempo reale, per esempio 0C per il regime del motore. |
| STFT, LTFT | *Fuel trim* (correzione del carburante) a breve e a lungo termine: di quanto il motore corregge la miscela, in percentuale. |
| Lambda | Il rapporto tra aria e carburante. 1 è l'ideale per un motore a benzina. |
| SOC | *State of charge* (stato di carica) di una batteria. |
| SOH | *State of health* (stato di salute): quanto resta della capacità originale della batteria, secondo la stima dell'auto. |

## Auto e rete

| Parola | Significato |
|---|---|
| ECU | *Electronic control unit* (centralina elettronica): uno dei tanti piccoli computer di un'auto. |
| VIN | *Vehicle identification number* (numero di telaio), 17 caratteri. |
| OBD-II, EOBD | Lo standard di diagnosi che ogni auto più recente deve rispettare, e la sua versione europea. |
| CAN | La rete che collega le centraline. |
| CAN FD | Un CAN più veloce con messaggi più lunghi. |
| Linea K | Un solo filo lento per la diagnosi nelle auto meno recenti. |
| Gateway | La centralina tra la presa diagnostica e le altre reti. |
| UDS | *Unified Diagnostic Services* (servizi diagnostici unificati): il linguaggio delle centraline moderne. |
| KWP1281, KWP2000 | Linguaggi di diagnosi più vecchi, soprattutto del gruppo VW. |
| J1939 | Lo standard di rete di camion e autobus. |
| DoIP | Diagnosi tramite cavo di rete. |

## Adattatori

| Parola | Significato |
|---|---|
| ELM327 | Il chip, o una delle sue tante copie, nella maggior parte degli adattatori economici. |
| STN | Il chip degli adattatori OBDLink, che capisce più di un ELM327. |
| Cavo KKL | Un cavo USB con una linea diretta verso la linea K, chiamato anche VAG 409.1. |
| Cavo ENET | Un cavo di rete per BMW e Mini. |
| J2534, PassThru | Uno standard per i driver delle interfacce professionali su Windows. |
| Bluetooth LE | *Low Energy* (basso consumo): il Bluetooth più recente senza abbinamento, e l'unico che un iPhone apre a tutte le app. |

## Officina

| Parola | Significato |
|---|---|
| Impostazione di base | La centralina impara i finecorsa di un componente, per esempio della farfalla. |
| Adattamento | Un valore di correzione memorizzato in una centralina. Questa versione di Caruspex lo legge soltanto. |
| Test delle uscite | La centralina muove i suoi componenti uno dopo l'altro, così puoi sentirli o vederli. |
| Codifica, flash | Modificare la configurazione o il programma di una centralina. Questa versione non può codificare, e Caruspex non fa mai flash. |

<!-- en: beef3d2d -->
# Rapporti e registrazioni

## Rapporto diagnostico

Il rapporto mette su carta veicolo, controllo della salute, errori, prontezza, freeze frame e test dei componenti, per te o
per l'officina.

- Nell'app: dal garage mentre l'auto è collegata, oppure alla fine di un controllo. Su un computer è un PDF, su un telefono
  una pagina HTML che ogni browser può mostrare e stampare.
- Da un terminale: `caruspex_cli report --port COM5 report.pdf`
- Un codice QR può passare una versione breve a un altro telefono. Del VIN mostra solo marca, modello e anno.

Il rapporto contiene il VIN, perché all'officina serve. Guardalo prima di passarlo ad altri.

## Rapporto di prova

**Leggi tutto** nella pagina iniziale termina con **Crea rapporto di prova**. È pensato per il progetto e lascia fuori il VIN
e la targa. Prima vedi il testo e decidi se copiarlo, salvarlo, spedirlo per mail o pubblicarlo.

## Registrazioni

Una registrazione contiene ogni comando e ogni risposta di una sessione. Aiuta a trovare un errore in Caruspex senza avere la
tua auto.

1. Apri il registro in basso e premi **Registra**.
2. Fai quello che vuoi registrare, poi **Ferma la registrazione**.
3. **Condividi registrazione** crea una copia per altri e mostra cosa vi rimane.

| Tolto dalla copia | Resta nella copia |
|---|---|
| le ultime cifre del VIN, porta e indirizzo dell'adattatore, l'orario, numeri di serie e codici officina | richieste e risposte, tipo di adattatore, protocollo, data |

Una registrazione si può riprodurre nella pagina **Connetti** o con `--replay <file>`, nell'app e dalla riga di comando.

## Il registro

Il registro mostra quello che Caruspex e l'auto si dicono. Il VIN, i numeri di serie e gli indirizzi lì sono nascosti, quindi una
schermata non li rivela. **Copia** prende tutto il testo, per esempio per una domanda su GitHub, e lascia fuori anche
il nome dell'adattatore. Del VIN restano al massimo costruttore, modello e anno.

Un file di registro, che puoi attivare nelle [impostazioni](Settings.md), contiene tutto. Non pubblicarlo.

## Valori in CSV

**Valori in tempo reale** salva file CSV, e così fa `caruspex_cli log`. **Confronta i viaggi** legge entrambi.

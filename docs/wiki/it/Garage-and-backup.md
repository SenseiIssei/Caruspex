<!-- en: 52865af6 -->
# Garage e backup

Ogni auto che Caruspex ha visto ha una voce nel **Garage**, di solito riconosciuta dal suo VIN. Tutto resta sul tuo dispositivo.

## Cosa ha un'auto

| Scheda | Cosa contiene |
|---|---|
| Andamento | ogni controllo con punteggio, errori e contachilometri; un avviso se il contachilometri è sceso |
| Tagliando | cosa è in scadenza e quando, per chilometri o per tempo; **Per il calendario** salva le date in un file per il tuo telefono o computer |
| Viaggi | i viaggi del computer di viaggio |
| Registro dei rifornimenti | i rifornimenti; due pieni completi danno il consumo reale |
| Scansioni | le ultime scansioni di tutte le centraline e cosa è cambiato tra l'una e l'altra |
| Test dei componenti | quanto i test propri dell'auto si avvicinano ai loro limiti nel tempo |
| Nota | tutto quello che vuoi ricordare, la capacità del serbatoio, e il carburante e la cilindrata usati dal computer di bordo |
| Calibrazione | curve di questa auto e le misurazioni raccolte per esse |

## Auto senza VIN

Molte auto meno recenti non comunicano un VIN. Caruspex le riconosce da altre cose, per esempio il numero di serie della
centralina motore. Se non è sicuro, chiede.

- **Aggiungi auto senza VIN** crea un'auto così a mano.
- **Questo adattatore resta in questo veicolo** lega un adattatore a un'auto. Serve quando l'auto non comunica proprio nulla.
- Se era l'auto sbagliata, **Non è questo veicolo: salva come nuova auto** rimette le cose a posto.
- Scegli il modello nella pagina iniziale. I testi dei guasti e i valori aggiuntivi si basano poi su di esso, anche la volta dopo.

## Backup

1. **Esegui il backup del garage** salva tutto in un unico file JSON.
2. **Carica backup** aggiunge le auto contenute in un file di questo tipo. Non cancella nulla, e un'auto presente in entrambi
   viene unita. Per un'auto già presente nel garage, il backup ripristina la capacità del serbatoio e la sua origine, il carburante e la cilindrata. Se uno di questi valori è diverso, Caruspex mostra le modifiche e chiede conferma prima di sostituirli. Annullando non viene caricato nulla. Se il backup non contiene un valore valido per uno di essi, l'auto mantiene il valore attuale e Caruspex te lo segnala.

È anche il modo per portare il tuo garage su un altro computer. Il file contiene i VIN completi e le tue note, quindi non
pubblicarlo.

**Rimuovi** elimina un'auto con la sua storia. Non si può annullare.

## Dove sono i file

**Apri la cartella di salvataggio** nelle impostazioni apre la cartella. Il garage è un unico file, `garage.json`. Se non si
riesce ad aprirlo, per esempio perché lo sta usando un programma di backup, Caruspex lo dice e riprova. Se è danneggiato, non
viene sovrascritto, e si conservano le ultime tre copie.

## Calibrazione

Alcuni sensori misurano qualcosa di legato al valore che vuoi vedere, e una curva converte l'uno nell'altro: la posizione del galleggiante del sensore di livello nel carburante nel serbatoio, la tensione della batteria nella carica rimanente, o la tensione di un sensore di temperatura nella temperatura. `INTERP(expr:'name')` in un'equazione legge una tale curva da una tabella con nome dell'auto, i cui punti altrimenti vanno digitati a mano in `garage.json`.

La scheda **Calibrazione** di un'auto raccoglie le misurazioni da cui si può ricavare una tale curva. Ogni auto può avere più curve, salvate in `calibration/<car>/<curve>/` accanto a `garage.json`.

- **Curve.** Aggiungi una curva da un modello (livello carburante, carica della batteria, temperatura o pressione, sensore personalizzato) e modifica le sue impostazioni: il nome della tabella, il sensore dell'asse x con richiesta, pacchetto e header, l'unità di uscita, se la curva sale o scende, un intervallo affidabile facoltativo per sensori con zone morte, un sensore di flusso facoltativo le cui letture vengono sommate nel tempo (portata carburante o corrente della batteria), una capacità facoltativa come la capacità del serbatoio, e quali modalità di registrazione usa la curva. Il modello del livello carburante riprende la sorgente del livello carburante e la capacità del serbatoio dell'auto. Cambiare i sensori di una curva che ha già misurazioni viene rifiutato, così non si mescolano dati di sensori diversi; crea invece un'altra curva.
- **Raccolta dati.** La raccolta durante la guida e la conservazione dei valori grezzi sono disattivate finché non le attivi per una curva. La riga di stato dice se si stanno raccogliendo dati, e la scheda mostra quanto della memoria di 8 MiB dell'auto è usato. Quando la memoria è piena, la raccolta va in pausa e la scheda propone di eliminare le misurazioni di una curva.
- **Registrazione manuale.** Passi misurati guidati: avvia una sessione, attendi che il valore sia stabile, acquisisci il valore iniziale, aggiungi una quantità misurata, come i litri alla pompa, e registra il valore stabile successivo, quante volte serve. Punti di riferimento: attendi che il valore sia stabile e inserisci il valore reale noto. Entrambi funzionano anche con la raccolta durante la guida disattivata. Richiedono che l'auto selezionata sia collegata.
- **Dati raccolti.** Le misurazioni sono elencate per tipo: viaggi, soste stabilizzate, passi misurati e punti di riferimento. Ognuna può essere esclusa, inclusa di nuovo o eliminata. I dati di una curva possono essere esportati come JSON o JSONL, il che basta per ricavare da solo una curva e inserirla come tabella.

Durante la guida, il raccoglitore registra la lettura del sensore prima che venga applicata una curva, salva brevi segmenti di guida in movimento e, separatamente, le soste in cui la lettura si è stabilizzata. Le misurazioni salvate non hanno data, posizione né VIN. Le connessioni demo e di riproduzione non leggono né scrivono mai i dati di calibrazione di un'auto. **Elimina tutti i dati** rimuove anche i dati di calibrazione.

La raccolta funziona in background nell'app ogni volta che l'auto è connessa, indipendentemente dalla pagina aperta. Su Android, Caruspex avvia anche un servizio in primo piano con una notifica silenziosa permanente mentre la raccolta è attiva, così continua a raccogliere dati quando cambi app o spegni lo schermo; il servizio si ferma alla disconnessione o quando disattivi la raccolta. Android 13 e versioni successive chiedono una volta il permesso per le notifiche per mostrare la notifica permanente. Un computer di bordo avviato mantiene attivo il servizio allo stesso modo, e il servizio resta attivo finché la raccolta o il computer di bordo ne hanno bisogno. L'impostazione **Continua a funzionare in background** controlla il servizio ed è attiva per impostazione predefinita.

## Riserva sotto il vuoto

L'indicatore segna vuoto prima che il serbatoio lo sia. Caruspex ricorda la quantità massima ancora uscita dopo. Entrambi i valori sono nella scheda delle note dell'auto, e un backup li contiene. Dopo aver cambiato la lettura dell'indicatore a vuoto o la fonte del livello carburante, controlla se la riserva è ancora giusta.

Non è una garanzia. L'auto può fermarsi prima, e una pompa del carburante che gira a secco si danneggia. Fai rifornimento in tempo.

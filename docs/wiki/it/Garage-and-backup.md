<!-- en: 3c0b36cc -->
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

<!-- en: ad612b92 -->
# Garage e backup

Ogni auto che Caruspex ha visto ha una voce nel **Garage**, riconosciuta dal suo VIN. Tutto resta sul tuo dispositivo.

## Cosa ha un'auto

| Scheda | Cosa contiene |
|---|---|
| Andamento | ogni controllo con punteggio, errori e contachilometri; un avviso se il contachilometri è sceso |
| Tagliando | cosa è in scadenza e quando, per chilometri o per tempo |
| Viaggi | i viaggi del computer di viaggio |
| Registro dei rifornimenti | i rifornimenti; due pieni completi danno il consumo reale |
| Scansioni | le ultime scansioni di tutte le centraline e cosa è cambiato tra l'una e l'altra |
| Test dei componenti | quanto i test propri dell'auto si avvicinano ai loro limiti nel tempo |
| Nota | tutto quello che vuoi ricordare |

Le auto meno recenti senza VIN nella centralina non possono essere riconosciute di nuovo.

## Backup

1. **Esegui il backup del garage** salva tutto in un unico file JSON.
2. **Carica backup** aggiunge le auto contenute in un file di questo tipo. Non cancella nulla.

È anche il modo per portare il tuo garage su un altro computer. Il file contiene i VIN completi e le tue note, quindi non
pubblicarlo.

**Rimuovi** elimina un'auto con la sua storia. Non si può annullare.

## Dove sono i file

**Apri la cartella di salvataggio** nelle impostazioni apre la cartella. Il garage è un unico file, `garage.json`. Se non si
riesce ad aprirlo, per esempio perché lo sta usando un programma di backup, Caruspex lo dice e riprova. Se è danneggiato, il
vecchio file viene conservato.

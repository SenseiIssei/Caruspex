<!-- en: c82049dd -->
# Errori e cosa fare

## La memoria errori

La pagina **Memoria errori** legge quello che le centraline hanno memorizzato e lo spiega in parole semplici.

<img src="../screenshot-faults.png" alt="Memoria errori con spiegazioni" width="800">

Per ogni codice vedi:

- se è **memorizzato**, **in sospeso** o **permanente**, e quale centralina l'ha segnalato,
- un semaforo e la risposta alla prima domanda: *posso continuare a guidare?*
- le cause più comuni, cosa puoi controllare da te e una fascia di costo indicativa,
- dove si trova il componente nell'auto.

| Tipo | Significato |
|---|---|
| In sospeso | Visto una volta, non ancora confermato. La spia è ancora spenta. |
| Memorizzato | Confermato. Di solito la spia motore è accesa. |
| Permanente | Non si può cancellare a mano. L'auto lo toglie dopo aver verificato da sé che il guasto è sparito. |

I codici dei costruttori come P1xxx hanno un significato diverso per ogni marca. Caruspex usa quello della marca che ha
riconosciuto. Quando un significato arriva da una sola fonte, lo dice.

## Cosa fare?

Questa pagina ordina tutto quello che Caruspex ha trovato in tre passi:

| Passo | Significato |
|---|---|
| **Fermati subito** | Non proseguire, spegni il motore, chiedi aiuto. |
| **Presto in officina** | Puoi continuare a guidare, ma fai controllare nelle prossime settimane. |
| **Può aspettare** | Fino al prossimo tagliando, oppure si risolve da sé. |

Ogni punto dice perché, quanto può costare e cosa riferire all'officina. La presa diagnostica non può sapere se la spia
motore *lampeggia* o se è accesa una spia rossa, quindi due caselle te lo chiedono.

<img src="../screenshot-todo.png" alt="Cosa fare, ordinato in tre passi" width="800">

> Un codice errore indica un sintomo, non sempre il pezzo rotto. Freni, airbag e sterzo vanno lasciati a mani esperte.

## Cancellare gli errori

Caruspex chiede prima di cancellare e poi rilegge la memoria.

- **Cancellare non è riparare.** Un errore la cui causa c'è ancora ritorna.
- Azzera anche i **monitor di prontezza**. Finché l'auto non ha completato diversi giri, la prova delle emissioni può fallire.
- Il freeze frame, che mostra il momento in cui è comparso l'errore, va perso. Salva prima un [rapporto](Reports-and-recordings.md).
- La **Cancellazione persistente** prova più volte. Il numero di tentativi è nelle impostazioni.

Una singola centralina si può cancellare solo se l'ultima scansione l'ha trovata, vedi [Centraline](Control-units.md).

## Camion

Su camion e autobus Caruspex legge gli errori attivi e quelli precedenti tramite SAE J1939, con le spie corrispondenti.

## Il lessico

Il **Lessico dei codici errore** in modalità Esperto spiega i codici anche senza auto. Cerca per codice o per parola, per
esempio `P0301` o "oxygen sensor", e filtra per marca. I codici generici sono anche sul
[sito web](https://senseiissei.github.io/Caruspex/en/dtc/index.html), una pagina per ciascuno.

## Salvare l'elenco

L'elenco si può salvare in CSV, e tutto insieme come [rapporto](Reports-and-recordings.md).

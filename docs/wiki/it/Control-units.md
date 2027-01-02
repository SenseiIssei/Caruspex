<!-- en: 8d2e8137 -->
# Centraline

Un'auto ha molti piccoli computer. Un lettore semplice interroga solo il motore. La pagina **Tutte le centraline** (modalità
Esperto) interroga tutte quelle che riesce a raggiungere: ABS, airbag, quadro strumenti, climatizzatore e altre.

<img src="../screenshot-ecus.png" alt="Elenco delle centraline con i loro errori" width="800">

## Una scansione

1. Collegati con il quadro acceso e apri **Tutte le centraline**.
2. Avvia la scansione. Legge soltanto.
3. Ogni centralina mostra nome, numero di ricambio, versione del software ed errori con il tipo di guasto, per esempio un
   cortocircuito.

Caruspex usa l'elenco di indirizzi della marca riconosciuta. Puoi anche cercare in tutti gli indirizzi usuali, ma ci vuole
di più. Ogni scansione completa viene conservata nel [garage](Garage-and-backup.md) e confrontata con quella precedente.

## Da sapere

- **Una centralina che non risponde** può semplicemente non essere montata, oppure è in riposo. Alcune centraline restano zitte per circa cinque secondi
  dopo una domanda rivolta a tutte le centraline. Se ne manca una che dovrebbe esserci, Caruspex aspetta e la interroga ancora una volta.
- **Tempo di risposta e silenzio**: quando una centralina ha risposto solo dopo essere stata interrogata di nuovo, i suoi dettagli
  possono mostrare per quanto tempo è rimasta zitta e quanto rapidamente risponde, compreso il tempo che serve all'adattatore.
  Questo silenzio non è un errore.
- **Una centralina che rifiuta** viene mostrata come "non leggibile", mai come "nessun errore". Il risultato elenca le centraline che non è stato possibile leggere.
- **Quando il collegamento si interrompe** durante una scansione, le centraline successive vengono mostrate come "non interrogata", non come "non montata".
- Nelle **auto senza CAN** un ELM327 spesso arriva solo al motore. Gli errori del motore, i valori in tempo reale e la prontezza lì funzionano comunque.
- **Allarme**: poche auto possono far scattare l'allarme quando si interroga una certa centralina. Caruspex la lascia fuori e
  lo dice. Viene interrogata solo se premi **Interroga comunque**.
- **Reti aggiuntive**: con un adattatore OBDLink adatto si possono interrogare anche le centraline di carrozzeria di Ford
  (MS-CAN) e General Motors (SW-CAN).
- **La cancellazione** funziona per singola centralina e solo per quelle trovate dall'ultima scansione. Caruspex chiede prima.

## Quale via raggiunge cosa

| Auto | Via |
|---|---|
| la maggior parte delle auto dal 2008 circa | ELM327 o OBDLink su CAN (UDS) |
| VW, Audi, Seat, Skoda, dal 2004 al 2012 circa | VW TP 2.0 tramite un adattatore o un'interfaccia CAN |
| VW, Audi, Seat, Skoda, dal 1990 al 2004 circa | OBDLink, cavo KKL, vedi [Auto VW e BMW meno recenti](Older-VW-and-BMW-cars.md) |
| BMW e Mini dalla serie F | cavo ENET o ELM327 |
| auto con DoIP, dal 2016 circa | cavo di rete; gli elenchi di indirizzi sono ancora brevi |
| camion e autobus | SAE J1939 |

{{units}} centraline in {{unit-families}} famiglie di marche sono note per nome e indirizzo. Alcune auto più recenti lasciano
passare oltre il gateway solo gli strumenti del costruttore. Caruspex non cerca di aggirarlo.

<!-- en: 5168727b -->
# Veicoli e copertura

## La risposta breve

- **Dati motore ed errori** funzionano su ogni auto con OBD-II o EOBD: negli USA dal 1996, in Europa le benzina dal 2001 e le
  diesel dal 2004. Per gli altri paesi vedi [Giappone, Cina e Corea](#japan-china-and-korea).
- **Tutte le centraline** dipende da marca e anno, vedi [Centraline](Control-units.md#which-way-reaches-what).
- Le **auto meno recenti** del gruppo VW dal 1990 circa funzionano con un cavo KKL.
- Le **moto** da Euro 5 funzionano con un cavo adattatore per la loro presa, **camion e autobus** tramite SAE J1939.
- Anche le auto senza presa diagnostica sono nel catalogo, e Caruspex dice che non c'è niente da collegare.

La pagina **Veicoli** in modalità Esperto ti dice per ogni modello quale presa ha, dove si trova e quale via funziona.
Controlla anche un VIN.

<img src="../screenshot-vehicles.png" alt="Catalogo dei veicoli" width="800">

## Giappone, Cina e Corea

| Costruita per | Diagnosi standard per dati motore ed errori |
|---|---|
| Giappone | Nuovi modelli da ottobre 2008, modelli precedenti ancora in produzione e importazioni da settembre 2010. Lì si chiama J-OBD II e usa la stessa presa e gli stessi protocolli. |
| Cina | Obbligatorio dal 2008, per tutte le auto a benzina vendute da metà 2009. |
| Corea | Auto a benzina per gradi dal 2005 e tutte dal 2007, come aveva previsto il ministero dell'ambiente nel 2004. |

- **Le auto più vecchie** possono avere la stessa presa e comunque non rispondere. Provare non costa nulla: la lettura non cambia niente nell'auto.
- **Le auto costruite per il Giappone** hanno un numero di telaio come `NHP10-1234567` al posto di un VIN di 17 caratteri. Il controllo del VIN
  nella pagina **Veicoli** ne conosce molti e indica marca e modello. L'anno modello non è nel numero.
- **Le auto elettriche** non sono obbligate a fornire valori standard. Cosa funziona con loro è spiegato in
  [Batterie e auto elettriche](Battery-and-electric-cars.md).
- **La revisione ufficiale** usa i propri strumenti, in Giappone da ottobre 2024 anche attraverso questa presa. Caruspex non la
  sostituisce. Il [controllo della salute](Health-check.md) mostra in anticipo se ci sono errori memorizzati. Stacca il tuo adattatore prima della revisione.
- Finora nessuno ha segnalato una prova con un'auto costruita per uno di questi paesi. Il tuo
  [rapporto di prova](Tested-cars.md#add-your-car) sarebbe il primo.

## In numeri

| Cosa | Quanti |
|---|---:|
| Marche | {{brands}} |
| Generazioni di modelli | {{generations}} |
| Generazioni con il punto esatto della presa | {{sockets}} |
| Centraline note per nome | {{units}} |
| Famiglie di marche di queste centraline | {{unit-families}} |

I numeri sono contati dal codice sorgente attuale, quindi possono essere un po' più avanti dell'ultima versione pubblicata.

## Essere nel catalogo non è come essere testata

| Livello | Cosa significa |
|---|---|
| Nel catalogo | Caruspex conosce il modello, la sua presa e il suo protocollo. |
| Dati disponibili | Ci sono indirizzi di centraline, codici o valori del costruttore per questo modello, da fonti libere. |
| Testata | Qualcuno ha provato Caruspex su questa auto e l'ha segnalato, vedi [Auto testate](Tested-cars.md). |

Molti dati vengono dagli Stati Uniti. Un costruttore può usare un codice in modo diverso su un'auto destinata a un altro mercato.

## Leggere l'elenco di copertura

[docs/coverage.md](../coverage.md) è un elenco in inglese per i maintainer che `tools/coverage.py` scrive da sé. Mostra per
quale quota delle generazioni c'è qualcosa: modello dal VIN, dimensioni, codici motore, valori del costruttore, centraline,
codici del costruttore e presa. Le colonne *pesate* contano ogni generazione in base a quante ne circolano, quindi un'auto
diffusa conta più di una rara. Sotto c'è un elenco delle lacune, le più utili per prime.

## Manca qualcosa o c'è un errore?

Dimmelo con una [segnalazione](Reporting-a-problem.md), oppure aggiungilo tu:
[Aggiungere dati e adattatori](Adding-data-and-adapters.md).

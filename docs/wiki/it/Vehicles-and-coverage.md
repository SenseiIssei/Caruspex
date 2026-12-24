<!-- en: 13f59ccb -->
# Veicoli e copertura

## La risposta breve

- **Dati motore ed errori** funzionano su ogni auto con OBD-II o EOBD: negli USA dal 1996, in Europa le benzina dal 2001 e le
  diesel dal 2004.
- **Tutte le centraline** dipende da marca e anno, vedi [Centraline](Control-units.md#which-way-reaches-what).
- Le **auto meno recenti** del gruppo VW dal 1990 circa funzionano con un cavo KKL.
- Le **moto** da Euro 5 funzionano con un cavo adattatore per la loro presa, **camion e autobus** tramite SAE J1939.
- Anche le auto senza presa diagnostica sono nel catalogo, e Caruspex dice che non c'è niente da collegare.

La pagina **Veicoli** in modalità Esperto ti dice per ogni modello quale presa ha, dove si trova e quale via funziona.
Controlla anche un VIN.

<img src="../screenshot-vehicles.png" alt="Catalogo dei veicoli" width="800">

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

[docs/coverage.md](../coverage.md) è un elenco in tedesco per i maintainer che `tools/coverage.py` scrive da sé. Mostra per
quale quota delle generazioni c'è qualcosa: modello dal VIN, dimensioni, codici motore, valori del costruttore, centraline,
codici del costruttore e presa. Le colonne *pesate* contano ogni generazione in base a quante ne circolano, quindi un'auto
diffusa conta più di una rara. Sotto c'è un elenco delle lacune, le più utili per prime.

## Manca qualcosa o c'è un errore?

Dimmelo con una [segnalazione](Reporting-a-problem.md), oppure aggiungilo tu:
[Aggiungere dati e adattatori](Adding-data-and-adapters.md).

<!-- en: e05103cc -->
# Valori in tempo reale

## La pagina

**Valori in tempo reale** (modalità Esperto) mostra cosa misurano i sensori in questo momento. Caruspex chiede all'auto quali
valori ha, così vedi solo quello che la tua auto offre.

<img src="../screenshot-live.png" alt="Valori in tempo reale con un grafico" width="800">

- Spunta i valori per disegnarli in un unico grafico, cerca o filtra gli altri.
- Ogni valore ha minimo, media e massimo.
- **Le tue soglie di avviso**: quando un valore ne supera una, compare un messaggio su ogni pagina, con un segnale acustico se vuoi.
- **Salva gli ultimi minuti** conserva a posteriori fino a dieci minuti, anche se non era in corso nessuna registrazione.
- **Salva registrazione** salva i valori, **Salva elenco valori** salva quali valori offre l'auto.
- Meno valori alla volta significa valori più veloci. Le auto sulla linea K sono lente per come sono fatte.

## Tutti i valori

**Tutti i valori** mostra tutto quello che la tua auto fornisce, con nome, numero e unità, a schermo intero. Il pulsante è nella pagina iniziale,
anche in modalità principiante. Non devi scegliere niente prima.

- Vengono chiesti solo i valori che sono sullo schermo. Quando scorri, la richiesta si sposta con te.
- Un valore che l'auto non fornisce tre volte di fila scompare. L'ultima riga dice quanti sono nascosti, e **Chiedi di nuovo**
  li riporta.

Alcune auto più vecchie dicono di non avere valori e poi ne inviano comunque alcuni. In quel caso Caruspex chiede da sé quelli consueti. Questa strada non è
ancora stata provata su un'auto vera.

## Valori del costruttore

Oltre ai valori standard ci sono pacchetti per singole marche e modelli, per esempio temperatura dell'olio, pressione degli
pneumatici o celle della batteria. La maggior parte viene dal progetto libero OBDb e viene proposta da sola quando la tua auto
è riconosciuta.

Alcuni motori danno certi valori solo nella loro *sessione diagnostica estesa*. In modalità Esperto Caruspex la apre solo per
leggerli, contrassegna questi valori con **Sessione 03** e poi torna indietro. Si può disattivare nelle impostazioni.

Puoi anche caricare un elenco nel formato CSV dell'app Torque. Caruspex ne invia solo le righe che **leggono**, e solo agli
indirizzi di diagnosi usuali. Lascia fuori le altre righe e dice perché.

Un elenco così può contenere formule con condizioni, testi, somme e medie, vedi [Equations](../equations.md) (in inglese).
Una tabella di punti raddrizza un sensore che misura in modo irregolare, per esempio quello nel serbatoio del carburante. Per un
valore che somma o smussa nel tempo scegli se riprende da lì alla prossima misurazione di questa auto.

Il pulsante accanto a un valore di questo tipo lo imposta per questa auto: disattivarlo del tutto, leggerlo a ogni
misurazione o usarlo come valore standard. Se la tua auto non fornisce il livello del carburante nel modo consueto, il
tuo valore riempie allora il riquadro, i pannelli e il computer di bordo. Un valore calcolato da altri legge quelli da
solo.

Una formula può usare anche quello che il garage sa dell'auto, per esempio `car{TankCapacity}` per la capacità del serbatoio. Tutti i nomi
sono in [Equazioni](../equations.md).

## Quando un sensore segna un valore sbagliato

L'indicatore del carburante di alcune auto segna mezzo serbatoio quando non è così. Se sai quale lettura corrisponde a quale quantità, una tabella di
punti lo corregge. Caruspex può raccogliere questi punti mentre guidi e fai rifornimento. È disattivato finché non lo attivi per
l'auto, sotto [Calibrazione](Garage-and-backup.md#calibration) nel garage.

## Pannelli

I tuoi strumenti, fino a sei pannelli per auto. Ogni valore può essere un numero, un indicatore rotondo, una barra o una linea
del suo andamento. All'auto si chiede solo quello che è sullo schermo.

## Modalità guida

Valori grandi da leggere con un'occhiata. Può controllare ogni 30 secondi se ci sono nuovi errori e leggere gli avvisi ad alta
voce con la voce del dispositivo. La visualizzazione sul parabrezza specchia l'immagine, per un telefono appoggiato sul
cruscotto di notte.

> Impostalo da fermo. Può usarlo un passeggero, mai chi guida.

## Altre pagine di misura

| Pagina | Cosa fa |
|---|---|
| Computer di viaggio | distanza, consumo, costo e stile di guida; il viaggio viene conservato nel garage. Carburante e cilindrata sono memorizzati per ogni auto |
| Potenza | tempi da 0 a 100 km/h, da 80 a 120 km/h, da 0 a 60 mph, il quarto di miglio e la frenata, solo su strade chiuse al traffico |
| Confronta i viaggi | mostra un viaggio salvato con i suoi valori minimi e massimi, o ne sovrappone due, per esempio prima e dopo una riparazione. In un singolo viaggio puoi dare un nome a un momento con **Segna punto**, tornarci e salvare i valori intorno a esso in un file |
| Statistiche | minimo, media e massimo della misura in corso |

Il consumo che l'auto non comunica da sé viene calcolato dalla massa d'aria ed è solo una stima.

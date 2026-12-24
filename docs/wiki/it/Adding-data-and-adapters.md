<!-- en: dc3e4280 -->
# Aggiungere dati e adattatori

La versione breve delle modifiche più comuni. Quella lunga è in
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step). Non hai ancora il codice? Anche una
[segnalazione](Reporting-a-problem.md) con una fonte è d'aiuto.

## Un veicolo

1. Aggiungi una riga al file corrispondente in `data/vehicles/`, una per ogni generazione di modello, con la fonte
   nell'ultima colonna. Una nuova marca va prima in `brands.csv`.
2. Se conosci il punto esatto della presa, aggiungilo a `data/obd_sockets.csv`.
3. Esegui i generatori e i test:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## Un codice errore

1. I codici generici sono in `tools/dtc/generic.py` e `extended.csv`, quelli dei costruttori in `brand_codes.csv` e `brands.py`.
2. Indica la fonte. Un codice vale come *confirmed* (confermato) con due fonti indipendenti, altrimenti come *single*
   (fonte unica), e l'app lo dice.
3. Esegui `python tools/gen_dtc.py`. I testi nuovi servono in tutte le lingue, vedi [Traduzioni](Translations.md).

## Una centralina

Aggiungi una riga al file della marca in `data/ecus/` con l'indirizzo, i nomi in tedesco e inglese e la fonte. Esegui
`python tools/gen_ecus.py`. Se interrogare la centralina può far scattare l'allarme dell'auto, segnalalo nella colonna `alarm`.

## Valori del costruttore

Un CSV in `data/pids/` nel formato dell'app Torque con qualche colonna in più. Ogni valore indica la sua fonte. Esegui
`python tools/gen_pids.py`, poi prova il pacchetto su una registrazione:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

I valori in `data/obdb/` e `data/opendbc/` arrivano da altri progetti. Correggili là.

## Un adattatore

1. Un nuovo modo di raggiungere un ELM327 implementa `Transport` in `caruspex-link`. Un cavo linea K implementa `ByteStream`.
   Un'interfaccia di rete o CAN va in `caruspex-net` e finisce in qualcosa che risponde come un ELM327.
2. Testalo con un'imitazione del dispositivo.
3. Aggiungi un lavoro nel worker, un comando e la scelta nella pagina Connetti.
4. Documentalo sul sito web e in questo wiki, e aggiungilo al modulo del rapporto di prova.

## Un'auto testata

Una voce in `data/tested.json` con il numero del rapporto pubblico. Poi esegui `python tools/readme_languages.py`.

<!-- en: bbd42c89 -->
# Dati e generatori

Le conoscenze di Caruspex stanno in file di testo. Script Python li trasformano in tabelle Rust, che vengono incorporate nel
programma. **Non modificare mai un file in una cartella `generated`**: cambia la sua sorgente ed esegui il generatore. La CI
confronta le due cose.

| Dati | Sorgente | Generatore |
|---|---|---|
| Codici errore, cause, controlli | `tools/dtc/` | `tools/gen_dtc.py` |
| Veicoli, posizione della presa | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| Indirizzi delle centraline | `data/ecus/` | `tools/gen_ecus.py` |
| Pacchetti di valori del costruttore | `data/pids/` | `tools/gen_pids.py` |
| Valori da OBDb e opendbc | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| Codici motore | `data/engines/` | `tools/gen_engines.py` |
| Codici del costruttore nel VIN | `data/wmi/` | `tools/gen_wmi.py` |
| Dimensioni | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| Nomi cinesi, giapponesi e coreani delle auto | `data/names/` | `tools/gen_names.py` |
| Forme di carrozzeria per la vista 3D | `data/shapes/` | `tools/gen_shapes.py` |
| Richiami | le autorità | `tools/gen_recalls.py` |
| Auto testate | `data/tested.json` | `tools/readme_languages.py` |

Le colonne di ogni file sono spiegate all'inizio del suo generatore.

## Regole per i dati

- **Ogni riga richiede una fonte**, e la fonte deve essere libera: pubblico dominio, CC0, CC BY, CC BY-SA o una licenza
  permissiva.
- Niente da software dei costruttori, database a pagamento, norme a pagamento, forum, documenti trapelati o progetti GPL.
- Prendi il fatto, non la formulazione. I testi sono propri di Caruspex.
- I dati con licenza CC BY-SA restano in una cartella a sé con la loro licenza.
- Una formula sbagliata è peggio di nessuna formula. Se la fonte non è sicura, lascia fuori il valore.

Tutte le fonti esaminate, anche quelle inutilizzabili, sono in [docs/code-sources.md](../code-sources.md).

## Rete

I generatori funzionano offline. Solo quelli con `--fetch` scaricano dalla loro fonte, nella cartella `.cache`. Una volta al
mese un workflow cerca novità alle fonti e apre una segnalazione.

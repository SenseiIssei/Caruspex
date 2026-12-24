<!-- en: e91fa862 -->
# Stile del codice e sicurezza

## Regole di sicurezza

Valgono per tutto ciò che parla con un'auto e in una pull request non sono in discussione.

- **Leggere è il comportamento normale.** Collegarsi, scansionare e leggere non cambiano mai nulla nell'auto.
- **Ciò che fa fare qualcosa all'auto chiede prima**, in parole semplici, e non parte mai da solo.
- **Parlane prima con me** per la codifica e la scrittura di valori di adattamento. Senza, nessuna pull request su questi temi.
- **Mai** flash, scritture in memoria o codifica di freni o sterzo.
- **Mai** nulla che riguardi immobilizer, chiavi, chilometraggio, dati dell'airbag e degli incidenti, tachigrafi o la
  disattivazione del controllo delle emissioni, nemmeno nascosto o per prova.
- **Mai** aggirare l'accesso protetto, né raccogliere o indovinare codici di accesso.
- **Rispetta i tempi.** Le pause di cui le centraline vere hanno bisogno restano.
- **I dati privati restano privati.** Nessun VIN, luogo o nome lascia il dispositivo senza un'azione dell'utente.

## Regole della casa

- Pull request piccole: una correzione o una funzione.
- I commenti spiegano il *perché*, non cosa fa la riga successiva.
- Parole semplici nell'interfaccia. Parlano a chi ha un'auto, non a un ingegnere.
- Di' onestamente cosa è stato testato e cosa no.
- Niente trattini lunghi (U+2014 e U+2013) nel codice, nei commenti e nei testi.
- Niente codice da progetti GPL o senza una licenza chiara.
- Una nuova dipendenza richiede una licenza permissiva. Dopo esegui `python tools/gen_notices.py`.

## Rust e TypeScript

- `cargo fmt`, e nessun avviso da `clippy`.
- Gli errori sono `Result<T, String>` con un messaggio che l'utente può capire.
- `unsafe` solo dove serve al sistema operativo, nei moduli che ce l'hanno già.
- Un parser non deve mai andare in panic, qualunque cosa risponda l'auto.
- Le action nei workflow sono fissate a un commit, con la versione in un commento.

Altro in [CONTRIBUTING.md](../../CONTRIBUTING.md#house-rules) e [crates/README.md](../../crates/README.md).

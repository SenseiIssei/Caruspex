<!-- en: 92619711 -->
# Programmi di IA

Un programma di IA sul tuo computer può leggere l'auto attraverso Caruspex. Chiedi con parole tue, per esempio "Che cosa non va
nella mia auto?", l'IA sceglie la richiesta e Caruspex fa la lettura. Funziona con tutti i programmi che parlano il
*Model Context Protocol* (MCP).

**Finora è stato provato solo con l'auto demo, con registrazioni e con adattatori simulati, non su un'auto vera.**

## Prima di iniziare

- **Le risposte vanno all'IA che hai scelto**, con la maggior parte dei programmi ai server del suo produttore. Per questo il VIN
  è accorciato e i numeri di serie sono omessi. Il garage non viene mai letto.
- **Solo con l'auto parcheggiata**, mai mentre guidi.
- **Un'IA può sbagliare.** Caruspex dice che cosa è stato misurato. Quello che l'IA ne ricava è affar suo. Un codice di errore
  indica un circuito, non il pezzo da comprare.

## Come configurarlo

1. Ti serve lo [strumento da riga di comando](Command-line.md) `caruspex_cli`. L'installer per Windows lo porta con sé.
2. Inseriscilo nel tuo programma di IA come server locale: il percorso completo di `caruspex_cli` come comando e `mcp` come
   argomento. La voce esatta per ogni programma è in [docs/mcp.md](../mcp.md#setting-it-up).
3. Provalo senza auto: chiedi all'IA di collegarsi all'auto demo.

Il programma di IA avvia Caruspex da solo e lo chiude. Non viene aperta nessuna porta di rete.

## Che cosa può fare l'IA

| Può | Serve l'auto |
|---|---|
| spiegare un codice di errore, trovare un modello e la sua presa, elencare gli adattatori | no |
| leggere guasti, valori in tempo reale, stato dei monitor, le centraline e il controllo generale | sì |
| cancellare i guasti di motore e cambio, solo se l'hai consentito all'avvio | sì |

Non ci sono codifica, test degli attuatori né comandi digitati a mano. Questi strumenti lì non esistono.

## Farla leggere insieme all'app

Quando Caruspex è aperto e collegato, l'IA può usare questo collegamento, anche con gli adattatori Bluetooth LE, che da sola non
può aprire. Accendilo nelle [impostazioni](Settings.md) alla voce **L'IA legge**. Termina quando chiudi Caruspex.

- Lì l'IA può solo leggere. Per questa via cancellare non è possibile.
- Quello che clicchi tu ha la precedenza. Puoi ridurre a icona Caruspex o lavorare in un'altra finestra, l'IA continua a leggere.
- Per un'auto senza VIN, il modello che hai scelto in Caruspex vale anche per l'IA.
- La barra del titolo mostra che è acceso e che cosa si sta leggendo. **Che cosa ha letto l'IA** elenca le ultime richieste.

## Consentirle di cancellare i guasti

Senza l'argomento `--allow-clear` e una cartella, l'IA non può cancellare nulla. Con questo, Caruspex prima salva i codici in
quella cartella. Poi il tuo programma di IA mostra una domanda di Caruspex con i codici. Vale solo il tuo sì lì, e solo una
volta. Leggi prima [cosa fa la cancellazione](Faults-and-what-to-do.md#clearing-faults).

## Buono a sapersi

- Un adattatore serve un solo programma alla volta. Scollega prima l'app, oppure lascia che l'IA legga insieme.
- Un adattatore Wi-Fi a un indirizzo diverso da `192.168.0.10:35000` va consentito con `--wifi`.
- **Toyota 4Runner del 2003 e 2004:** aggiungi `--no-can`, vedi
  [Protocolli](Protocols.md#a-car-that-must-not-be-asked-over-can).
- Tutti gli argomenti e l'aiuto in caso di problemi sono in [docs/mcp.md](../mcp.md).

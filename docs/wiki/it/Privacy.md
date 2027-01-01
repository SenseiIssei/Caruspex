<!-- en: 1b4bbed6 -->
# Privacy

Caruspex lavora sul tuo dispositivo. Non c'è nessun account, nessun cloud e nessun tracciamento.

## Cosa viene salvato sul tuo dispositivo

| Cosa | Quando |
|---|---|
| Impostazioni | sempre |
| Garage: VIN, controlli, contachilometri, scansioni, viaggi, le tue note | dopo aver collegato un'auto |
| Dati di calibrazione: letture dei sensori che hai scelto, senza data, luogo e VIN | solo se la attivi per un'auto |
| Registrazioni, file CSV, rapporti | solo quando li salvi tu |
| File di registro | solo se lo attivi |
| Rapporti di arresto anomalo e di problemi | solo dopo un arresto anomalo o quando ne crei uno |

**Apri la cartella di salvataggio** nelle impostazioni mostra la cartella, **Elimina tutti i dati** la svuota.

## Cosa passa per internet

- **Il controllo degli aggiornamenti**, solo dopo il tuo sì. Chiede a GitHub la versione più recente. Come ogni sito web,
  GitHub vede il tuo indirizzo IP. Non viene inviato nulla su di te o sull'auto.
- Dalla versione 0.42 c'è una richiesta in più, e solo se scegli un paese per il prezzo del carburante nel computer di bordo. Caruspex scarica allora, al massimo una volta al giorno, un piccolo file con i prezzi medi di tutti i paesi dal suo sito web, ospitato su GitHub. Il paese scelto non viene inviato. GitHub vede il tuo indirizzo IP e la versione di Caruspex.
- **Un rapporto su un problema o il file di un controllo completo**, solo quando premi **Invia in forma anonima** o **Invia il file**. Va al mio server in Germania e lì viene cancellato al più tardi dopo 30 giorni, una copia per correggere l'errore al più tardi dopo 180 giorni. Il server vede il tuo indirizzo IP e non lo salva.
- **Nient'altro di propria iniziativa.** Pulsanti come *Segnala su GitHub* aprono soltanto il tuo browser.
- **Che cos'era alla fine?** resta sul tuo dispositivo. Se premi **Condividi**, vedi prima il testo. Poi lo invii in forma anonima al mio server, oppure apri GitHub o il tuo programma di posta; queste due vie non sono anonime. Non contiene il VIN.
- **[Programmi di IA](AI-programs.md)**, solo se ne configuri uno: Caruspex consegna le sue risposte a quel programma, e la
  maggior parte dei programmi le invia al produttore dell'IA. Il VIN che contengono è accorciato.
- Gli adattatori con Wi-Fi e i cavi di rete restano nella tua rete locale.
- Dalla versione 0.42, anche la versione per iPhone da TestFlight chiede prima di cercare aggiornamenti. Per TestFlight valgono le regole di Apple.

## Prima di passare qualcosa ad altri

| File | Contiene |
|---|---|
| Rapporto di prova | né VIN né targa |
| Segnalazione di un problema | il VIN senza le ultimi sette caratteri, nessun numero di serie, nessun indirizzo, più le pagine e i pulsanti usati |
| Registrazione condivisa | il VIN senza le ultime cifre, nessun orario |
| Rapporto diagnostico, backup del garage, file di registro | **il VIN completo** |

La pagina completa sulla privacy è sul [sito web](https://senseiissei.github.io/Caruspex/en/privacy.html).

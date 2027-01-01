# Privacy

Caruspex lavora sul tuo computer. Non ha account, né cloud, né tracciamento.

## Cosa viene salvato

Tutto resta sul tuo computer:

| Cosa | Quando | Dove |
|---|---|---|
| Impostazioni | sempre | la cartella delle impostazioni del tuo sistema (il pulsante **Apri la cartella di salvataggio** nelle impostazioni la mostra) |
| Garage: VIN, auto, controlli, letture del contachilometri, le ultime dieci scansioni di tutte le centraline (numeri di parte, versioni del software, codici di errore), gli ultimi venti risultati dei test dei componenti (modo 06), l'ultimo collegamento riuscito, ciò che distingue le auto senza VIN (numero di serie e software delle centraline), gli adattatori assegnati a un'auto | dopo aver collegato un'auto | accanto alle impostazioni, nella cartella dati di Caruspex |
| Che cosa Caruspex ha scritto in un'auto (per ora solo nell'auto demo): ora, VIN, codice ricambio della centralina, vecchio e nuovo valore, codici guasto prima e dopo | solo quando fai scrivere qualcosa | la cartella `writes` accanto al garage |
| Registrazioni e file CSV | solo quando le avvii tu | dove le salvi |
| Gli ultimi minuti dei valori live, al massimo dieci | mentre misuri i valori live | solo in memoria, finché non colleghi l'auto successiva o chiudi Caruspex |
| File di calendario con le date dei tagliandi: nome dell'auto, interventi con le loro note, senza il VIN | solo quando lo salvi | dove lo salvi |
| File di log | solo se lo attivi nelle impostazioni | il percorso che scegli |
| Rapporti di crash | solo se Caruspex si blocca | la cartella `crash-reports` accanto al garage |
| Segnalazioni di problemi | solo se una segnalazione deve aspettare internet, e i numeri di quelle inviate | la cartella `problem-reports` accanto al garage |
| Valori in tempo reale propri | solo se importi un elenco | `custom_pids.csv`, `kept_values.json`, accanto alle impostazioni |
| Rapporti del primo test KKL | solo quando ne salvi uno | la cartella `test-reports` nella cartella delle impostazioni; il VIN e il numero dell'immobilizzatore vengono accorciati, a meno che tu non spunti la casella |
| Dati di calibrazione di un sensore | solo se aggiungi una curva nel garage | la cartella `calibration` accanto a `garage.json`, senza data, posizione né VIN |

Puoi cancellare uno qualsiasi di questi file in qualsiasi momento. Sul telefono, il backup del sistema (Google, iCloud) può contenerne una copia.

## Cosa viene inviato

A ogni installazione, anche dopo l'aggiornamento da una versione più vecchia, Caruspex chiede una volta se deve cercare aggiornamenti. Solo dopo un sì chiede a GitHub se c'è una versione più recente, all'avvio e ogni sei ore finché è in esecuzione. Non viene inviato niente su di te o sull'auto. Senza un sì nessuna richiesta va a GitHub. Puoi cambiarlo in qualsiasi momento nelle impostazioni, sotto **Finestra e lingua**. A parte questo Caruspex si collega a internet solo quando invii un rapporto su un problema o il file di un controllo completo (vedi sotto). La comunicazione con un adattatore Wi-Fi, un cavo ENET o un'auto DoIP resta nella tua rete locale.

Dalla versione 0.42 c'è una richiesta in più, e solo se scegli un paese per il prezzo del carburante nel computer di bordo. Caruspex scarica allora, al massimo una volta al giorno, un piccolo file con i prezzi medi di tutti i paesi dal suo sito web, ospitato su GitHub. Il paese scelto non viene inviato. GitHub vede il tuo indirizzo IP e la versione di Caruspex.

Solo le versioni pubblicate su GitHub cercano aggiornamenti; una copia che compili da te non lo fa mai. Quando Caruspex cerca o scarica un aggiornamento, GitHub vede, come per ogni download, l'indirizzo IP del computer e la versione di Caruspex; Caruspex stesso non invia né conserva altro, e nessun altro, nemmeno il progetto, lo vede. Vale l'informativa sulla privacy di GitHub. Gli aggiornamenti vengono scaricati solo dalle release del repository di Caruspex. Pulsanti come **Segnala su GitHub** aprono solo il browser; cosa pubblichi lì lo decidi tu. Installato da F-Droid, Caruspex non chiede nulla e non cerca mai aggiornamenti: li porta F-Droid.

## iPhone e iPad

Caruspex chiede il Bluetooth per raggiungere un adattatore Bluetooth LE e la rete locale per raggiungere un adattatore Wi-Fi. Non chiede mai la tua posizione. Dalla versione 0.42, la versione di TestFlight chiede una volta se può cercare nuove versioni su GitHub, come descritto sopra. Per il resto l'app si collega a internet solo quando invii un rapporto su un problema o il file di un controllo completo; le nuove versioni arrivano tramite Apple. Se installi una versione di prova con TestFlight, Apple trasmette al progetto i rapporti di arresto anomalo, i dati di utilizzo e i commenti che invii. Vale l'informativa sulla privacy di Apple.

## Android

Fino ad Android 11 il sistema permette a un'app di trovare adattatori Bluetooth LE solo con il permesso di posizione. Caruspex lo chiede solo per questo e non legge mai la tua posizione. Da Android 12 chiede invece il permesso Bluetooth, dichiarato come mai usato per la posizione. Se un adattatore Bluetooth classico rifiuta la connessione, Caruspex guarda se l'app Torque è installata, perché può tenere occupato l'adattatore. Serve solo per un suggerimento sullo schermo.

## Segnalazioni di problemi solo su richiesta

Se qualcosa non funziona o Caruspex si blocca, **Segnala un problema** crea un rapporto sul tuo computer: versione, sistema, lingua, la pagina aperta, l'errore, il tipo di adattatore e se è collegato, quante centraline e quanti codici sono stati trovati, il protocollo, marca, modello e anno dell'auto e le ultime richieste all'auto con le risposte. Dice anche quali pagine hai aperto, quali pulsanti hai premuto e che cosa stava facendo il programma, con i tempi, ma mai che cosa hai scritto. Vengono tagliati via gli ultimi sette caratteri del VIN, i numeri di serie, il numero dell'immobilizzatore, gli indirizzi, il nome dell'adattatore, le tue note del garage e la tua cartella utente. **Che cosa viene inviato?** mostra il testo esatto. Puoi copiarlo, salvarlo o segnalarlo su GitHub, dove è pubblico. Su Android, iPhone e Mac indica anche se Caruspex può usare il Bluetooth. Di un dispositivo Bluetooth LE riporta anche i numeri tecnici dei suoi servizi, senza il nome e l'indirizzo. Puoi anche inviarlo per e-mail; in quel caso il progetto vede il tuo indirizzo e-mail. Su GitHub accanto al rapporto compare il nome del tuo account.

**Controlla tutta l'auto** legge tutto una volta e annota ogni richiesta all'adattatore e all'auto con la risposta e il tempo, anche quando il log è spento. Da questo Caruspex crea un file: quel log e un rapporto come sopra, con i codici guasto. Vengono tolti gli stessi dati. La finestra mostra che cosa contiene, e non va da nessuna parte se non premi **Invia il file** o non lo salvi e lo trasmetti tu. Il log non ripulito viene cancellato appena il file è pronto, e il file alla chiusura della finestra. Sul tuo dispositivo resta solo ciò che hai salvato.

**Invia in forma anonima** e **Invia il file** inviano il rapporto o il file al server del progetto, e solo quando li premi. Il server è gestito dallo sviluppatore di Caruspex (SenseiIssei, dev@senseiissei.dev) e si trova presso IONOS SE in Germania. Rapporti e file restano lì al massimo 30 giorni e poi vengono cancellati. Per correggere un errore, una copia può arrivare sul computer del progetto; anche quella viene cancellata al più tardi dopo 180 giorni. La trasmissione è cifrata. In quel momento il server vede il tuo indirizzo IP, lo tiene in memoria per pochi minuti come protezione da una valanga di richieste e non lo annota da nessuna parte. Se al momento l'invio non riesce, un rapporto aspetta sul tuo dispositivo al massimo 30 giorni e parte appena è possibile; fino ad allora puoi cancellarlo nelle impostazioni, sotto **Le mie segnalazioni**. Un file non aspetta. Il tuo indirizzo e-mail è nel rapporto solo se lo scrivi tu perché vuoi una risposta; il rapporto allora non è più anonimo.

Dopo una riparazione Caruspex chiede che cos'era. La risposta resta sul tuo dispositivo. Se premi **Condividi**, la finestra mostra il testo prima che esca qualcosa: il codice di guasto, il tipo di auto, il pezzo e la frase che hai scritto. Puoi inviarlo in forma anonima al server indicato sopra, oppure aprire GitHub nel browser o un'e-mail; nulla viene inviato da solo.

## Responsabile e i tuoi diritti

Titolare del trattamento dei dati che arrivano al progetto è:

Jakob Hollwedel<br>
c/o Impressumservice Dein-Impressum<br>
Stettiner Str. 41<br>
35410 Hungen, Deutschland<br>
dev@senseiissei.dev

Caruspex è un progetto per hobby di un privato, non un'azienda.

**Base giuridica:** Tratto i rapporti e i file con il tuo consenso (art. 6, par. 1, lett. a GDPR), che dai premendo il pulsante. Il fatto che il server tenga per poco tempo l'indirizzo IP in memoria si basa sull'interesse legittimo a proteggerlo da una valanga di richieste (art. 6, par. 1, lett. f GDPR). Non sei obbligato a inviare nulla; Caruspex funziona anche senza.

**I tuoi diritti:** Puoi chiedere l'accesso ai tuoi dati, farli rettificare, cancellare o farne limitare il trattamento, riceverli in un formato di uso comune e opporti al trattamento. Puoi revocare il consenso in qualsiasi momento per il futuro. Per farlo scrivi all'indirizzo qui sopra e indica il numero del tuo rapporto. Senza il numero un rapporto anonimo non può essere ricondotto a nessuno.

**Reclamo:** Puoi presentare un reclamo a un'autorità di controllo per la protezione dei dati, per esempio a quella del luogo in cui vivi.

## Programmi di IA (server MCP)

Dalla versione 0.33 lo strumento da riga di comando `caruspex_cli` può fare da server MCP per programmi di IA come Claude Desktop. Funziona solo se lo inserisci lì tu stesso. Caruspex continua a non inviare nulla a internet, ma consegna le sue risposte al programma di IA, e la maggior parte di questi programmi le passa al fornitore dell'IA.

Queste risposte contengono codici di errore, valori in tempo reale, marca, modello e anno dell'auto, numeri di parte e un VIN abbreviato. Il VIN completo e i numeri di serie ci sono solo se avvii il server con `--full-ids`. Il garage non viene mai letto. Che cosa fa il fornitore dell'IA con le risposte è scritto nella sua informativa sulla privacy.

L'app può prestare la sua connessione a questo server, ma solo se attivi **L'IA legge** nelle impostazioni, e solo finché non chiudi Caruspex. Le stesse risposte vanno allora all'IA, sempre con il VIN abbreviato, anche con `--full-ids`. Un segno nella barra del titolo mostra che è attivo e che cosa viene letto. Le ultime 20 richieste restano solo in memoria.

## Condividere registrazioni senza dati personali

Le registrazioni di auto vere aiutano a rendere Caruspex migliore per più auto. **Condividi registrazione** prepara una copia e ti mostra esattamente cosa resta e cosa sparisce:

- **Rimosso**: le ultime cifre del VIN (ovunque nel file), il nome della porta e l'indirizzo Bluetooth o di rete dell'adattatore, l'ora del giorno, i numeri di serie e i codici officina, i numeri dell'immobilizzatore e dell'adattatore.
- **Mai in una registrazione**: la tua posizione e i dati utente.
- **Resta**: le richieste e le risposte, il tipo di adattatore, il protocollo e la data. Se un costruttore tiene un numero di serie in un posto tutto suo, può ancora comparire in una risposta.

Il file resta sul tuo computer finché non lo salvi e lo alleghi tu stesso a una segnalazione su GitHub. Niente viene caricato automaticamente.

## Il programma di prova

Il [modulo del rapporto di prova](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) chiede auto, anno, motore e adattatore. Chiede solo un VIN abbreviato; non pubblicare mai il VIN completo, la tua targa o il tuo nome.

## Caruspex Web

Caruspex Web funziona interamente nel browser. La pagina carica solo i propri file da GitHub Pages; come per qualsiasi sito, GitHub vede l'indirizzo IP. L'adattatore parla solo con la scheda aperta, i codici di errore non vengono inviati da nessuna parte e dopo la visita non resta salvato nulla: nessun account, nessun cookie, nessun conteggio. La politica di sicurezza della pagina blocca le connessioni verso qualsiasi altro indirizzo. I codici di errore vengono cancellati solo dopo una conferma.

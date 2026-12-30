<!-- en: c2b7611d -->
# Segnalare un problema

## Il modo facile

Premi **Segnala un problema** nella barra del titolo o nelle impostazioni. Caruspex crea un rapporto sul tuo dispositivo e ti
mostra il **testo esatto** prima che gli succeda qualcosa. Aggiungi una frase, se vuoi, poi scegli:

| Via | Chi vede cosa |
|---|---|
| **Segnala su GitHub** | il rapporto è pubblico, con il nome del tuo account |
| **Invia per e-mail** | lo ricevo solo io, con il tuo indirizzo e-mail |
| **Invia in forma anonima** | lo ricevo solo io, senza il tuo nome; il server vede il tuo indirizzo IP e non lo salva |

Puoi anche copiarlo o salvarlo. Se il server non è raggiungibile, il rapporto aspetta sul tuo dispositivo e parte più tardi. Un rapporto lungo viene allegato compresso, come una sola lunga parola alla fine. Se è troppo lungo anche così, Caruspex lo copia e dice dove incollarlo.

| Nel rapporto | Mai nel rapporto |
|---|---|
| versione, sistema, lingua | le ultimi sette caratteri del VIN |
| il messaggio di errore | numeri di serie e numero dell'immobilizer |
| tipo di adattatore e protocollo | indirizzi e nome dell'adattatore |
| marca, modello e anno dell'auto | le tue note nel garage |
| le ultime richieste all'auto con le risposte | la tua cartella personale |
| le ultime pagine e i pulsanti, e cosa stava facendo il programma | quello che hai scritto altrove |

## Mancano centraline, o non si collega

Premi **Controlla tutta l'auto**. Il pulsante è accanto all'errore quando il collegamento non riesce, nella pagina iniziale quando non sono state trovate centraline, nella finestra per segnalare un problema e nelle impostazioni. Accendi il quadro, resta fermo e aspetta qualche minuto. Caruspex legge soltanto: l'adattatore, l'auto, ogni valore una volta, i guasti e ogni centralina.

Alla fine c'è **un file** con tutto ciò che hanno detto l'adattatore e l'auto, con i tempi. Prima puoi guardare tutto; ciò che non è mai in un rapporto non è nemmeno lì. **Invia il file** lo manda al mio server e mostra un numero che puoi indicare su GitHub. Se non funziona: **Salva e apri la mail** salva il file, lo mostra nella cartella e apre una mail per me: trascina lì il file. Non pubblicarlo su GitHub, dove tutti possono leggerlo.

## Quale strada

| Cosa | Dove |
|---|---|
| qualcosa non funziona | [segnalazione di bug](https://github.com/SenseiIssei/Caruspex/issues/new?template=bug-report.yml) |
| sulla mia auto funziona, oppure no | [rapporto di prova](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) |
| mi manca qualcosa | [richiesta di una funzione](https://github.com/SenseiIssei/Caruspex/issues/new?template=feature-request.yml) |
| ho una domanda | [discussioni](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) |
| una falla di sicurezza | in privato, vedi [Sicurezza informatica](Security.md) |
| una domanda, o non hai un account GitHub | mail a [dev@senseiissei.dev](mailto:dev@senseiissei.dev) |

Vanno bene sia il tedesco sia l'inglese.

## Cosa aiuta di più

1. La versione di Caruspex e del tuo sistema.
2. Marca, modello, anno e motore dell'auto.
3. L'adattatore, con il nome stampato sopra.
4. Cosa hai fatto, cosa ti aspettavi e cosa è successo.
5. Una [registrazione](Reports-and-recordings.md#recordings) creata con **Condividi registrazione**.

**Tutto quello che è su GitHub è pubblico.** Non pubblicare il VIN completo, la targa o il tuo nome.

Mi occupo di Caruspex da solo nel tempo libero. Leggo ogni segnalazione, ma non posso promettere quando ci arriverò.

<!-- en: 9d8f9f58 -->
# Auto VW e BMW meno recenti

Queste pagine sono per le auto precedenti alla diagnosi CAN. Si trovano in modalità Esperto sotto **Auto meno recenti
(K-Line)** e usano un cavo con un chip seriale invece di un ELM327. Funzionano su un computer, non su un telefono.

## VW, Audi, Seat e Skoda con un cavo KKL

Un cavo KKL (VAG 409.1) raggiunge tutte le centraline delle auto dal 1990 al 2004 circa. Caruspex parla KWP1281 e KWP2000 e
scopre da sé quale dei due usa la centralina.

| Pagina | Cosa fa |
|---|---|
| Primo test sull'auto | controlla passo per passo cavo e auto, legge soltanto, il posto migliore da cui iniziare |
| Centraline via KKL | scansione, errori, blocchi di misura |
| Corpo farfallato | impostazione di base della farfalla |
| Adattamento e test delle uscite | legge i canali di adattamento, esegue il test delle uscite |

### Preparare il cavo

1. Se puoi, prendi un cavo con un vero chip FTDI. I cloni più economici perdono byte.
2. Su Windows imposta il **timer di latenza** della porta a 1 ms: Gestione dispositivi, Porte, il tuo cavo, Impostazioni
   della porta, Avanzate.
3. Inseriscilo direttamente nel computer, senza hub USB, e chiudi gli altri programmi di diagnosi.
4. Provalo senza auto: `caruspex_cli kklcheck --port COM3`

### Cosa è limitato, e perché

- **Impostazione di base** della farfalla: solo via KWP1281, solo per il motore, solo i blocchi 060 e 098. Via KWP2000 e
  TP 2.0 è chiusa, perché non è documentato alcun modo sicuro. Per favore non usarla con questi protocolli nelle versioni
  precedenti alla 0.32.
- **Test delle uscite**: solo per motore (01), climatizzatore (08) ed elettronica centrale (09). Muove componenti veri,
  quindi resta chiuso per airbag, freni, sterzo e tutto il resto.
- **I canali di adattamento** si leggono soltanto. Un valore sbagliato nel canale sbagliato può mettere fuori uso un'auto.

Tutto ciò che muove un componente chiede prima. Parcheggia l'auto, motore spento, mani fuori dal vano motore.

## BMW serie E sulla linea K

Con un **cavo K+DCAN** in posizione linea K, la pagina **BMW tramite K-Line** interroga le centraline delle serie da E36 a E90
fino a marzo 2007 circa tramite DS2, KWP2000 e BMW-FAST. Una scansione dura circa mezzo minuto.

- Vengono mostrate le centraline con la loro identificazione e gli errori. BMW non pubblica testi per questi codici, quindi
  per lo più sono semplici numeri.
- La cancellazione è possibile dopo una domanda di conferma. Qui non esistono codifica, adattamento e test delle uscite.
- La posizione D-CAN del cavo non è supportata.

> Questa parte finora è stata testata solo con auto simulate, non su una BMW vera. Una [segnalazione](Reporting-a-problem.md) aiuta.

Per BMW e Mini dalla serie F in poi usa un cavo ENET o un ELM327, vedi [Centraline](Control-units.md).

Altro sui cavi: [KKL](https://senseiissei.github.io/Caruspex/en/kkl.html),
[K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html), [ENET](https://senseiissei.github.io/Caruspex/en/enet.html).

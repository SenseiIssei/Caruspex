<!-- en: de5d4a3d -->
# Risoluzione dei problemi

Prova prima l'[auto demo](Demo-car.md). Se funziona, Caruspex è a posto e il problema è tra il computer e l'auto.

## La lista di controllo veloce

1. Il quadro è **acceso**? Altrimenti la maggior parte delle centraline dorme.
2. L'adattatore è inserito fino in fondo? La sua luce si accende?
3. Un altro programma di diagnosi o un'app del telefono sta usando l'adattatore? Chiudilo.
4. Stacca l'adattatore, aspetta dieci secondi e reinseriscilo.
5. Prova l'altro ordine dei protocolli nelle [impostazioni](Settings.md#connection-and-measuring).

## L'adattatore non viene trovato

### Non compare nessuna porta

- Alcuni cavi servono solo per ricaricare. Provane un altro.
- Windows: apri Gestione dispositivi. Sotto **Porte (COM e LPT)** dovrebbe comparire l'adattatore. Se è sotto *Altri
  dispositivi*, manca il driver. FTDI e CH340 di solito arrivano da soli; per CP210x e PL2303 scaricalo dal produttore del chip.
- Linux: il tuo utente deve essere nel gruppo `dialout`, vedi [Installazione](Installation.md#linux).

### Bluetooth

- Gli adattatori Bluetooth LE non si abbinano nel sistema, si cercano soltanto in Caruspex. L'OBDLink CX e il
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) chiedono l'abbinamento quando ti colleghi.
- L'adattatore si collega ma non risponde: chiudi le altre app OBD. Su Android rimuovi l'abbinamento, inserisci di nuovo l'adattatore e
  abbinalo un'altra volta.
- Gli adattatori classici si abbinano prima nel sistema, il PIN di solito è `1234` o `0000`.
- Un adattatore parla con un solo dispositivo. Spegni il Bluetooth sul telefono che lo usava prima.
- iPhone: abbina prima l'OBDLink MX+ nelle impostazioni dell'iPhone, serve la versione di TestFlight. Altri adattatori con Bluetooth classico, come l'OBDLink LX, non possono funzionare, vedi
  [Telefoni e tablet](Phones-and-tablets.md#iphone-and-ipad).

### Wi-Fi

- Collegati prima alla rete dell'adattatore. Lì è normale che risulti "Nessuna connessione a internet".
- La maggior parte usa `192.168.0.10:35000`. Se lo lasci così, Caruspex prova anche altri indirizzi noti, ma solo nella rete in
  cui si trova il tuo dispositivo. Se il tuo ne ha uno diverso, digitalo.
- iPhone: consenti l'accesso alla rete locale. Android: resta nella rete anche se non ha internet.

## L'adattatore risponde, l'auto no

- Il quadro è acceso? Poi avvia il motore una volta: alcune auto rispondono solo così.
- È un'auto con OBD-II? Vedi [Veicoli e copertura](Vehicles-and-coverage.md).
- A un clone può mancare il protocollo della tua auto. La pagina **Adattatore** in modalità Esperto lo verifica.
- VW, Audi, Seat e Skoda precedenti al 2004 circa spesso richiedono un [cavo KKL](Older-VW-and-BMW-cars.md).
- È saltato il fusibile della presa diagnostica o dell'accendisigari? In quel caso non si accende neanche la luce
  dell'adattatore.

## Una chiavetta CAN dice che il bus è muto

- Il quadro è acceso? Un'auto che dorme non invia nulla.
- Molte auto più nuove non dicono nulla alla presa finché non vengono interrogate. Premi **Collega a 500 kbit/s**.
- Se hai scelto una velocità in bit e l'auto usa l'altra, Caruspex non invia nulla e indica quella giusta.

## Il collegamento si interrompe

- Via Bluetooth e Wi-Fi Caruspex prova a ricollegarsi da solo, ogni minuto dopo i primi quattro tentativi. Un pulsante lo
  interrompe.
- USB: niente hub, un altro cavo. Bluetooth e Wi-Fi: avvicina il computer.
- Aumenta **Pazienza con l'adattatore** nelle impostazioni per un clone lento.
- Quando si spegne il quadro, molte auto chiudono la comunicazione. È normale. Caruspex allora chiede sempre più di rado e
  smette dopo 15 minuti.

## Un cavo di rete non trova niente

- Dopo averlo inserito, aspetta fino a un minuto finché il computer ha un indirizzo che inizia con `169.254`.
- Un firewall può bloccare la ricerca. Digita l'indirizzo dell'auto, oppure consenti Caruspex nella rete locale.

## I valori in tempo reale sono lenti o mancano

- Spunta meno valori. Le auto sulla linea K ne gestiscono solo pochi al secondo.
- È l'auto a decidere quali valori dare. Quelli che non sono nell'elenco, non li offre.

## Il sistema rifiuta l'avvio

Windows e macOS avvisano perché i pacchetti non hanno un certificato a pagamento. Dove cliccare è spiegato in
[Installazione](Installation.md#windows).

## Non aiuta niente

Fai una registrazione e [segnala il problema](Reporting-a-problem.md).

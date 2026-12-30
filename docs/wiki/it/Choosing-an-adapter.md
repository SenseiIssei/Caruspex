<!-- en: 080778ad -->
# Scegliere un adattatore

L'adattatore è la spina tra la presa diagnostica dell'auto e il tuo computer o telefono. Quale va bene dipende dall'**auto** e
dal **dispositivo** che vuoi usare.

## La risposta breve

| La tua auto | Cosa va bene |
|---|---|
| Quasi qualsiasi auto: benzina dal 2001 e diesel dal 2004 in Europa, dal 1996 negli USA, [Giappone, Cina e Corea](Vehicles-and-coverage.md#japan-china-and-korea) qualche anno dopo | un adattatore **ELM327** via USB, Bluetooth o Wi-Fi, oppure un **OBDLink** |
| VW, Audi, Seat e Skoda dal 1990 al 2004 circa | un **cavo KKL** (VAG 409.1), meglio con chip FTDI: raggiunge tutte le centraline |
| BMW e Mini dalla serie F (2008 circa) | un adattatore ELM327, oppure un **cavo ENET** per tutte le centraline |
| BMW serie E, per le centraline sulla linea K | un **cavo K+DCAN** in posizione linea K, vedi [Auto VW e BMW meno recenti](Older-VW-and-BMW-cars.md) |
| Camion e autobus | un adattatore che conosce SAE J1939, o un'interfaccia CAN grezza |

| Il tuo dispositivo | Cosa funziona |
|---|---|
| Windows | tutto quello che c'è in questa pagina |
| Linux, macOS | tutto tranne J2534; su macOS meglio USB, Wi-Fi o Bluetooth LE |
| Android | Wi-Fi, Bluetooth classico, Bluetooth LE e adattatori USB con un cavo OTG; cavi KKL con un adattatore OTG solo in lettura (novità della 0.36, non ancora provato su un'auto), interfacce CAN ed ENET solo via Wi-Fi |
| iPhone, iPad | **solo adattatori Bluetooth LE e Wi-Fi**, anche interfacce CAN ed ENET via Wi-Fi, e l'OBDLink MX+ |

La tabella completa è in [Adattatori e sistemi](Adapters-and-systems.md).

## ELM327: USB, Bluetooth o Wi-Fi?

- **USB** è il più affidabile: niente abbinamento e niente radio. Prima scelta per un portatile.
- **Bluetooth LE** non richiede abbinamento ed è l'unico Bluetooth che un iPhone apre a tutte le app.
- **Bluetooth classico** è quello della maggior parte delle spine economiche. Si abbina una volta con un PIN, di solito `1234` o `0000`.
- **Wi-Fi** funziona ovunque senza driver, ma il dispositivo non ha internet mentre è nella rete dell'adattatore.

## Attenzione ai cloni

Molti adattatori economici dicono di essere la versione 1.5 o 2.1, ma conoscono solo i comandi di una molto più vecchia.
Spesso per il motore basta. Quando succede qualcosa di strano, la pagina **Adattatore** in modalità Esperto prova cosa sa
fare davvero il tuo: confronta ciò che l'adattatore *dichiara* con come *si comporta*. Caruspex non scrive mai nulla
nell'adattatore.

<img src="../screenshot-adapter.png" alt="Test dell'adattatore che confronta la versione dichiarata con quella reale" width="700">

## Quando conviene un OBDLink

Gli adattatori OBDLink hanno un chip STN che sa fare tutto quello che fa un ELM327 e anche di più. Con questo chip Caruspex
chiede fino a 24 valori in tempo reale in una volta invece di 6, e alcuni modelli raggiungono le reti di carrozzeria
aggiuntive di Ford (MS-CAN) e General Motors (SW-CAN).

> Su un iPhone la versione di TestFlight può usare l'**OBDLink MX+**, ma non è ancora stata provata con uno vero. L'**OBDLink LX non funziona con un iPhone in Caruspex**, perché usa il Bluetooth classico. L'OBDLink CX usa il Bluetooth LE.

## Cosa non funziona

- Le interfacce "HEX-USB" con firmware proprio: non lasciano passare la linea K.
- La modalità D-CAN dei cavi K+DCAN. Caruspex usa solo la modalità linea K di questi cavi.

Avanti: [Primo collegamento](First-connection.md).

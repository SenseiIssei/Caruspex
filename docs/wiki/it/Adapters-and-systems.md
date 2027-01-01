<!-- en: 9e3b9051 -->
# Adattatori e sistemi

## Cosa funziona e dove

| Adattatore | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 o OBDLink via USB | sì | sì | sì | sì, con un cavo OTG | no |
| Bluetooth LE | sì | sì | sì | sì | sì |
| Bluetooth classico | sì | sì | solo se macOS offre una porta seriale | sì | no |
| Wi-Fi | sì | sì | sì | sì | sì |
| Cavo KKL (linea K) | sì | sì | sì | solo lettura, con un cavo OTG | no |
| Cavo K+DCAN (linea K) | sì | sì | sì | no | no |
| Cavo ENET (BMW, Mini), DoIP | sì | sì | sì | no | no |
| Adattatore ENET con Wi-Fi proprio | sì | sì | sì | sì | sì |
| SLCAN e GVRET via USB | sì | sì | sì | no | no |
| SLCAN e GVRET via Wi-Fi | sì | sì | sì | sì | sì |
| Chiavette candleLight (CANable, CANtact) | sì, senza driver | come SocketCAN | sì, senza driver | no | no |
| SocketCAN | no | sì | no | no | no |
| J2534 PassThru | sì | no | no | no | no |
| Adattatore OpenDIAG (USB o Bluetooth LE) | sì | sì | sì | sì, con cavo OTG | solo Bluetooth LE |
| PEAK PCAN, Kvaser con il driver del produttore | sì | come SocketCAN | no | no | no |

"Sì" significa che Caruspex lo supporta. Cosa è stato davvero provato con un'auto è in [Auto testate](Tested-cars.md).

## Cosa sa fare ciascuno

| Adattatore | Motore (OBD-II) | Tutte le centraline | Vecchie auto del gruppo VW | Velocità |
|---|---|---|---|---|
| ELM327 | sì | la maggior parte delle auto dal 2008 circa | no | discreta |
| OBDLink (chip STN) | sì | sì, alcuni raggiungono anche le reti di carrozzeria di Ford e GM | no | buona |
| Cavo KKL | no | gruppo VW dal 1990 al 2004 circa | sì | lenta, come l'auto |
| ENET, DoIP | sì | sì | no | molto buona |
| Interfaccia CAN | sì | sì, anche VW TP 2.0 | solo tramite J2534 | molto buona |

## Configurare ogni tipo

Il sito web ha una pagina per ogni tipo, con driver, consigli e problemi tipici:

- [ELM327 via USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [via Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [via Wi-Fi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink e chip STN](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [Cavo KKL](https://senseiissei.github.io/Caruspex/en/kkl.html), [cavo K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET e candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Le chiavette CAN prima ascoltano

All'inizio le chiavette SLCAN, GVRET e candleLight ascoltano soltanto. Caruspex prende la velocità in bit che sente sul bus e
non invia nulla prima di conoscerla. Questo vale anche per i camion.

- Quando il bus è muto, la ricerca automatica non invia nulla e lo dice. Il pulsante **Collega a 500 kbit/s** interroga allora
  l'auto alla velocità di quasi tutte le auto.
- J2534, PCAN, Kvaser e SocketCAN qui non possono farlo. Si aprono alla velocità in bit che hai scelto.

## WiCAN e WiCAN PRO

Via Wi-Fi il WiCAN PRO funziona così com'è: collegati alla sua rete e lascia l'indirizzo in Caruspex com'è. Sul WiCAN il
protocollo nelle sue impostazioni deve essere `elm327`.

Il Bluetooth LE è spento su entrambi quando sono nuovi, e richiede più passaggi:

1. Accendi il Bluetooth nelle impostazioni dell'adattatore. Il WiCAN PRO richiede un tuo codice di accesso di sei cifre.
2. Sul WiCAN PRO aggiungi lì anche un collegamento tra il chip OBD e il Bluetooth.
3. Quando ti colleghi, il tuo dispositivo chiede le sei cifre. Senza, l'adattatore non risponde. Un WiCAN PRO accetta un nuovo
   dispositivo solo per cinque minuti dopo l'accensione del Bluetooth o la pressione del suo pulsante.

Su un iPhone e su un computer Caruspex aspetta queste cifre fino a 30 secondi. I passaggi vengono dal
[manuale del produttore](https://docs.meatpi.com/). Non l'ho provato con un WiCAN vero.

## Limiti noti

- **OBDLink MX+ su iPhone**: solo con la versione di TestFlight e non ancora provato con uno vero, vedi [Telefoni e tablet](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX su iPhone**: non è possibile. Usa il Bluetooth classico, che Apple apre solo agli adattatori approvati.
- **K+DCAN**: solo la modalità linea K, non la D-CAN.
- **CAN FD**: solo tramite SocketCAN, J2534 e candleLight.
- **candleLight, GVRET ed ENET via Wi-Fi**: provati solo con dispositivi simulati, non con quelli veri.
- **Cavo KKL su un telefono Android**: non ancora provato su un telefono né su un'auto, per questo legge soltanto.
- **J2534**: testato con un driver simulato, non ancora con un dispositivo vero.
- **OBDLink**: uno ha superato il test dell'adattatore. Le richieste raggruppate e le reti aggiuntive non sono ancora confermate su un'auto.
- **Più programmi insieme**: un adattatore ne serve uno solo. Chiudi gli altri programmi di diagnosi e le app del telefono.

<!-- en: 46830762 -->
# Adattatori e sistemi

## Cosa funziona e dove

| Adattatore | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 o OBDLink via USB | sì | sì | sì | sì, con un cavo OTG | no |
| Bluetooth LE | sì | sì | sì | sì | sì |
| Bluetooth classico | sì | sì | solo se macOS offre una porta seriale | sì | no |
| Wi-Fi | sì | sì | sì | sì | sì |
| Cavo KKL e K+DCAN (linea K) | sì | sì | sì | no | no |
| Cavo ENET (BMW, Mini), DoIP | sì | sì | sì | no | no |
| Chiavette SLCAN | sì | sì | sì | no | no |
| SocketCAN | no | sì | no | no | no |
| J2534 PassThru | sì | no | no | no | no |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Limiti noti

- **OBDLink MX+ e LX su iPhone**: non è possibile. Usano il Bluetooth classico, che Apple apre solo ai produttori approvati.
- **K+DCAN**: solo la modalità linea K, non la D-CAN.
- **CAN FD**: solo tramite SocketCAN e J2534.
- **J2534**: testato con un driver simulato, non ancora con un dispositivo vero.
- **OBDLink**: uno ha superato il test dell'adattatore. Le richieste raggruppate e le reti aggiuntive non sono ancora confermate su un'auto.
- **Più programmi insieme**: un adattatore ne serve uno solo. Chiudi gli altri programmi di diagnosi e le app del telefono.

<!-- en: bf9a6848 -->
# Telefoni e tablet

L'app per telefono è lo stesso programma del computer, con un'impaginazione per schermi piccoli. L'app Android ha letto alcune auto vere
tramite Bluetooth, vedi [Auto provate](Tested-cars.md). L'app iPhone finora si è collegata a **una sola auto vera**, tramite Bluetooth LE. Quindi
ogni segnalazione aiuta.

## Android

Richiede Android 8 o successivo su un dispositivo ARM a 64 bit. Installala come descritto in [Installazione](Installation.md#android).

| Funziona | Non funziona |
|---|---|
| Wi-Fi, Bluetooth classico, Bluetooth LE | interfacce CAN sulla presa USB |
| adattatori USB con un cavo OTG (FTDI, CH340, CP210x, PL2303) | cavi di rete (ENET, DoIP) |
| cavi KKL con un adattatore OTG, solo in lettura (novità della 0.36, non ancora provato su un'auto) | cavi K+DCAN per BMW |
| interfacce CAN (SLCAN, GVRET) e adattatori ENET con Wi-Fi proprio | misurare in secondo piano, con due eccezioni, vedi sotto |
| auto demo e registrazioni | |

- **Autorizzazione**: Android 12 e successivi chiedono l'accesso ai *dispositivi nelle vicinanze*. Senza, non si può
  raggiungere nessun adattatore Bluetooth. Se hai rifiutato, consentilo nelle impostazioni Android dell'app.
- **Posizione**: fino ad Android 11 il sistema mostra i nuovi dispositivi Bluetooth solo se l'app può usare la posizione e la
  posizione è attiva. Caruspex non legge dove ti trovi. Gli adattatori già abbinati funzionano anche senza.
- **Gli adattatori Wi-Fi** non hanno internet. Se Android chiede se restare collegato, rispondi di sì.
- **In secondo piano**: un [computer di viaggio](Live-values.md#more-measuring-pages) avviato e la
  [calibrazione](Garage-and-backup.md#calibration) continuano quando passi a un'altra app o spegni lo schermo. Una notifica
  silenziosa lo mostra. Tutte le altre pagine si fermano. **Continua a funzionare in background** nelle impostazioni lo disattiva.
- **File**: registrazioni e registri sono nella cartella documenti dell'app. I rapporti sono pagine HTML.
- **Aggiornamenti**: l'app segnala che c'è una nuova versione e il browser scarica l'APK; aprilo per installarla.

Le interfacce CAN ed ENET via Wi-Fi finora sono state provate solo con dispositivi simulati, su Android e sull'iPhone.

## iPhone e iPad

L'app è in test tramite [TestFlight](https://testflight.apple.com/join/R3R5avF2) e **non è ancora nell'App Store**.

| Funziona | Non funziona |
|---|---|
| adattatori Bluetooth LE, per esempio Vgate iCar Pro BLE, vLinker con LE, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite (questo confermato in un'auto) | Bluetooth classico: spine economiche con PIN, **OBDLink LX** |
| adattatori Wi-Fi | USB, cavi KKL e di rete, interfacce CAN con cavo |
| interfacce CAN (SLCAN, GVRET) e adattatori ENET con Wi-Fi proprio | |
| auto demo e registrazioni | |
| OBDLink MX+, non ancora provato con uno vero, vedi sotto | |

- iOS chiede una volta l'accesso al **Bluetooth** e una volta alla **rete locale**. Servono entrambi, a seconda dell'adattatore.
- **ENET via Wi-Fi**: digita l'indirizzo dell'auto. Su un iPhone un'app non può cercarlo nella rete.
- Non abbinare l'adattatore nelle impostazioni di iOS. Gli adattatori Bluetooth LE si trovano dall'interno dell'app. L'OBDLink CX
  e il [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) chiedono l'abbinamento quando ti colleghi.
- L'eccezione è l'**OBDLink MX+**: abbinalo prima nelle impostazioni dell'iPhone, alla voce Bluetooth, poi cercalo in Caruspex. La versione di TestFlight può usarlo, ma nessuno l'ha ancora provata con un vero MX+. I fork e le versioni compilate da te non possono usarlo: dovresti chiedere tu a OBDLink.
- I file sono nell'app File sotto "Su iPhone", "Caruspex".

## Aiutare con un test

C'è una scheda di test da cinque minuti per [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) e per
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).

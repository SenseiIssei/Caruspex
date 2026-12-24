<!-- en: 0dab13ce -->
# Telefoni e tablet

L'app per telefono è lo stesso programma del computer, con un'impaginazione per schermi piccoli. **Né l'app Android né quella
iPhone è ancora stata confermata con un adattatore vero in un'auto vera**, quindi ogni segnalazione aiuta.

## Android

Richiede Android 7 o successivo su un dispositivo ARM a 64 bit. Installala come descritto in [Installazione](Installation.md#android).

| Funziona | Non funziona |
|---|---|
| Wi-Fi, Bluetooth classico, Bluetooth LE | cavi KKL e interfacce CAN |
| adattatori USB con un cavo OTG (FTDI, CH340, CP210x, PL2303) | cavi di rete (ENET, DoIP) |
| auto demo e registrazioni | misurare in secondo piano |

- **Autorizzazione**: Android 12 e successivi chiedono l'accesso ai *dispositivi nelle vicinanze*. Senza, non si può
  raggiungere nessun adattatore Bluetooth. Se hai rifiutato, consentilo nelle impostazioni Android dell'app.
- **Posizione**: fino ad Android 11 il sistema mostra i nuovi dispositivi Bluetooth solo se l'app può usare la posizione e la
  posizione è attiva. Caruspex non legge dove ti trovi. Gli adattatori già abbinati funzionano anche senza.
- **Gli adattatori Wi-Fi** non hanno internet. Se Android chiede se restare collegato, rispondi di sì.
- **File**: registrazioni e registri sono nella cartella documenti dell'app. I rapporti sono pagine HTML.
- **Aggiornamenti**: l'app segnala che c'è una nuova versione e apre la pagina delle release.

## iPhone e iPad

L'app è in test tramite TestFlight e **non è ancora nell'App Store**.

| Funziona | Non funziona |
|---|---|
| adattatori Bluetooth LE, per esempio Vgate iCar Pro BLE, vLinker con LE, OBDLink CX, Veepeak BLE | Bluetooth classico: spine economiche con PIN, **OBDLink MX+ e LX** |
| adattatori Wi-Fi | USB, cavi KKL e di rete, interfacce CAN |
| auto demo e registrazioni | |

- iOS chiede una volta l'accesso al **Bluetooth** e una volta alla **rete locale**. Servono entrambi, a seconda dell'adattatore.
- Non abbinare l'adattatore nelle impostazioni di iOS. Gli adattatori Bluetooth LE si trovano dall'interno dell'app. Solo
  l'OBDLink CX chiede l'abbinamento.
- I file sono nell'app File sotto "Su iPhone", "Caruspex".

## Aiutare con un test

C'è una scheda di test da cinque minuti per [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) e per
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).

# Caruspex su iPhone e iPad

L'app è gratuita e in prova con TestFlight di Apple. Non è ancora nell'App Store.

[Partecipa su TestFlight](https://testflight.apple.com/join/R3R5avF2)

## Come averla

1. Installa [TestFlight](https://apps.apple.com/app/testflight/id899247664), l'app gratuita di Apple. Caruspex richiede iOS 15 o più recente.
2. Apri [l'invito](https://testflight.apple.com/join/R3R5avF2) sullo stesso dispositivo e installa Caruspex da lì.
3. Avvia Caruspex. L'auto demo integrata funziona senza adattatore.

Le nuove versioni arrivano con TestFlight. Ogni versione di prova funziona per 90 giorni.

## Quali adattatori vanno bene

| Funziona | Non funziona |
|---|---|
| Bluetooth LE, per esempio Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Bluetooth classico: spinotti economici con PIN, OBDLink LX |
| Adattatori Wi-Fi | Cavi USB, KKL e di rete |
| OBDLink MX+, non ancora provato con uno vero, vedi sotto | |

iOS chiede una volta il Bluetooth e una volta la rete locale. A seconda dell'adattatore, a Caruspex serve uno dei due.

Non abbinare l'adattatore nelle impostazioni di iOS, Caruspex lo trova da solo. Solo l'OBDLink CX e il WiCAN chiedono l'abbinamento.

L'eccezione è l'**OBDLink MX+**: abbinalo prima nelle impostazioni dell'iPhone, alla voce Bluetooth, poi cercalo in Caruspex. La versione di TestFlight può usarlo, ma nessuno l'ha ancora provata con un vero MX+. I fork e le versioni compilate da te non possono usarlo: dovresti chiedere tu a OBDLink.

Finora l'app si è collegata a una sola auto vera con un iPhone, via Bluetooth LE. Un [rapporto di prova](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) aiuta tutti, anche quando qualcosa non funziona.

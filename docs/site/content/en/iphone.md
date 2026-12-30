# Caruspex on iPhone and iPad

The app is free and in test through Apple's TestFlight. It is not in the App Store yet.

[Join on TestFlight](https://testflight.apple.com/join/R3R5avF2)

## How to get it

1. Install Apple's free app [TestFlight](https://apps.apple.com/app/testflight/id899247664). Caruspex needs iOS 15 or newer.
2. Open [the invitation](https://testflight.apple.com/join/R3R5avF2) on the same device and install Caruspex from there.
3. Start Caruspex. The built-in demo car works without an adapter.

New versions come through TestFlight. Each test version runs for 90 days.

## Which adapters work

| Works | Does not work |
|---|---|
| Bluetooth LE, for example Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Classic Bluetooth: cheap plugs with a PIN, OBDLink LX |
| Wi-Fi adapters | USB, KKL and network cables |
| OBDLink MX+, not tried with a real one yet, see below | |

iOS asks once for Bluetooth and once for the local network. Depending on the adapter, Caruspex needs one of them.

Do not pair the adapter in the iOS settings, Caruspex finds it by itself. Only the OBDLink CX and the WiCAN ask for pairing.

The exception is the **OBDLink MX+**: pair it in the iPhone settings under Bluetooth first, then search in Caruspex. The version from TestFlight can use it, but nobody has tried it with a real MX+ yet. Forks and versions you build yourself cannot use it, for those you would have to ask OBDLink yourself.

So far the app has connected to one real car on an iPhone, over Bluetooth LE. A [test report](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) helps everyone, even when something does not work.

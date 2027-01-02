# Phones and tablets

The phone app is the same program as on the computer, with a layout for small screens. The Android app has read a few real cars
over Bluetooth, see [Tested cars](Tested-cars.md). The iPhone app has connected to **one real car** so far, over Bluetooth LE. So
every report helps.

## Android

Needs Android 8 or newer on a 64-bit ARM device. Install it as described on [Installation](Installation.md#android).

| Works | Does not work |
|---|---|
| Wi-Fi, classic Bluetooth, Bluetooth LE | CAN interfaces on the USB socket |
| USB adapters on an OTG cable (FTDI, CH340, CP210x, PL2303) | network cables (ENET, DoIP) |
| KKL cables on an OTG adapter, reading only (new in 0.36, not tried on a car yet) | K+DCAN cables for BMW |
| CAN interfaces (SLCAN, GVRET) and ENET adapters that have their own Wi-Fi | measuring in the background, with two exceptions, see below |
| demo car and recordings | |

- **Permission**: Android 12 and newer ask for access to *nearby devices*. Without it no Bluetooth adapter can be reached.
  If you refused, allow it in the Android settings of the app.
- **Location**: up to Android 11 the system only shows new Bluetooth devices when the app may use the location and the
  location is on. Caruspex does not read where you are. Already paired adapters work without it.
- **Wi-Fi adapters** have no internet. If Android asks whether to stay connected, say yes.
- **In the background**: a started [trip computer](Live-values.md#more-measuring-pages) and the
  [calibration](Garage-and-backup.md#calibration) go on when you switch to another app or turn the screen off. A silent
  notification shows it. All other pages stop. **Keep running in the background** in the settings switches this off.
- **Files**: recordings and logs are in the app's own documents folder. Reports are HTML pages.
- **Updates**: the app shows that there is a new version, downloads it, checks its signature and lets Android ask whether to install it. The first time Android wants a switch turned on for that; without it the browser downloads the APK.

CAN interfaces and ENET over Wi-Fi are only tried against simulated devices so far, on Android and on the iPhone.

## iPhone and iPad

The app is in test through [TestFlight](https://testflight.apple.com/join/R3R5avF2) and **not in the App Store yet**.

| Works | Does not work |
|---|---|
| Bluetooth LE adapters, for example Vgate iCar Pro BLE, vLinker with LE, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite (this one confirmed in a car) | classic Bluetooth: cheap plugs with a PIN, **OBDLink LX** |
| Wi-Fi adapters | USB, KKL and network cables, CAN interfaces on a cable |
| CAN interfaces (SLCAN, GVRET) and ENET adapters that have their own Wi-Fi | |
| demo car and recordings | |
| OBDLink MX+, see below | |

- iOS asks once for **Bluetooth** and once for the **local network**. Both are needed, depending on the adapter.
- **ENET over Wi-Fi**: type in the address of the car. An app may not search the network for it on an iPhone.
- Do not pair the adapter in the iOS settings. Bluetooth LE adapters are found inside the app. The OBDLink CX and the
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) ask for pairing when you connect.
- The exception is the **OBDLink MX+**: pair it in the iPhone settings under Bluetooth first, then search in Caruspex. The version from TestFlight can use it, and a Ford F-150 was read with it on an iPhone. Forks and versions you build yourself cannot use it, for those you would have to ask OBDLink yourself.
- Files are in the Files app under "On My iPhone", "Caruspex".

## Helping with a test

There is a five-minute test sheet for [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) and for
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).

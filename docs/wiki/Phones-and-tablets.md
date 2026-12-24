# Phones and tablets

The phone app is the same program as on the computer, with a layout for small screens. **Neither the Android nor the iPhone
app has been confirmed with a real adapter in a real car yet**, so every report helps.

## Android

Needs Android 7 or newer on a 64-bit ARM device. Install it as described on [Installation](Installation.md#android).

| Works | Does not work |
|---|---|
| Wi-Fi, classic Bluetooth, Bluetooth LE | KKL cables and CAN interfaces |
| USB adapters on an OTG cable (FTDI, CH340, CP210x, PL2303) | network cables (ENET, DoIP) |
| demo car and recordings | measuring in the background |

- **Permission**: Android 12 and newer ask for access to *nearby devices*. Without it no Bluetooth adapter can be reached.
  If you refused, allow it in the Android settings of the app.
- **Location**: up to Android 11 the system only shows new Bluetooth devices when the app may use the location and the
  location is on. Caruspex does not read where you are. Already paired adapters work without it.
- **Wi-Fi adapters** have no internet. If Android asks whether to stay connected, say yes.
- **Files**: recordings and logs are in the app's own documents folder. Reports are HTML pages.
- **Updates**: the app shows that there is a new version and opens the releases page.

## iPhone and iPad

The app is in test through TestFlight and **not in the App Store yet**.

| Works | Does not work |
|---|---|
| Bluetooth LE adapters, for example Vgate iCar Pro BLE, vLinker with LE, OBDLink CX, Veepeak BLE | classic Bluetooth: cheap plugs with a PIN, **OBDLink MX+ and LX** |
| Wi-Fi adapters | USB, KKL and network cables, CAN interfaces |
| demo car and recordings | |

- iOS asks once for **Bluetooth** and once for the **local network**. Both are needed, depending on the adapter.
- Do not pair the adapter in the iOS settings. Bluetooth LE adapters are found inside the app. Only the OBDLink CX asks for
  pairing.
- Files are in the Files app under "On My iPhone", "Caruspex".

## Helping with a test

There is a five-minute test sheet for [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) and for
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).

# Caruspex on Android

The Android app is the same Tauri app as on the desktop: the Rust core in
`app/src-tauri` built as a library (`libcaruspex_app_lib.so`), the same web
interface, and a small Kotlin plugin for what only Android's Java side can
open. The Android Studio project lives in `app/src-tauri/gen/android` and is
kept in git, as Tauri recommends.

## What works

- **WLAN adapters** (ELM327 WiFi): plain TCP like on the desktop. While
  connected, the app binds its sockets to the WLAN, because a WLAN adapter
  has no internet and Android would otherwise send them out over mobile data.
- **CAN interfaces over Wi-Fi** (SLCAN, and GVRET as on the Macchina A0 or an
  ESP32RET board): "CAN interface", with the address of the board. The sockets
  are bound to the WLAN here too. Only tried against simulated boards, not with
  a real one.
- **ENET adapters with their own Wi-Fi** (BMW and Mini from the F series on):
  "ENET over Wi-Fi", after joining the network of the adapter. The same code as
  with the network cable on a computer. Not tried with a real adapter or car.
- **Demo car and recordings**: like on the desktop. A recording picked in the
  file dialog is copied into the app's cache and replayed from there.
- **Classic Bluetooth** (serial port profile, most cheap ELM327 dongles): the
  search of the Bluetooth choice lists the paired ones and, by their names,
  adapters in range that are not paired yet. Choosing one of those makes
  Android ask for its PIN (usually 1234 or 0000), once. Android 12 and newer ask for
  "nearby devices"; connecting and searching bring up that question by
  themselves and go on after the answer. After a second refusal Android asks
  no more, then the page has a button to the app's settings.
  Older versions need no question for paired devices; to find new ones they
  need the location, as below.
- **Bluetooth LE adapters** (Vgate iCar Pro BLE, vLinker, OBDLink CX, Veepeak
  BLE, other FFF0 and FFE0 dongles; the OBDLink MX+ and LX are classic
  Bluetooth): no pairing except for the OBDLink CX, where Android asks while
  Caruspex connects. The CX only accepts that during the first five minutes
  after it was plugged in. The search of the Bluetooth choice finds them,
  with signal strength and the serial service they advertise. Android 12 and
  newer need the same "nearby devices" as classic Bluetooth (the scan is
  declared `neverForLocation`).
  Android 8 to 11 only report LE devices when the app may use the location
  and the location is switched on; the page asks for it separately, paired
  classic adapters keep working without it.
- **USB adapters on an OTG cable** (FTDI, CH340, CP210x, PL2303, CDC) through
  [usb-serial-for-android](https://github.com/mik3y/usb-serial-for-android)
  (MIT). Android asks once per adapter whether Caruspex may use it.
- **Phone layout** from 360 px width: the sidebar becomes a menu, tables
  scroll, controls are large enough for fingers, the X-ray view turns with
  one finger and zooms with two.
- **Screen and back gesture**: the screen stays on while values are read
  (live values, driving mode, basic settings, the long checks), otherwise the
  phone's own timeout applies. The back gesture on the first page puts the app
  into the background and keeps the connection; Android may still end an app
  it does not show unless background collection is active. The strips behind
  the system bars have the colour of the interface, light or dark.
- **Running in the background**: while connected to a car and something
  needs the connection while the app is not on the screen, Caruspex starts a
  `connectedDevice` foreground service with a silent ongoing notification so
  the work continues when you switch apps or turn the screen off. Two things
  need it: automatic calibration collection of at least one curve, and a
  started trip computer, whose values (the `TRIP_PIDS` of the trip page) the
  worker reads whichever page is open. The service stays up while any of
  them needs it. The setting **Keep running in the background** in the
  connection settings controls the service and is on by default. The
  service starts while Caruspex is on screen (as Android 12+ requires) and
  stops when you disconnect, when nothing needs it any more, or when the
  setting is turned off. Android 13 and newer ask
  once for notification permission so the ongoing notification can be shown;
  if you decline, the service still runs as far as Android allows.
- **Files**: exports and backups go through the system file dialog; the
  report is saved as an HTML page (a phone has no hidden window to print a
  PDF from), which every browser there shows and prints. Log and recording
  files go into the app's own documents folder
  (`Android/data/dev.senseiissei.caruspex/files/Documents`, visible from a
  computer over USB).

### How Bluetooth LE works on the phone

btleplug (the desktop's Bluetooth LE library) would need its own Java
classes in the APK and a JNI start-up from the activity. Instead the Kotlin
plugin uses Android's `BluetoothLeScanner` and `BluetoothGatt` directly, the
same way it opens classic Bluetooth, and the Rust side keeps every decision:

1. `bleScan` listens for the given time and returns address, name, RSSI and
   the advertised service UUIDs. Nothing is sent.
   `ble_profile::advertised_profile` and `scan_score` turn that into the list
   (the name decides; every one of the serial services is also in lamps, toys
   or printers and only lifts a device a little).
2. `bleConnect` connects (`TRANSPORT_LE`, one more try after a quick error
   133), discovers the services and returns them with their property bits.
   Still nothing is written.
3. `ble_gatt::plan_channel` picks the channel with the same profiles as the
   desktop (`ble_profile.rs`) and refuses every device that is not
   recognised as an OBD adapter by its name. A refused device is disconnected without a single write.
4. Only then `bleSetup` asks for an MTU of 517, writes the CCC descriptor
   (notifications, or indications when the characteristic only indicates)
   and allows writes on that link. If Android shows its pairing question for
   that write, it waits up to 30 seconds for the answer.
5. `ble_gatt::GattTransport` is the `Transport` the ELM327 driver reads: it
   cuts every write to the agreed MTU minus 3 bytes, the Kotlin side waits
   for each write's callback before the next one, and notifications are
   collected in the same inbox as the bytes of a serial port.

The worker's connect job is the same as on the desktop (`Job::OpenBle`): LE
first, for a dual-mode adapter then classic as the second try. The logic of
steps 3 and 5 is tested on the desktop with fake links
(`crates/caruspex-link/src/ble_gatt.rs`, `tests/ble_gatt.rs`, the driver over
notifications of 20 bytes); the Kotlin side has not run on a phone yet.

## KKL cable on the USB socket

A KKL cable (VAG 409.1) on an OTG adapter reads the control units of older VW,
Audi, Seat and Skoda: identification, fault memory, measuring blocks and
adaptation channels. **Nobody has tried it on a car yet**, so it only reads for
now. The worker refuses everything else (`only_reads` in `worker/kkl.rs`), and
the pages leave out the buttons. TP 2.0 over a CAN interface on the Wi-Fi is
not affected.

- `caruspex_link::KLinePort` is what the K-line protocols need of a port. On the
  desktop that is a serial port of the system, on Android `android::KklPort`.
- The 5-baud wake-up address allows 10 ms per bit, and every call from Rust to
  Kotlin waits for the main thread. So `UsbLink.clockBreaks` in
  `AdapterPlugin.kt` runs the whole address by its own clock on a thread with
  high priority, drops the echo of the breaks and hands back the measured times.
- An FTDI chip gets a latency timer of 1 ms when the cable is opened, because
  KWP1281 answers every single byte.
- Pro mode, "First test on the car" measures all of this: echo, bit times, sync
  byte and the time until the reply. That report is what is needed first.

## Not yet

- **General measuring in the background**: calibration collection and a
  started trip computer keep the foreground service running while connected,
  but other live pages do not start it on their own when the app is not on
  the screen.
- **K+DCAN cables** for BMW: their page and choices are hidden on the phone,
  and where a car needs such a cable the app says that it works on a PC or Mac.
- **Writing over a KKL cable**, see below: no clearing, no output test, no basic
  settings.
- **CAN interfaces on the USB socket** of the phone, and **network cables**
  (ENET, DoIP) on a USB network adapter. Both have a way over Wi-Fi, see above.

## Updates inside the app

The update button loads the APK into the cache of the app, checks its
signature like on a computer (`app/src-tauri/src/update.rs`) and hands it to
the installer of Android, which asks the user. Nothing is loaded or opened
without a tap on the button, and not while a car is connected, because Android
closes the app to replace it. The file goes at the next start.

- **Permission:** `REQUEST_INSTALL_PACKAGES`. Android has it off until the user
  turns it on for Caruspex; the app explains that first and opens the page with
  the switch. Some versions of Android close the app when the switch changes,
  then the update window comes again at the next start.
- **Without it**, or when something fails, the browser loads the APK as before.
- **Source:** `android.json` of the newest release, `latest.json` with only the
  APK in it. The `Android release` job writes it after the APK is attached; until
  then the app says nothing about that version.
- **From a store** such as F-Droid the app neither looks for updates nor uses
  the permission. The store shows it all the same, because it is the same APK.

## Test sheet: phone and adapter in five minutes

Nothing on this page has been confirmed with a phone in a real car yet, so
every result helps, also "does not work". Needed: the car, an adapter, the
phone. Park, switch the ignition on, leave the engine off. The steps only read;
do not clear fault codes for this test.

1. Write down phone model, Android version, Caruspex version, and the name
   printed on the adapter.
2. Open Caruspex and start the demo car. Values move? Then close it again.
3. Plug in the adapter and switch the ignition on. In the Bluetooth choice
   (or WLAN, or USB) start the search. Is the adapter in the list, and after
   how many seconds?
4. Choose it. Does Android ask for a PIN or for pairing? Write down what was
   asked and what you entered.
5. Connected? Write down adapter version, protocol and voltage from the page,
   or the exact error message.
6. Read the fault codes. Did it finish, and how many control units answered?
7. Show four live values for a minute without touching the phone. Does the
   screen stay on, and do the values keep moving?
8. Pull the adapter out for ten seconds and put it back. What does Caruspex
   say, and how do you get connected again?
   Do this in the driving mode with music playing: does a voice say in your
   language that the connection is lost, and can you hear it?
9. Use the back gesture until the app disappears, wait ten seconds, open it
   again. Is it still connected?
10. Save the log file and open an issue at
    <https://github.com/SenseiIssei/Caruspex/issues> with the notes of steps 1
    to 9. The log can contain the VIN of the car: look through it and remove
    what you do not want to be public.

## Building

Needed: the Android SDK with the NDK, JDK 17 or 21 (Gradle does not run on
newer ones yet), Node and the Rust targets:

    rustup target add aarch64-linux-android x86_64-linux-android
    export ANDROID_HOME=~/Android/Sdk NDK_HOME=$ANDROID_HOME/ndk/<version>
    cd app
    npx tauri android build --debug --target aarch64 --apk   # phone
    npx tauri android build --debug --target x86_64 --apk    # emulator
    npx tauri android build --target aarch64 --apk           # release

The APK lands in
`app/src-tauri/gen/android/app/build/outputs/apk/<arch>/<debug|release>/`.

On Windows the Tauri CLI links the built library into `jniLibs` with a
symbolic link, which Windows only allows in developer mode. Without it, copy
`target/aarch64-linux-android/debug/libcaruspex_app_lib.so` to
`app/src-tauri/gen/android/app/src/main/jniLibs/arm64-v8a/` yourself after
the failed link step and run Gradle without its Rust task:

    cd app/src-tauri/gen/android
    gradlew assembleArm64Debug -x rustBuildArm64Debug -PtargetList=aarch64 -ParchList=arm64 -PabiList=arm64-v8a

`tools/android_release.sh` builds the release APK the way the CI and F-Droid
do, with the Rust version and the NDK it names.

## F-Droid

Not submitted yet. The recipe is `packaging/fdroid/dev.senseiissei.caruspex.yml`,
the texts and pictures of the store page are in `fastlane/metadata/android`.

F-Droid builds the app from source on its own server. When its APK is the same
as the one of the GitHub release, byte for byte, it publishes ours, with our
signature. Then both are the same app for a phone, and anybody can change from
one to the other without losing the garage. When they differ, F-Droid leaves
that version out. So:

- Both run `tools/android_release.sh`. It fixes the versions of Rust and the
  NDK and keeps the folders of the machine out of the program.
- The workflow `F-Droid` builds a commit both ways, in the image of F-Droid's
  build server for the second one, and compares. It runs for pull requests that
  touch the Android project, the script or the recipe, and by hand. Run it
  before a release after an update of Tauri, Vite or Gradle.
- A new NDK goes into the script and the recipe, and into the recipe at F-Droid.
  `tools/dist_manifests.py --check-templates` compares the first two.
- The app asks Android who installed it (`update::from_store`). When that was
  F-Droid, it neither looks for updates nor asks about them.

## CI and release signing

The `Android` job of `.github/workflows/build.yml` builds a release APK for
arm64 on every push. It is not a required check. Without signing secrets the
APK stays unsigned and is only kept as the build artifact `android-apk`.

On a version tag, when these repository secrets exist, the APK is signed and
attached to the GitHub release as `Caruspex-<version>-android-arm64.apk`, and
once more under the name that stays, `Caruspex-android-arm64.apk`. It also gets
the signature of the updater (`.sig`) and `android.json`, see above. The run
shows the fingerprint of the key, it has to be the same in every version:

| Secret | Content |
|---|---|
| `CARUSPEX_ANDROID_KEYSTORE` | the keystore file, base64 (`base64 -w0 caruspex-release.jks`) |
| `CARUSPEX_ANDROID_KEYSTORE_PASSWORD` | the password of the keystore |
| `CARUSPEX_ANDROID_KEY_ALIAS` | the alias of the key in it |
| `CARUSPEX_ANDROID_KEY_PASSWORD` | the password of the key |

The release key is made once by the owner and never committed, for example:

    keytool -genkeypair -v -keystore caruspex-release.jks -alias caruspex \
      -keyalg RSA -keysize 4096 -validity 10000

The secrets are checked before the build: a wrong password or alias stops the
job at once. The other packages of the release do not wait for it.

Keep the keystore and its passwords safe: every later version has to be
signed with the same key, or phones refuse to install it as an update.

Locally the same variables sign a release build:
`CARUSPEX_ANDROID_KEYSTORE_FILE` (path to the keystore) plus the three
others above.

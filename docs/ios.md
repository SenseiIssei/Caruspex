# Caruspex on iPhone and iPad

The iOS app is the same Tauri app as on the desktop: the Rust core in
`app/src-tauri` built as a library, and the same web interface in the
system's web view. Nothing of it has been tested with an iPhone in a car yet.

## What works, and what iOS does not allow

- **Bluetooth LE adapters** (Vgate iCar Pro BLE, vLinker with LE, OBDLink CX,
  Veepeak BLE and other FFF0, 18F0 and FFE0 dongles) through btleplug, which
  uses Apple's CoreBluetooth. No pairing except for the OBDLink CX. iOS asks
  once whether Caruspex may use Bluetooth.
- **Wi-Fi adapters** (ELM327 WiFi) over TCP like on the desktop. Join the
  adapter's Wi-Fi in the settings first. iOS asks once whether Caruspex may
  reach devices in the local network; without that yes the connection fails.
- **CAN interfaces over Wi-Fi** (SLCAN, and GVRET as on the Macchina A0 or an
  ESP32RET board): "CAN interface", with the address of the board. Only tried
  against simulated boards, not with a real one.
- **ENET adapters with their own Wi-Fi** (BMW and Mini from the F series on):
  "ENET over Wi-Fi". The address of the car has to be typed in, because iOS lets
  an app search a network only with a permission of Apple's. Not tried with a
  real adapter or car.
- **Demo car and recordings**, like on the desktop.
- **Files**: reports (as an HTML page), logs and recordings go into the app's
  own folder. The Files app shows it under "On My iPhone > Caruspex", from
  where they can be shared.
- **Screen**: it stays on while values are read (live values, driving mode,
  basic settings, the long checks), otherwise the phone's own timeout applies.
  The interface reaches behind the status bar and the home bar, in the light
  look too, and keeps its controls out of them.
- **Updates** come from TestFlight, later from the App Store. Installed from
  TestFlight, the app asks once whether it may look for new versions, like on
  the other systems. It then shows that there is one, and the button opens
  Caruspex in TestFlight, where it is installed. It reads `testflight.json` of
  the newest release, which is put there by hand once Apple has let the build
  through (below). Installed from the App Store it never looks
  (`from_testflight` in `app/src-tauri/src/ios.rs`).
- **The internet** is used for that, and when the user sends a problem report
  or the file of a whole check, always with Apple's own functions, see
  [problem-reports.md](problem-reports.md).

Not possible, because iOS gives apps no access to them:

- **Classic Bluetooth** (the cheap ELM327 dongles with a PIN, OBDLink LX,
  TOPDON CarPal, which shows up in the settings but not in the app),
  also not after pairing in the settings. The one exception are adapters whose
  maker is in Apple's MFi programme, like the OBDLink MX+, and only in an app
  that names their protocol and that the maker has registered with Apple. The
  app from TestFlight may use the MX+. Pair it in the settings under Bluetooth
  first, then search in Caruspex. A Ford F-150 was read with it on an iPhone
  (issue 713). The OBDLink LX stays impossible. The code for the MX+ is
  `crates/caruspex-link/src/accessory.rs`; the name of the protocol comes in
  when the app is signed for TestFlight (below). OBDLink wants that name kept
  private, so it never goes into the code, an issue or a log. A fork or a build
  of your own cannot use the MX+, its author would have to ask OBDLink. Such a
  build says so in the setup assistant and at the Bluetooth choice.
- **USB cables**: ELM327 with USB, KKL and K+DCAN cables, CAN interfaces with
  USB. For those with Wi-Fi see above.

## How it is built

- `crates/caruspex-link/src/no_serial.rs` takes the place of the `serialport`
  crate, which would link IOKit. That is not allowed in the App Store.
- `ureq` (HTTPS) is left out: a problem report and the question for a new
  version go out through Apple's `NSURLSession`
  (`app/src-tauri/src/url_session.rs`). So the app has no encryption of
  its own to declare.
- `.github/workflows/ios.yml` fails when one of these crates gets back into
  the app. It runs for changes to the Rust side only and is not a required
  check.
- `app/src-tauri/gen/apple` is the Xcode project. Change `project.yml`, never
  the `.xcodeproj` by hand, and run `xcodegen generate` in that folder on a
  Mac afterwards.
- Xcode links a static library, which `crate-type` in `app/src-tauri/Cargo.toml`
  leaves out: every desktop build would write one for nothing. The workflow
  puts it in before it builds. On your own Mac do the same and do not commit it:
  `crate-type = ["staticlib", "rlib"]`, then `npx tauri ios dev` in `app`.
- The workflow builds the app for the simulator, starts it there and prints
  what memory and CPU time it needs while nothing happens.
- The questions for Bluetooth and the local network come in 20 languages from
  `caruspex-app_iOS/*.lproj/InfoPlist.strings`. `PrivacyInfo.xcprivacy` says
  that the app collects crash data and other diagnostic data, not linked to the
  user and not for tracking: the reports a user sends. The entries in App Store
  Connect have to say the same.

## TestFlight

A version tag (`v1.2.3`) in this repository also sends the app to TestFlight.
Two jobs in `.github/workflows/ios.yml` do that: `ios` builds the app without
a signature and without any secret, `ios-testflight` signs the finished app and
uploads it. It builds nothing itself, so only Apple's tools run next to the key.
Without a key it says so and does nothing. Pull requests never reach it.

It needs the GitHub environment `app-store` (repository settings, Environments),
best limited to tags that match `v*`, with:

| Name | Kind | Value |
| --- | --- | --- |
| `APPLE_API_KEY_ID` | secret | ID of a team key from App Store Connect, Users and Access, Integrations |
| `APPLE_API_ISSUER` | secret | Issuer ID, above the list of keys |
| `APPLE_API_KEY_P8` | secret | The whole text of the `.p8` file, Apple offers it once |
| `APPLE_ACCESSORY_PROTOCOL` | secret, optional | The protocol of the OBDLink MX+, from its maker. With it the app may use the MX+, without it the app goes up as it is |
| `APPLE_TEAM_ID` | variable | Ten characters, from the membership page of the developer account |

- The key needs the role Admin: the signature is made with a certificate that
  Apple creates and keeps, so none has to be stored here.
- The first upload creates that certificate and a profile in the account.
- The build number is the version, and Apple takes every number only once. A
  second upload needs a new version.
- Up to 0.36 a second build with 100 more in the last place of its number could
  use the MX+, the last one is 0.36.100. Now there is one build. Its number has
  to be higher, so the version after 0.36.0 is 0.37.0 or later, not 0.36.1.
- After the upload Apple reads the app and answers by mail. The build checks
  what is known to be refused: a protected part of the phone without a text
  for it (the file chooser of Tauri can open the photo picker, Caruspex never
  does), or the old UIWebView.
- What TestFlight has goes to nobody by itself: testers are added in App
  Store Connect.
- When Apple has let the build through and testers can install it, run
  `py -I tools/testflight_out.py <version> --upload`. Only then does the app
  tell people about the new version.

## Test sheet: iPhone and adapter in five minutes

Needed: the car, a Bluetooth LE or Wi-Fi adapter, the iPhone. Park, switch the
ignition on, leave the engine off. The steps only read; do not clear fault
codes for this test.

1. Write down iPhone model, iOS version, Caruspex version, and the name
   printed on the adapter.
2. Open Caruspex and start the demo car. Values move? Then close it again.
3. Plug in the adapter and switch the ignition on. With Bluetooth start the
   search; with Wi-Fi join the adapter's Wi-Fi first.
4. Does iOS ask for Bluetooth or for the local network? Allow it, and write
   down what was asked. Is the adapter in the list, and after how many
   seconds?
5. Connected? Write down adapter version, protocol and voltage from the page,
   or the exact error message.
6. Read the fault codes. Did it finish, and how many control units answered?
7. Show four live values for a minute without touching the phone. Do they
   keep moving, and does the screen stay on?
8. Pull the adapter out for ten seconds and put it back. What does Caruspex
   say, and how do you get connected again?
   Do this in the driving mode with music playing: does a voice say in your
   language that the connection is lost, and can you hear it?
9. Go to the home screen, wait ten seconds, open Caruspex again. Is it still
   connected?
10. Save the log file and open an issue at
    <https://github.com/SenseiIssei/Caruspex/issues> with the notes of steps 1
    to 9. The log can contain the VIN of the car: look through it and remove
    what you do not want to be public.

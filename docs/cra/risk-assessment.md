# Cybersecurity risk assessment

Status: 23 December 2026, Caruspex 0.31. Structure after Article 13(2) and (3) of the Cyber Resilience Act
(Regulation (EU) 2024/2847): intended purpose, reasonably foreseeable use and misuse, operational environment,
assets, threats, measures, open gaps. Caruspex is currently outside the scope of the CRA ([scope.md](scope.md));
this document is kept anyway and updated with every change that adds a new way to an adapter, a file format, a
network request, something written to a car or a step in the release chain.

## Product and intended purpose

- **What**: a diagnostics program for cars, motorcycles and trucks. It reads fault codes, live values, readiness
  and control unit data through a diagnostic adapter, and explains them in plain words.
- **Parts**:
  - the desktop app `caruspex` (Windows x64, Linux x86_64, macOS arm64),
  - the command-line tool `caruspex_cli` for the same systems,
  - the 32-bit helper `caruspex-j2534-bridge` on Windows,
  - the Android app, an APK for arm64 on the releases page since 0.31,
  - the iPhone and iPad app, since 0.31 as a test through TestFlight, not in the App Store,
  - Caruspex Web, a prototype that runs in the browser from the documentation website (`docs/site/web`).
- **Users**: car owners and hobby mechanics on their own computer or phone; workshops in pro mode.
- **Operating environment**: an ordinary user account on a desktop system or a phone, without administrator
  rights at run time. No server, no account, no cloud. The car is connected through an adapter the user owns.
- **Expected time in use**: years; cars and adapters are kept a long time.
- **Reasonably foreseeable misuse**: clearing fault codes to hide defects before a sale, running output tests
  or basic settings while the car is moving, opening files from strangers (recordings, PID packs, 3D models),
  installing builds from unofficial sources.

## Assets

1. The integrity of the user's computer or phone (the program and its updater run with the user's rights).
2. The safety of the car: Caruspex can send requests that make a control unit do something (clearing codes,
   output tests, basic settings).
3. Personal data: VINs, odometer readings and the garage history, recordings, crash reports.
4. The release chain: the updater key, the Android key, the App Store Connect key, the GitHub account, the
   repository and its releases.
5. Availability of the diagnosis (a crash in the middle of a test should not leave the car in a test state).

## Threats, measures, gaps

| Threat | Existing measures | Gaps and next steps |
|---|---|---|
| **Malicious update.** Someone replaces a package or latest.json, or intercepts the download. | Packages are installed only when the minisign signature matches the public key compiled into the app (`app/src-tauri/src/update.rs`, `verify_file`); the private key is only a repository secret used by the release job. Downloads only over HTTPS and only from `https://github.com/SenseiIssei/Caruspex/releases/download/` (`allowed_download`); a file with a wrong signature is deleted. The signed file name has to be the download and carry the offered version (`check_signed_name`), so an older signed package cannot be offered as new. `tools/release_assets.py` checks the same before publishing. Only official builds look for updates (`official_build`). | latest.json itself is not signed: someone with control of the releases could withhold updates. |
| **A signing key is lost or leaked.** | The keys are only in GitHub secrets; workflows of pull requests from forks get none, and the jobs that use them run only for version tags in the main repository. What to do is in [incident.md](incident.md). | **Updater key**: the app knows exactly one public key. Without the private half no installation can be updated any more, and a new key only reaches users who download a new version by hand. A second key built into the app and kept offline would close this. The key has no password. **Android key**: Android takes an update only with the same key. Without it users have to uninstall the app, which removes its data. **Both** are repository secrets, open to every workflow in the repository; the Apple key is limited to version tags by its environment. |
| **Compromised release chain.** A pull request, a third-party action or a dependency reaches the secrets or the published files. | Workflows default to `contents: read`; pull requests from forks run without secrets; signing and publishing only run for version tags in the main repository (`.github/workflows/build.yml`, `.github/workflows/ios.yml`); checkout without persisted credentials. The iPhone app is built without any secret; the job that signs it checks nothing out and builds nothing. SHA256SUMS and GitHub build provenance (Sigstore) for the release files, SBOMs per platform. Dependabot for actions, Cargo, npm, pip and Gradle; RustSec and npm audit weekly (`.github/workflows/audit.yml`); CodeQL on pull requests and weekly. Every action is pinned by commit SHA, the Python packages by version and hash. main is protected, for administrators too: the checks on Linux, Windows and macOS have to pass. | What the packaging downloads at build time is not pinned by this repository: the AppImage tools the tauri bundler fetches, the WebView2 bootstrapper in `tools/package.sh`, Gradle packages (by version, without a hash). The system packages of the runners come from the signed Ubuntu archive in whatever version it has. Version tags have no protection rule. One person maintains the project, so nobody else reviews a change. |
| **Malicious file opened by the user** (replay recording, custom PID CSV, PID pack, 3D model, garage file). | No file format can contain code that is run. The parsers are covered by property tests with random input (`crates/caruspex-record/tests/fuzz.rs`, `crates/caruspex-protocols/tests/fuzz.rs`, `crates/caruspex-link/tests/fuzz.rs`, `crates/caruspex-net/tests/fuzz.rs`) and must not panic. Custom PID equations are evaluated by an own small interpreter (`crates/caruspex-record/src/custom_pids.rs`), not by a script engine. 3D models are limited to glTF and 512 MB (`app/src-tauri/src/commands.rs`). The interface has a strict content security policy without remote scripts (`app/src-tauri/tauri.conf.json`). | Recordings and CSV files are read completely into memory without a size limit: a huge file can exhaust memory (only the user's own session, no code execution). The garage and settings JSON are not covered by the property tests. |
| **The adapter and the car link.** A manipulated adapter or a control unit sends malformed answers; a request reaches the car that the user did not want. | Answers are parsed defensively and tested with random input (see above). Read-only by default: anything that makes the car do something needs a confirmation, and coding, adaptation writes, flashing, immobiliser and odometer functions are refused by design (`CONTRIBUTING.md`, safety rules; allow lists such as `request_allowed` in `crates/caruspex-protocols/src/bmw_kline.rs` and `session_request_allowed` in `crates/caruspex-protocols/src/uds.rs`). Timeouts from `caruspex_link::timing`. | The confirmation dialogs cannot know whether the car is moving. The user information warns against tests while driving ([user-information.md](user-information.md)). |
| **Bluetooth and Wi-Fi adapters**, on the computer and on the phone. Someone nearby connects to the adapter, listens in, or offers a device that looks like one. | Caruspex only connects to the adapter the user chose; the traffic is diagnostic data, no credentials. A Bluetooth LE device that is not recognised as an OBD adapter is disconnected without a single write (`crates/caruspex-link/src/ble_gatt.rs`). After a broken link Caruspex tries at most four times to reach the same adapter. On Android the sockets of a Wi-Fi adapter are bound to the Wi-Fi network. | Cheap adapters often have a known PIN (1234, 0000), none at all, or an open Wi-Fi network; Caruspex cannot fix that, and cannot tell a copy of an adapter from the real one, because it recognises them by name. Whoever shares the network can send to the car as well. The user information says to unplug the adapter after use. |
| **Network interfaces (ENET, DoIP, Wi-Fi adapters).** Traffic on a shared network. | Only local connections the user starts; ENET discovery is a UDP broadcast on the local network (`crates/caruspex-net/src/enet.rs`). Nothing is routed to the internet. | The protocols themselves (HSFZ, DoIP, ELM327 over TCP) have no authentication or encryption; they are meant for a direct cable or a private network. |
| **J2534 drivers.** A PassThru driver is a third-party DLL loaded into Caruspex or into the 32-bit bridge. | The Connect page offers the drivers their installers registered under `HKLM\SOFTWARE\PassThruSupport.04.04` (`crates/caruspex-net/src/j2534.rs`); any other DLL only when the user names it (`--can j2534:<driver.dll>`). The bridge pipe accepts one local client only (`crates/caruspex-j2534/src/bridge.rs`); the unsafe code is limited to that module and runs under AddressSanitizer in the CI. | A driver DLL runs with the user's rights; Caruspex cannot verify it. A driver that hangs in the bridge is ended after a time limit; one loaded into Caruspex itself (64-bit) can still hang the worker thread. The pipe uses the default access rights of Windows. |
| **Personal data leaves the device.** | No telemetry, no account. The only request to the internet is the update check: it runs after a yes, sends nothing but the program version, and does not exist in the iPhone app. Crash reports stay local and are only posted by the user; VINs, traffic bytes and the home folder are cut out (`app/src-tauri/src/crash.rs`). "Share recording" removes the last VIN digits, addresses and the time of day (`crates/caruspex-record/src/share.rs`). | Data at rest (garage, recordings) is not encrypted; it relies on the protection of the user account. A backup of the phone by its system (Google, iCloud) can contain the garage: the apps do not exclude it. TestFlight passes crash reports and feedback of testers on to the project (privacy page). |
| **Android app.** A changed copy, or another app on the phone. | Signed with the project's own key; the APK is attached to a release only when the signature is valid. Fingerprint in [SECURITY.md](../../SECURITY.md#checking-a-download). Permissions: Bluetooth, network, location only up to Android 11 for Bluetooth scanning (`app/src-tauri/gen/android/app/src/main/AndroidManifest.xml`). Only the start screen can be opened from outside; no unencrypted web traffic in release builds. | No updater in the app, it opens the releases page. Not tried on a real phone with an adapter yet. |
| **iPhone app.** | Apple signs and delivers it. The build fails when a crate for TLS or serial ports gets in (`.github/workflows/ios.yml`), so the app has no way to the internet of its own. The privacy manifest says that nothing is collected. The Apple key is limited to version tags. | The files users download elsewhere (checksums, provenance) do not exist here: users rely on Apple. |
| **Caruspex Web.** Someone changes the page, or the page sends data away. | Runs in the browser without a server; the content security policy allows connections to the website itself only (`docs/site/web/index.html`). The browser asks before a page may use a port or a Bluetooth device. | Whoever controls the website controls the page: there is no signature as for the packages. It is a prototype. |
| **Known vulnerabilities in dependencies.** | `tools/audit.py` (RustSec and npm audit) on dependency changes and weekly; Dependabot; SBOMs list every crate and npm package with its version and hash. Since 0.24 three updates followed an advisory (RUSTSEC-2026-0594, serde_json, glib). | No open vulnerability on 23 December 2026 in anything users install. Pillow, which only builds the website, has one without a fix (GHSA-rr9w-vmjp-9cg9); the function concerned is not used there. The audit does not look up Python and Android packages yet, only Dependabot does. Four unmaintained crates have an entry with a reason and an expiry of 20 May 2027 in `tools/audit_exceptions.toml`: `chrono` (not compiled) and `zvariant`, `zvariant_derive`, `zbus_names` (Linux, through tauri's plugins). |

## Planned, not in any release

These two are being worked on. The rows say what they have to meet; whoever adds the feature replaces the row
with what is really there, in the same pull request.

| Threat | What has to be in place | What will remain |
|---|---|---|
| **Anonymous problem reports** (planned). A report carries personal data, the receiver is attacked or flooded, or a wrong receiver answers. | Off until the user sends a report or switches it on, and never a condition for using Caruspex. The exact text is shown before it goes out. VINs and other identifying data are removed before a report is put into the queue. HTTPS to one fixed address, no key in the app. The queue is small and is deleted with the other data. The answer of the server is foreign input: limited in size, shown as text only. The receiver limits size and rate, stores no IP address, shows reports only to the maintainer and deletes them after a fixed time. On the iPhone Apple's own functions send it. | The server sees the IP address while a report is sent, like any website. Free text can contain anything the user types. |
| **Writing to the car** (planned: service reset and similar). A wrong value, the wrong car, an interrupted write, a request from elsewhere. | A fixed list of permitted operations in the driver, not in the interface; everything else is refused, and a test proves it. Off by default, one confirmation per operation. Only for a car that was recognised with certainty, standing, with enough voltage. The old value is read and saved first, the new one read back. A saved value counts as foreign input when it is written back. A record of every operation on the device. Never over a network, never automatic. Odometer, immobiliser, airbag, brakes, steering, emission control and flashing stay excluded. | A control unit can behave differently from its documentation. An adapter without protection lets others on the same link talk to the car. |

## Requirements of Annex I part I point 2 that do not apply

- **(d) access control, authentication**: Caruspex has no users, roles or remote access; it runs inside the user's
  account and uses the protection of the operating system. This changes with a receiver for problem reports.
- **(e) encryption at rest**: the stored data is the user's own diagnostic history on their own device; encryption
  is left to the operating system (disk encryption). The only data in transit over the internet (update check
  and download) uses HTTPS.
- **(l) recording of internal activity**: there is no security-relevant internal activity beyond the update; the
  optional log file records the adapter traffic when the user switches it on. Writing to the car would need a record.

The full mapping is in [requirements.md](requirements.md).

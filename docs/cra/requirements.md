# Essential requirements: how Caruspex meets them

Status: 1 January 2027, Caruspex 0.42. Mapping of Annex I of the Cyber Resilience Act (Regulation (EU)
2024/2847) to the code and the processes of Caruspex. Caruspex is currently outside the scope of the CRA
([scope.md](scope.md)); the table shows what is in place and what a manufacturer would still have to add.
Legend: **met**, **partly**, **open**, **n/a** (not applicable, with the reason in
[risk-assessment.md](risk-assessment.md)).

## Annex I part I: properties of the product

| Point | Requirement (short) | Status | How, where |
|---|---|---|---|
| 1 | Appropriate level of cybersecurity based on the risks | partly | Risk assessment in [risk-assessment.md](risk-assessment.md); its gaps are listed there. |
| 2(a) | No known exploitable vulnerabilities when made available | met | `tools/audit.py` (RustSec, npm audit, osv.dev for Python and Android) in `.github/workflows/audit.yml` on dependency changes and weekly; a version tag runs it again, and neither the release nor the upload to TestFlight starts while it fails. Accepted findings need a reason and an expiry (`tools/audit_exceptions.toml`); so do unmaintained or unsound crates that cannot be replaced yet (since 0.18). |
| 2(b) | Secure by default configuration, reset to the original state | met | Read only by default; what makes the car do something asks first, with the exceptions named in [risk-assessment.md](risk-assessment.md), and typed commands and imported lists only read (`crates/caruspex-link/src/guard.rs`, since 0.32); no network service is opened; the update check runs only after the user said yes once (since 0.18), the signature check always. Reset: "Delete all data" in the settings (since 0.32), which removes the garage too, or delete only the settings file (the button **Open storage location** shows it). |
| 2(c) | Security updates, automatic by default with opt-out, notification, postponing | partly | Signed updater (`app/src-tauri/src/update.rs`): the check asks once and only runs after a yes (since 0.18), then at start and every six hours, and shows the new version; installing is one click, "Install updates automatically" is **off** by default (`app/src-tauri/src/settings.rs`); both can be switched off; the user can postpone by not installing. A manufacturer would have to switch automatic installation of security updates on by default. On Android the same signature check, then the system asks; never automatic there. No updater for .deb installs (they get the release page); the iPhone app is updated by Apple. |
| 2(d) | Protection from unauthorised access | met | No users, no remote access; runs in the user's account. The one way in from another program, "AI reads along" (from 0.33 on), is off by default, never saved and ends with the app. It is a named pipe or a socket file that only the same user can open; the access rights are read back, and it stays closed when they are not as wanted (`crates/caruspex-local/`, `crates/caruspex-j2534/src/pipe_access.rs`). Other programs of the same user are not kept out, see [risk-assessment.md](risk-assessment.md). A second start of the app only brings the open window to the front; on Linux it rings at a socket in the runtime folder of the user, which takes no data (`app/src-tauri/src/first_window.rs`, since 0.36). The receiver for problem reports only takes reports; nothing can be read from it over the web. |
| 2(e) | Confidentiality of stored and transmitted data | partly | Internet traffic (update, problem reports, fuel prices) only over HTTPS; personal data minimised and removed from shared files (`crates/caruspex-record/src/share.rs`, `crates/caruspex-record/src/report.rs`, `app/src-tauri/src/crash.rs`). Reports that were sent lie on the project's server for at most 30 days. Data at rest relies on the operating system; a backup of the phone by its system can contain the garage. |
| 2(f) | Integrity of data, commands, programs, configuration; report corruption | partly | Updates checked (signature by one of two built-in keys, HTTPS, fixed download prefix). Settings and garage are written atomically (`write_atomically` in `app/src-tauri/src/settings.rs`); a garage file that cannot be read is kept as `garage.json.damaged` before the next save could overwrite it, with up to two older copies (`keep_damaged` in `app/src-tauri/src/garage.rs`) and the garage page tells the user where it is; since 0.37 a settings file or a list of own values that was there but could not be opened is not written over until it has been read again (`may_write` in `app/src-tauri/src/settings.rs`), and since 0.38 the window says when the garage or the settings could not be saved, and tries again; from 0.33 on a damaged settings file is kept the same way as `settings.json.damaged`, the defaults take its place and the window says so at the start (`replace_damaged` in `app/src-tauri/src/settings.rs`). The update manifest itself is not signed, but since 0.18 the app only accepts a package whose signed file name is the download and carries the offered version, so an old signed package cannot be offered as new (`check_signed_name` in `app/src-tauri/src/update.rs`, the same check in `tools/release_assets.py`). |
| 2(g) | Data minimisation | met | No telemetry; the update request and the one for the fuel prices carry only the version in the user agent, the country picked for the price is not sent; recordings only when started by the user; the last minutes of live values are kept in memory only, until the user saves them ([privacy page](../site/content/en/privacy.md)). A problem report or the file of a whole check goes out only when the user presses a button, is shown before and cleaned first (`app/src-tauri/src/problem/send.rs`). Besides the two requests above that is the only one the iPhone app makes; its build fails when a TLS crate gets in (`.github/workflows/ios.yml`). The MCP server (from 0.33 on) hands its answers to an AI program the user chose, with the VIN shortened and serial numbers left out by default (`crates/caruspex-mcp/src/clean.rs`); the privacy page says so. |
| 2(h) | Availability of essential functions, resilience | met | Parsers must not panic (property tests in `crates/*/tests/fuzz.rs`); one worker thread owns the connection and runs the jobs one after another, so a stop request always gets through (`docs/ARCHITECTURE.md`); crash reports on panic (`app/src-tauri/src/crash.rs`). A lost link to the adapter is noticed and set up again (since 0.30). |
| 2(i) | Minimise impact on other devices and networks | met | Timeouts and pauses that real control units need (`caruspex_link::timing`); no bus flooding; the ENET discovery is one broadcast. |
| 2(j) | Limit attack surfaces | met | No open ports, no remote code, strict content security policy, minimal Tauri capabilities (`app/src-tauri/capabilities/`), the bridge pipe takes one local client, from 0.33 on only of the same user. The MCP server talks over standard input and output only, limits the length of a message and the number of waiting calls, and takes no file paths from the AI (`crates/caruspex-mcp/src/rpc.rs`, `crates/caruspex-mcp/src/sources.rs`). While the user has switched on "AI reads along", the app listens on a local pipe or socket for eight reading tools by name; line length, time and calls per minute are limited (`crates/caruspex-mcp/src/app.rs`). |
| 2(k) | Exploitation mitigation | met | Rust (memory safe), `unsafe` only in the modules that need the operating system; those for Linux are tested under AddressSanitizer and Rust's undefined behaviour checks (`sanitizers` job in `.github/workflows/build.yml`; a release waits for it), the J2534 driver and its pipe are Windows only and are not; release builds with the platform defaults (ASLR, DEP/NX). |
| 2(l) | Recording of security-relevant activity, with opt-out | n/a | No security-relevant internal activity apart from updates, which are reported in the interface. What an AI reads over the app is shown while it happens, and the last 20 requests are kept in memory only, because they change nothing (`app/src-tauri/src/share.rs`). Optional log file of the adapter traffic. Every write to the car (so far the demo car only) keeps a record on the device: time, car, unit, old and new value, result. |
| 2(m) | Secure removal of all data and settings, secure transfer | partly | All data is in the settings folder and the Caruspex data folder (privacy page); uninstalling and deleting that folder removes everything ([user-information.md](user-information.md)). "Delete all data" in the settings removes the garage, the settings, the imported and kept values, those of the old Qt version (up to 0.8), the reports the app keeps and the records of writes to the car (`app/src-tauri/src/wipe.rs`); files the user saved stay, and what was sent is deleted on the server after at most 30 days, which the question before says. Garage export and import are plain files. |

## Annex I part II: vulnerability handling

| Point | Requirement (short) | Status | How, where |
|---|---|---|---|
| 1 | Identify components; SBOM in a common machine-readable format, at least top-level dependencies | met | CycloneDX 1.6 JSON per platform, every crate and npm package with version, purl, licence and hash, plus fonts and data sets (`tools/sbom.py`), attached to every release as `Caruspex-<version>-sbom-<platform>.cdx.json`. The files of the desktop systems cover the app and the command-line tool. The one for Android names the libraries of the Gradle file, not what those pull in themselves; there is one for the iPhone app too. |
| 2 | Remediate without delay, security updates separate from functionality updates where feasible | partly | Fixes go into a new release, delivered by the updater. There is no separate security-only update channel; a security fix can be released as a patch version on its own ([SECURITY.md](../../SECURITY.md)). |
| 3 | Effective and regular security tests and reviews | partly | Tests, clippy with `-D warnings`, property tests of the parsers, sanitizers, audit job, CodeQL on every pull request and weekly (set up in the repository settings; not for Kotlin and Swift). No external review or penetration test. |
| 4 | Publish fixed vulnerabilities with description, affected versions, impact, severity, remediation | met | GitHub security advisories, published with the fix ([SECURITY.md](../../SECURITY.md)). The first one came out on 23 December 2026, minutes after the release with the fix: [GHSA-g94c-j7cq-wx8r](https://github.com/SenseiIssei/Caruspex/security/advisories/GHSA-g94c-j7cq-wx8r), without a CVE id so far. |
| 5 | Coordinated vulnerability disclosure policy | met | [SECURITY.md](../../SECURITY.md): private reporting, response targets, disclosure timeline. |
| 6 | Facilitate sharing of vulnerability information, contact address | partly | GitHub private vulnerability reporting (on, checked on 23 December 2026). `security.txt` on the documentation website; `.github/workflows/pages.yml` fails without it. A manufacturer would also need a contact that is not only an automated form (Article 13(17)). |
| 7 | Secure distribution of updates, automatic for security updates where applicable | met | Signed packages, HTTPS, fixed download prefix, SHA256SUMS and build provenance for manual downloads. Automatic installation is opt-in (see part I 2(c)). |
| 8 | Disseminate security updates without delay, free of charge, with advisory messages | met | Free releases; the update dialog shows the change list; the advisory says what to do. |

## Supply chain in the release workflow

Every release on GitHub carries, next to the packages, `latest.json`, `android.json` and the `.sig` files the updater uses:

| File | What it is | Made by |
|---|---|---|
| `Caruspex-<version>-sbom-windows-x64.cdx.json`, `-linux-x86_64`, `-macos` | SBOM of the packages of that platform | `sbom` job, `tools/sbom.py` |
| `Caruspex-<version>-sbom-android-arm64.cdx.json` | SBOM of the APK (only when the APK is attached) | `sbom` job, attached by `android-release` |
| `SHA256SUMS` | SHA-256 of every file of the release (the APK lines are added when it is attached) | `release` job, `sha256sum` |
| `Caruspex-<version>-provenance.sigstore.json` | Sigstore bundle of the GitHub build provenance for the files of the `release` job; the APK has a bundle of its own, `Caruspex-<version>-provenance-android.sigstore.json` | `actions/attest-build-provenance` (pinned by commit SHA) |

These steps add files with new names only, run after the signing and after `latest.json` is written, and run
before `gh release create`, so a failure leaves no release instead of one without `latest.json`. Every action of
the workflows is pinned by commit SHA and the Python packages of the release job by version and hash
(`tools/requirements-release.txt`), so a moved tag cannot change what runs next to the signing key. How users check
a download is in [SECURITY.md](../../SECURITY.md#checking-a-download).

**The iPhone app** is not on the releases page. The CI builds it without a secret, a second job signs it and
sends it to TestFlight, and Apple signs what the user installs ([docs/ios.md](../ios.md)). Checksums and
provenance of our own would have nothing to be compared with.

**Looked at for release 0.36.0** on 28 December 2026: all 28 files in SHA256SUMS have the checksum GitHub shows, and
GitHub has a build provenance for each of them; the Build and iOS runs of the tag are green. No file was downloaded this time.

**Looked at for release 0.32.0** on 24 December 2026: for all 28 files in SHA256SUMS the checksum is the one GitHub
shows, and each of them is named in one of the two provenance bundles; both bundles verified, with the Windows setup,
a command-line archive, the APK and its SBOM; the APK signature is valid and its certificate is the one in
[SECURITY.md](../../SECURITY.md); the runs of the tag are green in all jobs.

**What the SBOMs cover**: the Rust crates of the workspace and of `Cargo.lock` that are compiled for that
platform (crates only needed at build time, such as proc macros and build scripts, with scope `excluded`;
test-only crates are left out), the npm packages of the interface bundle without the dev tools, the bundled fonts
and data sets. **Not covered**: libraries of the operating system (WebView2, WebKitGTK, WKWebView), the libraries
linuxdeploy copies into the AppImage, the Inno Setup installer stub, and the Gradle and AndroidX dependencies of
the APK.

**Checks**: `python tools/sbom.py --check` (in the `sbom` job of every push and pull request) builds every SBOM
twice, fails on any difference, and checks the CycloneDX rules the generator could break (component types,
purls, hash lengths, licence entries, unique references, dependency references). Validated against the official
CycloneDX 1.6 JSON schema with `cyclonedx-python-lib` 11.12 (`JsonStrictValidator`) on 21 November 2026; to
repeat it:

```bash
python -m venv .venv && .venv/bin/pip install "cyclonedx-python-lib[json-validation]==11.12.0"
python tools/sbom.py --out target/sbom
.venv/bin/python -c "import glob; from cyclonedx.schema import SchemaVersion; from cyclonedx.validation.json import JsonStrictValidator as V; v = V(SchemaVersion.V1_6); [print(p, v.validate_str(open(p).read()) or 'ok') for p in glob.glob('target/sbom/*.json')]"
```

What to do before and after every release: [release-checklist.md](release-checklist.md).

## Annex VII technical documentation: what exists

| Annex VII point | Where |
|---|---|
| 1 General description, intended purpose, versions, user information | [risk-assessment.md](risk-assessment.md), [user-information.md](user-information.md), `changelog/` |
| 2(a) Design and architecture | [docs/ARCHITECTURE.md](../ARCHITECTURE.md), `crates/README.md` |
| 2(b) Vulnerability handling, SBOM, CVD policy, contact, update distribution | [SECURITY.md](../../SECURITY.md), [incident.md](incident.md), this file, `app/src-tauri/src/update.rs` |
| 2(c) Production and monitoring processes | `.github/workflows/build.yml`, `.github/workflows/ios.yml`, `.github/workflows/audit.yml`, `tools/release.sh`, [release-checklist.md](release-checklist.md) |
| 3 Cybersecurity risk assessment | [risk-assessment.md](risk-assessment.md) |
| 4 Support period | [support.md](support.md) |
| 5 Standards applied | none; the solutions are described here |
| 6 Test reports | CI runs of each release (kept by GitHub for a limited time only) |
| 7 EU declaration of conformity | not drawn up: Caruspex is not placed on the market |

## Open points, by importance

`tools/check_cra.py` keeps this page honest: it runs in the CI on every pull request and fails when a document here
is missing or was last read more than ten minor versions ago, or when a check named above is gone, switched off or
may fail unnoticed.

1. **What the Android libraries pull in themselves** is neither in the SBOM nor in the audit: Gradle keeps no lock file
   here. Part II point 1 only asks for the top-level dependencies.
2. **Data on the phone**: the system's backup can contain the garage. The privacy page and the security page say so;
   the apps do not exclude it.
3. **Repository settings** that only the owner can change: a protection rule for version tags, and the updater and
   Android keys in an environment limited to them, like the Apple key.
4. If Caruspex is ever monetised: automatic security updates on by default, a non-automated contact, the
   manufacturer's name and address, EU declaration of conformity and CE marking on the download page, a support
   period with an end date and a notice in the app (Article 13(19)), keeping security updates available for 10
   years (Article 13(9)).

Decided: there is **no support period**. Caruspex is maintained on a best effort basis by one person in spare time,
without any promise; if maintenance stops, the repository will be archived and say so ([support.md](support.md)).

Done since the first version of this page: private vulnerability reporting and Dependabot security updates are on;
rollback protection in the updater, actions pinned by commit SHA and the unmaintained crates followed up (0.18);
gtk and glib renewed with tauri 2.13 (0.26). With 0.32: a release waits for the audit and the sanitizers, the build
compares the fingerprint of the Android key, SBOM of the iPhone app, `security.txt` reaches the website, the
updater knows a second key that is kept offline ([incident.md](incident.md)), "Delete all data" is in the settings,
the garage page tells about a damaged file, and typed commands and imported lists can only read. With 0.33: the
window tells about a damaged settings file, a single BMW unit on the K-line is cleared only when the last scan
found it, only the same user can open the pipe of the J2534 bridge, and every window that leads to a public issue
links to the private form for vulnerabilities. With 0.36: the Linux app no longer contains the D-Bus library with
RUSTSEC-2026-0724. With 0.37: a Bluetooth device with an unknown name is used only after a yes
and only when it answers like an adapter, and the log in the window and on the command line shows a shortened VIN and
no serial numbers. With 0.38: the window says when the garage or the settings could not be saved and tries again,
and the Android package can be rebuilt from source, byte for byte the same (the workflow "F-Droid" checks it). With 0.39: calibration data of a
sensor are stored without date, position or VIN and go away with "Delete all data", and on Android a silent
notification shows whenever Caruspex keeps the connection in the background.

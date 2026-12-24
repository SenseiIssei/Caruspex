# Release process

Only I, the maintainer, make releases. This page shows how, so that you know where the packages come from.

1. `bash tools/release.sh <version>` prepares a branch: version, change list in German and English, all checks, packages, a
   smoke test and new screenshots. It publishes nothing.
2. The branch becomes a pull request like any other.
3. After the merge I push the tag `v<version>`. Only a tag starts the release.
4. The CI builds the packages on Windows, Linux and macOS, installs each one and starts it.
5. The release job waits for the audit of the dependencies and the sanitizers. It checks the version, signs the update packages
   and publishes everything with checksums, build provenance and bills of materials.
6. The Android app is signed in a job of its own. The iPhone app goes to TestFlight.

Pull requests and forks never see a signing key.

## What users get from it

- The updater only accepts packages signed with one of the two keys built into the app.
- Everybody can check a file, see [Updates and verifying downloads](Updates-and-verifying-downloads.md).

The change lists of all versions are in [changelog](../../changelog), the checklist is in
[docs/cra/release-checklist.md](../cra/release-checklist.md).

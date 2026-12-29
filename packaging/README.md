# Packaging

| Folder | What it holds |
|---|---|
| `windows/` | The Inno Setup script of the Windows installer, built by `tools/package.sh` |
| `homebrew/` | The Homebrew cask (template) for a tap repository |
| `linux/` | Desktop file and AppStream metainfo with the app ID `dev.senseiissei.caruspex`, used by Flathub and Snap |
| `flathub/` | The Flatpak manifest (template) for Flathub |
| `snap/` | `snapcraft.yaml` (template) for the Snap Store |
| `fdroid/` | The build recipe (template) for F-Droid, and a script that tries it in the image of its build server |

The templates contain placeholders such as `@VERSION@` and `@SHA256_LINUX_DEB@`. They
are never submitted as they are: after a release has been published, fill them in with

```bash
py -I tools/dist_manifests.py 0.14.0
```

The script downloads `Caruspex-<version>-macos.dmg` and
`Caruspex-<version>-linux-amd64.deb` of the GitHub release `v<version>` (or takes them from a folder with
`--from dist`), computes their SHA-256, takes the date from the release's `latest.json` and the release
notes from `changelog/<version>.md`, and writes everything to `dist/manifests/<version>/`. The CI only
checks the templates offline (`--check-templates`).

Homebrew, Flathub and Snap install the same files as the release: the dmg for Homebrew, and
for Flathub and Snap the `.deb` built on Ubuntu 22.04. Only F-Droid builds from source.

Nothing in this folder has been submitted anywhere yet. Each step below is done by the owner by hand.
There is no winget package and none is planned: submitting one needs the Microsoft CLA, which the owner does not sign.

## Homebrew

The cask is meant for an own tap first (`homebrew/cask` itself wants notarised apps, see Phase 18 of docs/PLAN.md).

1. Create a public repository `SenseiIssei/homebrew-caruspex` on GitHub.
2. Copy `dist/manifests/<version>/homebrew/Casks/caruspex.rb` to `Casks/caruspex.rb` there and push.
3. Users install with `brew install --cask senseiissei/caruspex/caruspex`.
4. Before publishing: `brew audit --cask --new senseiissei/caruspex/caruspex` and `brew style` on the file.

The app is not notarised yet, so macOS asks on the first start (right click, "Open"). `auto_updates true`
tells Homebrew that the app updates itself.

## F-Droid

The recipe works from the first release on that has `tools/android_release.sh`, not for 0.37.0.
[docs/android.md](../docs/android.md#f-droid) says how the build works.

1. Run the workflow "F-Droid" for the release commit. It has to be green.
2. After the release: `git fetch --tags`, then `py -I tools/dist_manifests.py <version>`.
3. Fork [fdroid/fdroiddata](https://gitlab.com/fdroid/fdroiddata) on GitLab (needs an account there).
4. On a branch named `dev.senseiissei.caruspex`, add `dist/manifests/<version>/fdroid/dev.senseiissei.caruspex.yml`
   as `metadata/dev.senseiissei.caruspex.yml`.
5. Open a merge request with the template "App inclusion" and answer the questions of the reviewers.

Later versions need nothing: F-Droid looks for new tags by itself. Texts and pictures come from
`fastlane/metadata/android` of the tag.

## Flathub

1. Read the [submission guide](https://docs.flathub.org/docs/for-app-authors/submission) and fork
   [flathub/flathub](https://github.com/flathub/flathub).
2. On a branch from `new-pr`, add the three files from `dist/manifests/<version>/flathub/`.
3. Build and test locally on Linux:
   `flatpak run org.flatpak.Builder --force-clean --user --install --install-deps-from=flathub builddir dev.senseiissei.caruspex.yml`,
   then `flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest dev.senseiissei.caruspex.yml`
   and `flatpak run --command=flatpak-builder-lint org.flatpak.Builder repo repo`.
4. Open the pull request against `new-pr`. Flathub checks that the app ID belongs to the submitter: the
   domain written backwards in `dev.senseiissei.caruspex` has to be verified during the review. The ID
   stays as it is, the app already uses it for its settings and updates.
5. After acceptance Flathub creates the repository `flathub/dev.senseiissei.caruspex`; later versions are
   pull requests there (the `x-checker-data` entry lets Flathub's checker open them by itself).

Before submitting, check that the chosen `runtime-version` of `org.gnome.Platform` is still supported and
still contains WebKitGTK 4.1 (`libwebkit2gtk-4.1.so.0`). The permissions are explained in the manifest:
serial adapters need `--device=all`, Bluetooth `--allow=bluetooth` and BlueZ, SocketCAN `--allow=canbus`.
Inside Flatpak the app does not install updates itself; Flathub does that.

## Snap

1. Install snapcraft on Linux and log in: `snapcraft login`.
2. Reserve the name once: `snapcraft register caruspex`.
3. In `dist/manifests/<version>/snap/` run `snapcraft` (it builds in an LXD or Multipass machine), then
   test with `sudo snap install --dangerous caruspex_<version>_amd64.snap`.
4. Upload: `snapcraft upload --release=stable caruspex_<version>_amd64.snap`.

The interfaces `raw-usb` (serial adapters), `bluez` and `can-bus` are not connected automatically. Users
connect them once with `sudo snap connect caruspex:raw-usb` and so on, or the owner asks for automatic
connection in the [Snapcraft forum](https://forum.snapcraft.io/c/store-requests/19). Inside the snap the
app does not install updates itself; the Snap Store does that.

## What was checked locally

- `py -I tools/dist_manifests.py 0.39.0` against the published 0.39.0 release: hashes, dates and notes
  filled in, the hashes equal to the ones GitHub shows. The files the Flathub and Snap recipes take
  out of the .deb are at the paths they name.
- The desktop file and the metainfo are checked by the script for their required keys; `appstreamcli`,
  `desktop-file-validate`, `flatpak-builder` and `snapcraft` were not available on the machine where
  these files were written, so the Flathub and Snap builds have not run yet.

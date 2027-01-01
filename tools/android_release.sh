#!/usr/bin/env bash
# Builds the Android release APK for arm64. The Android job of build.yml and
# F-Droid (packaging/fdroid) both run this script: F-Droid only publishes the
# APK of the GitHub release, with its signature, when its own build comes out
# the same byte for byte. So everything that ends up in the APK is pinned
# here, and no path of the machine stays in it (docs/android.md).
#
#   tools/android_release.sh              with the Tauri CLI from npm
#   tools/android_release.sh --build-cli  builds the Tauri CLI from source
#
# CARUSPEX_ANDROID_TARGET=x86_64 builds for an emulator instead
# (.github/workflows/android-start.yml).
#
# Needs rustup, Node 20.19 or newer, JDK 21 and ANDROID_HOME. The NDK is taken
# from NDK_HOME, or installed with the sdkmanager.
set -euo pipefail

RUST=1.101.0
NDK=30.0.16248370 # the same number as `ndk:` in packaging/fdroid
target=${CARUSPEX_ANDROID_TARGET:-aarch64}

root=$(cd "$(dirname "$0")/.." && pwd -P)
android="$root/app/src-tauri/gen/android"
cd "$root"

rustup toolchain install "$RUST" --profile minimal --target "$target-linux-android"
export RUSTUP_TOOLCHAIN=$RUST

if ! grep -qs "^Pkg.Revision *= *$NDK$" "${NDK_HOME:-}/source.properties"; then
  NDK_HOME="$ANDROID_HOME/ndk/$NDK"
  if [ ! -d "$NDK_HOME" ]; then
    manager=$(command -v sdkmanager || find "$ANDROID_HOME/cmdline-tools" -name sdkmanager | sort -V | tail -n 1)
    # "yes" ends with an error once the sdkmanager has read enough.
    (yes || true) | "$manager" --install "ndk;$NDK" >/dev/null
  fi
fi
export NDK_HOME ANDROID_NDK_HOME=$NDK_HOME

npm --prefix app ci --no-audit --no-fund

if [ "${1:-}" = "--build-cli" ]; then
  version=$(node -p 'require("./app/node_modules/@tauri-apps/cli/package.json").version')
  cargo install tauri-cli --locked --version "$version" --root "$root/target/tauri-cli"
  # Gradle calls the CLI through "npm run tauri".
  rm -rf app/node_modules/@tauri-apps/cli app/node_modules/@tauri-apps/cli-* app/node_modules/.bin/tauri
  printf '#!/bin/sh\nexec "%s" tauri "$@"\n' "$root/target/tauri-cli/bin/cargo-tauri" > app/node_modules/.bin/tauri
  chmod +x app/node_modules/.bin/tauri
fi

# F-Droid removes the Gradle wrapper and brings its own.
if command -v gradlew-fdroid >/dev/null; then
  printf '#!/bin/sh\nexec gradlew-fdroid "$@"\n' > "$android/gradlew"
  chmod +x "$android/gradlew"
fi

# Panic messages and the C code of a few crates name their source files. A
# wrapper instead of RUSTFLAGS: those would replace the link flags of Tauri.
cargo_home=$(cd "${CARGO_HOME:-$HOME/.cargo}" && pwd -P)
mkdir -p "$root/target"
wrapper="$root/target/rustc-plain-paths"
printf '#!/bin/sh\nexec "$@" "--remap-path-prefix=%s=/cargo" "--remap-path-prefix=%s=/caruspex"\n' \
  "$cargo_home" "$root" > "$wrapper"
chmod +x "$wrapper"
export RUSTC_WRAPPER=$wrapper
export "CFLAGS_${target}_linux_android=-ffile-prefix-map=$cargo_home=/cargo -ffile-prefix-map=$root=/caruspex"

# This build looks for updates, unless a store installed it (update.rs).
export CARUSPEX_OFFICIAL_BUILD=1

cd app
npm run tauri -- android build --apk --target "$target"

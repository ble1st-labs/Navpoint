#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

export NAVPOINT_BUILD_VERSION="${NAVPOINT_BUILD_VERSION:-0.1.0-local}"
: "${ANDROID_SDK_ROOT:?ANDROID_SDK_ROOT muss auf das Android SDK zeigen}"
: "${ANDROID_NDK_ROOT:?ANDROID_NDK_ROOT muss auf das Android NDK zeigen}"

for tool in cargo cargo-ndk gradle keytool zipalign apksigner; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "Benötigtes Werkzeug fehlt: $tool" >&2
        exit 1
    fi
done

printf 'sdk.dir=%s\n' "$ANDROID_SDK_ROOT" > android/local.properties

cargo ndk -t arm64-v8a -P 31 \
    -o android/app/src/main/jniLibs \
    build --release -p navpoint --locked

gradle -p android --no-daemon --dependency-verification strict :app:assembleRelease

work="${RUNNER_TEMP:-$root/dist}/navpoint-apk"
mkdir -p "$work" "$root/dist"
rm -f "$work/debug.keystore" "$work/aligned.apk"

keytool -genkeypair -noprompt \
    -keystore "$work/debug.keystore" \
    -storepass android \
    -keypass android \
    -alias navpointdebug \
    -keyalg RSA \
    -keysize 2048 \
    -validity 3650 \
    -dname "CN=Navpoint Debug, OU=Navpoint, O=Navpoint, L=Unknown, ST=Unknown, C=US"

unsigned="android/app/build/outputs/apk/release/app-release-unsigned.apk"
apk="$root/dist/navpoint-${NAVPOINT_BUILD_VERSION}-arm64-v8a.apk"
rm -f "$apk" "$apk.sha256"

zipalign -f 4 "$unsigned" "$work/aligned.apk"
apksigner sign \
    --ks "$work/debug.keystore" \
    --ks-key-alias navpointdebug \
    --ks-pass pass:android \
    --key-pass pass:android \
    --out "$apk" \
    "$work/aligned.apk"
apksigner verify "$apk"
zipalign -c 4 "$apk"
(
    cd "$root/dist"
    sha256sum "$(basename "$apk")" > "$(basename "$apk").sha256"
)

printf '%s\n' "$apk"

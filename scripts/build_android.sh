#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
: "${ANDROID_HOME:?Set ANDROID_HOME to the Android SDK directory}"
: "${ANDROID_KEYSTORE_PASSWORD:?Set ANDROID_KEYSTORE_PASSWORD for release signing}"
export ANDROID_NDK="${ANDROID_NDK:-$ANDROID_HOME/ndk/${NDK_VERSION:-29.0.14206865}}"
tools="$ANDROID_HOME/build-tools/${ANDROID_BUILD_TOOLS:-35.0.1}"
keystore="${ANDROID_KEYSTORE:-$HOME/workspace/Keystore.jks}"
alias_name="${ANDROID_KEY_ALIAS:-key0}"
output="${1:-dist/NekoDash-android-arm64-v8a.apk}"
temporary=$(mktemp -d /tmp/nekodash-apk.XXXXXXXX)
trap 'rm -rf "$temporary"' EXIT

if [[ -n "${ANDROID_KEYSTORE_BASE64:-}" ]]; then
  keystore="$temporary/release.keystore"
  printf '%s' "$ANDROID_KEYSTORE_BASE64" | base64 --decode > "$keystore"
  unset ANDROID_KEYSTORE_BASE64
fi
# nsh takes one password. Preserve the signing key even for two-password JKS files.
if [[ "${ANDROID_KEY_PASSWORD:-$ANDROID_KEYSTORE_PASSWORD}" != "$ANDROID_KEYSTORE_PASSWORD" ]]; then
  keytool -importkeystore -noprompt -srckeystore "$keystore" -srcalias "$alias_name" \
    -srcstorepass:env ANDROID_KEYSTORE_PASSWORD -srckeypass:env ANDROID_KEY_PASSWORD \
    -destkeystore "$temporary/release.p12" -deststoretype PKCS12 \
    -deststorepass:env ANDROID_KEYSTORE_PASSWORD -destkeypass:env ANDROID_KEYSTORE_PASSWORD
  keystore="$temporary/release.p12"
fi
unset ANDROID_KEY_PASSWORD
export NSH_KEYSTORE_PASSWORD="$ANDROID_KEYSTORE_PASSWORD"
unset ANDROID_KEYSTORE_PASSWORD

python3 - <<'PY'
import json, tomllib
from pathlib import Path
version = tomllib.loads(Path('Cargo.toml').read_text())['package']['version']
manifest = json.loads(Path('nsh.json').read_text())
major, minor, patch = map(int, version.split('.'))
if manifest['version'] != version or manifest['build'] != (1 << 24) + (major << 16) + (minor << 8) + patch:
    raise SystemExit("Sync nsh.json version and build with Cargo.toml")
PY
cargo metadata --locked --no-deps --format-version 1 > /dev/null
nsh package --target android --abi arm64-v8a --keystore "$keystore" \
  --key-alias "$alias_name" -o target/nsh-apk
apk=target/nsh-apk/NekoDash.apk
"$tools/apksigner" verify --verbose "$apk"
"$tools/zipalign" -c -P 16 4 "$apk"
python3 scripts/check_android_alignment.py "$apk"
if [[ "$output" != "$apk" ]]; then
  mkdir -p "$(dirname "$output")"
  cp "$apk" "$output"
fi

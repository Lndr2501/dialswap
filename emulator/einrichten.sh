#!/usr/bin/env bash
# Richtet den Prüfstand ein: lädt Espressifs Emulator (geprüfte Version) und
# baut die virtuellen Bauteile und das Steuerprogramm. Mehrfach ausführbar.
set -euo pipefail
cd "$(dirname "$0")"
VERSION=1.6.0
SHA=702c6b3e10eeca2634c4a760cb7f03997a47cbf30c58fc155c95f7b610402dec
NAME=esp-emu-$VERSION-x86_64-unknown-linux-gnu
mkdir -p bin
if [ "$(bin/esp-emu --version 2>/dev/null | grep -o "$VERSION" | head -1)" != "$VERSION" ]; then
  t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
  curl -fsSL -o "$t/e.tgz" "https://github.com/espressif/esp-emulator/releases/download/v$VERSION/$NAME.tar.gz"
  echo "$SHA  $t/e.tgz" | sha256sum -c -
  tar -xzf "$t/e.tgz" -C "$t"
  install -m755 "$(find "$t" -type f -name esp-emu)" bin/esp-emu
fi
rustup target add wasm32-unknown-unknown >/dev/null 2>&1
cargo build --release --quiet
(cd teile && cargo build --release --quiet --target wasm32-unknown-unknown)
install -m755 target/release/labor bin/labor
install -m644 teile/target/wasm32-unknown-unknown/release/{supermini,waveshare28c}.wasm bin/
echo "fertig: $PWD/bin/labor"

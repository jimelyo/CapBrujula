#!/usr/bin/env bash
# Compila CapBrujula para iOS. Ejecutar en un Mac con Xcode instalado.
# Requisitos:
#   rustup target add aarch64-apple-ios aarch64-apple-ios-sim
#   cargo install cargo-mobile2
# Uso: ./scripts/build_ios.sh
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v cargo-mobile >/dev/null 2>&1 && ! cargo mob --version >/dev/null 2>&1; then
  echo "Instala cargo-mobile2: cargo install cargo-mobile2"
  exit 1
fi

# Genera el proyecto Xcode la primera vez
if [ ! -d "gen/apple" ]; then
  cargo mob init --name capbrujula --org com.capbrujula --ios 2>/dev/null || \
  cargo mobile init --name capbrujula --org com.capbrujula --ios
fi

cargo mob ios build --release 2>/dev/null || cargo mobile ios build --release

echo "Proyecto iOS en gen/apple (ábrelo con Xcode para firmar y ejecutar en tu dispositivo)."

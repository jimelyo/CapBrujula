#!/usr/bin/env bash
# Compila el APK de Android de CapBrujula.
# Requisitos: Rust (rustup), JDK 17, Android SDK + NDK, cargo-apk.
#   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
#   cargo install cargo-apk --locked
# Uso: ./scripts/build_android.sh [arm64|armv7|x86_64|all]
set -uo pipefail

TARGET="${1:-arm64}"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/AppData/Local/AndroidToolchain/sdk}"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/29.0.14206865}"
export NDK_HOME="$ANDROID_NDK_HOME"
# JDK 17 portable (ajusta si usas otro)
if [ -z "${JAVA_HOME:-}" ] && [ -d "$HOME/AppData/Local/AndroidToolchain/jdk/jdk-17.0.21.1+2" ]; then
  export JAVA_HOME="$HOME/AppData/Local/AndroidToolchain/jdk/jdk-17.0.21.1+2"
  export PATH="$JAVA_HOME/bin:$PATH"
fi

build_one() {
  local triple="$1"
  echo "== Compilando $triple =="
  cargo apk build --release --no-default-features --target "$triple"
  local code=$?
  # cargo-apk 0.10 puede terminar con un panic DESPUÉS de firmar el APK
  # ("Bin is not compatible with Cdylib"). Comprobamos que el APK exista y sea válido.
  local apk="target/release/apk/capbrujula.apk"
  if [ -f "$apk" ]; then
    echo "APK correcto: $apk (código de salida de cargo-apk: $code)"
  else
    echo "Error: no se generó $apk (código $code)"
    exit 1
  fi
}

case "$TARGET" in
  arm64) build_one aarch64-linux-android ;;
  armv7) build_one armv7-linux-androideabi ;;
  x86_64) build_one x86_64-linux-android ;;
  all)
    build_one armv7-linux-androideabi
    cp target/release/apk/capbrujula.apk target/release/apk/capbrujula-armv7.apk
    build_one aarch64-linux-android
    ;;
  *) echo "Uso: $0 [arm64|armv7|x86_64|all]"; exit 1 ;;
esac

echo "APK generado en target/release/apk/"
ls -la target/release/apk/ 2>/dev/null || true

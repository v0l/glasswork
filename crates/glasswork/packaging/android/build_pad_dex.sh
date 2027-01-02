#!/usr/bin/env bash
set -euo pipefail
SDK=${ANDROID_HOME:-$HOME/Android/Sdk}
OUT=${1:?usage: build_pad_dex.sh OUT_DIR}
JAR="$SDK"/platforms/android-34/android.jar
BT=$(ls -d "$SDK"/build-tools/* | sort -V | tail -1)
[ -f "$JAR" ] || { echo "no android.jar under $SDK" >&2; exit 1; }
[ -d "$BT" ] || { echo "no build-tools under $SDK" >&2; exit 1; }
command -v javac >/dev/null || { echo "javac not on PATH" >&2; exit 1; }
rm -rf "$OUT"
mkdir -p "$OUT/classes"
javac --release 17 -cp "$JAR" -d "$OUT/classes" \
    crates/glasswork/android/org/glasswork/pads/GlassworkActivity.java
mkdir -p "$OUT/dex"
"$BT"/d8 --lib "$JAR" --output "$OUT/dex" "$OUT/classes/org/glasswork/pads/GlassworkActivity.class"
cp "$OUT/dex/classes.dex" "$OUT/classes.dex"
rm -rf "$OUT/classes" "$OUT/dex"
echo "$OUT/classes.dex"

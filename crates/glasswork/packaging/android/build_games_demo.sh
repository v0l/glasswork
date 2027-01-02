#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../../.."
command -v java >/dev/null || { echo "java not on PATH, set JAVA_HOME" >&2; exit 1; }
export ANDROID_HOME=${ANDROID_HOME:-$HOME/Android/Sdk}
export ANDROID_NDK_HOME=${ANDROID_NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)}
GRADLE=${GRADLE:-gradle}
command -v "$GRADLE" >/dev/null || { echo "gradle not found, set GRADLE" >&2; exit 1; }
ABI=${ABI:-x86_64}
OUT=$(realpath -m "${OUT:-${TMPDIR:-/tmp}/android-out}")
PKG=crates/glasswork/packaging/android
rm -rf "$OUT"
mkdir -p "$OUT/jni"
cargo ndk --platform 26 -t "$ABI" -o "$OUT/jni" build -p glasswork_games_demo --example games_demo_android --release
[ -f "$OUT/jni/$ABI/libgames_demo_android.so" ] || { echo "cargo ndk did not produce libgames_demo_android.so" >&2; exit 1; }
CPP=$(find "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/sysroot/usr/lib/"$ABI"-linux-android -name 'libc++_shared.so' | head -1)
[ -f "$CPP" ] || { echo "libc++_shared.so not in $ANDROID_NDK_HOME sysroot" >&2; exit 1; }
cp "$CPP" "$OUT/jni/$ABI/"
"$GRADLE" -p "$PKG/games_demo" --no-daemon -q --project-cache-dir "$OUT/gradle-cache" \
    -PbuildOut="$OUT/gradle" -PjniLibs="$OUT/jni" assembleDebug
cp "$OUT/gradle/outputs/apk/debug/games_demo-debug.apk" "$OUT/games_demo.apk"
echo "$OUT/games_demo.apk"

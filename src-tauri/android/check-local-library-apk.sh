#!/usr/bin/env bash
# The JVM unit test alone misses code removed by release R8. Inspect the packaged DEX.
set -euo pipefail
sdk="${ANDROID_SDK_ROOT:-${ANDROID_HOME:?Android SDK is required}}"
analyzer="$sdk/cmdline-tools/latest/bin/apkanalyzer"
dex=$("$analyzer" dex packages --defined-only "${1:?Release APK path required}")
for signature in     'dev.psysonic.player.PsysonicLocalLibrary java.lang.String list(android.content.Context,java.lang.String)'     'dev.psysonic.player.PsysonicLocalLibrary int open(android.content.Context,java.lang.String,java.lang.String)'
do
    if ! grep -Fq "$signature" <<<"$dex"; then
        echo "Release APK missing JNI method: $signature" >&2
        exit 1
    fi
done
echo 'Release APK local-library JNI signatures retained'

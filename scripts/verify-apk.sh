#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tools="${ANDROID_HOME:?Set ANDROID_HOME}/build-tools/${BUILD_TOOLS_VERSION:-35.0.0}"
apk=android/app/build/outputs/apk/debug/app-debug.apk
"$tools/apksigner" verify --verbose "$apk"
permissions=$("$tools/aapt" dump permissions "$apk")
echo "$permissions"
if grep -Eq 'android[.]permission[.](INTERNET|SYSTEM_ALERT_WINDOW)' <<< "$permissions"; then exit 1; fi
"$tools/zipalign" -c -P 16 4 "$apk"
echo 'PASS zipalign -c -P 16 4'
for abi in arm64-v8a x86_64; do
    file="android/app/src/main/jniLibs/$abi/liblocker_android.so"
    unzip -p "$apk" "lib/$abi/liblocker_android.so" | cmp - "$file"
    readelf -lW "$file" | awk '$1=="LOAD" {count++; if ($NF!="0x4000") exit 1} END{if (!count) exit 1}'
    readelf -Ws "$file" | grep 'Java_org_rhk_locker_Native_call' >/dev/null
    echo "PASS $abi native bytes, JNI export and 16 KiB LOAD alignment"
done

#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
scripts/android-native.sh
cd android
./gradlew --no-daemon --offline :app:testDebugUnitTest :app:lintDebug :app:assembleDebug
cd ..
scripts/verify-apk.sh

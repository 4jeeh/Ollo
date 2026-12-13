#!/bin/sh
set -eu

cd "$(dirname "$0")/.."
if [ "$#" -eq 0 ]; then
    exec cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
        -o apps/android/app/src/main/jniLibs build --release -p ollo-ffi
elif [ "$#" -eq 1 ] && [ "$1" = --host ]; then
    exec cargo build -p ollo-ffi
fi
echo "Usage: $0 [--host]" >&2
exit 2

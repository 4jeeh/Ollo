[CmdletBinding()]
param([switch]$HostOnly)

$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath "$PSScriptRoot\.."
try {
    if ($HostOnly) {
        cargo build -p ollo-ffi
    } else {
        cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 `
            -o apps/android/app/src/main/jniLibs build --release -p ollo-ffi
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}

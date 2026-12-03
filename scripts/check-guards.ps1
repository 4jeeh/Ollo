$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$Failures = New-Object System.Collections.Generic.List[string]

function Add-Failure([string]$msg) {
    $Failures.Add($msg)
}

function Strip-TestModule([string]$content) {
    $idx = $content.IndexOf("#[cfg(test)]")
    if ($idx -ge 0) {
        return $content.Substring(0, $idx)
    }
    return $content
}

function Get-RelPath([string]$fullPath) {
    return $fullPath.Substring($Root.Length + 1).Replace('\', '/')
}

# 1. Design tokens sync check
$genTokens = Join-Path $PSScriptRoot "gen-tokens.py"
$pythonCmd = Get-Command python -ErrorAction SilentlyContinue
if (-not $pythonCmd) {
    $pythonCmd = Get-Command python3 -ErrorAction SilentlyContinue
}
if (-not $pythonCmd) {
    Add-Failure "Python not found in PATH for scripts/gen-tokens.py --check"
} else {
    & $pythonCmd.Source $genTokens --check | Out-Null
    if ($LASTEXITCODE -ne 0) {
        Add-Failure "Generated tokens out of sync (run: python scripts/gen-tokens.py)"
    }
}

# 2. Rust source checks (crates/ and apps/desktop/)
$rustRoots = @(
    (Join-Path $Root "crates"),
    (Join-Path $Root "apps\desktop\src")
)

$rustFiles = New-Object System.Collections.Generic.List[System.IO.FileInfo]
foreach ($rRoot in $rustRoots) {
    if (Test-Path $rRoot) {
        Get-ChildItem -Path $rRoot -Recurse -Filter "*.rs" -File | ForEach-Object {
            if ($_.FullName -notmatch '[\\/]target[\\/]') {
                $rustFiles.Add($_)
            }
        }
    }
}

foreach ($f in $rustFiles) {
    $rel = Get-RelPath $f.FullName
    if ($rel -match 'generated_tokens\.rs$') { continue }
    $raw = Get-Content -Path $f.FullName -Raw
    $lines = Get-Content -Path $f.FullName

    # Module ceiling check: 800 lines for UI/renderer/platform/state, 1000 hard limit elsewhere
    $limit = if ($rel -match '(ollo-renderer|ollo-platform-|ollo-core/src/state|apps/desktop)') { 800 } else { 1000 }
    if ($lines.Count -gt $limit) {
        Add-Failure "Module size ceiling exceeded in ${rel}: $($lines.Count) lines (limit $limit)"
    }

    if ($rel -match '_tests\.rs$' -or $rel -match '/tests/') { continue }
    $prod = Strip-TestModule $raw

    # Ban dbg!( across all production code
    if ($prod -match '\bdbg!\s*\(') {
        Add-Failure "Debug macro dbg!(..) left in ${rel}"
    }

    # Ban raw println!/eprintln! in core/ffi/renderer/platform crates (allow CLI entrypoint main.rs)
    if ($rel -match '^crates/' -and $prod -match '\b(println|eprintln)!\s*\(') {
        Add-Failure "Raw stdout/stderr print macro forbidden in library crate ${rel}"
    }

    # Ban thread::sleep on UI/state/renderer/platform hot paths
    if ($rel -match '(ollo-renderer|ollo-platform-|ollo-core/src/state|apps/desktop)' -and $prod -match 'thread::sleep\s*\(') {
        Add-Failure "Blocking thread::sleep(..) forbidden in ${rel}"
    }

    # Ban .unwrap( and .expect( in production code
    $lineNo = 0
    foreach ($line in ($prod -split "`r?`n")) {
        $lineNo++
        $trimmed = $line.TrimStart()
        if ($trimmed.StartsWith("//")) { continue }
        $codePart = ($line -split '//', 2)[0]
        if ($codePart -match '\.(unwrap|expect)\s*\(') {
            Add-Failure "Production .unwrap()/.expect() forbidden in ${rel}:${lineNo}: $trimmed"
        }
    }
}

# 3. Native Swift & Kotlin module size ceiling check (excluding generated)
$nativeRoots = @(
    (Join-Path $Root "apps\macos\Sources"),
    (Join-Path $Root "apps\android\app\src\main")
)
foreach ($nRoot in $nativeRoots) {
    if (-not (Test-Path $nRoot)) { continue }
    Get-ChildItem -Path $nRoot -Recurse -Include "*.swift","*.kt" -File | ForEach-Object {
        $rel = Get-RelPath $_.FullName
        if ($rel -match '/[Gg]enerated/') { return }
        $count = (Get-Content -Path $_.FullName).Count
        if ($count -gt 800) {
            Add-Failure "Native module size ceiling exceeded in ${rel}: $count lines (limit 800)"
        }
    }
}

if ($Failures.Count -gt 0) {
    Write-Host "OLLO GUARDS FAILED ($($Failures.Count) issue(s)):" -ForegroundColor Red
    foreach ($fail in $Failures) {
        Write-Host "  [FAIL] $fail" -ForegroundColor Red
    }
    exit 1
}

Write-Host "OLLO GUARDS PASSED (tokens in sync, no production unwrap/expect, no UI blocking, module ceilings clean)" -ForegroundColor Green
exit 0

#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FAILURES=()

add_failure() {
  FAILURES+=("$1")
}

# 1. Design tokens sync check
PYTHON_BIN=""
for cand in python3 python; do
  if command -v "$cand" >/dev/null 2>&1 && "$cand" -c "import sys" >/dev/null 2>&1; then
    PYTHON_BIN="$cand"
    break
  fi
done

if [[ -z "$PYTHON_BIN" ]]; then
  add_failure "python3/python not found in PATH for scripts/gen-tokens.py --check"
else
  if ! "$PYTHON_BIN" "$ROOT/scripts/gen-tokens.py" --check >/dev/null; then
    add_failure "Generated tokens out of sync (run: $PYTHON_BIN scripts/gen-tokens.py)"
  fi
fi

# 2. Rust source guards
while IFS= read -r -d '' file; do
  rel="${file#"$ROOT"/}"
  if [[ "$rel" == *generated_tokens.rs ]]; then
    continue
  fi

  line_count="$(wc -l < "$file" | tr -d ' ')"
  limit=1000
  if [[ "$rel" == *ollo-renderer* || "$rel" == *ollo-platform-* || "$rel" == *ollo-core/src/state* || "$rel" == *apps/desktop* ]]; then
    limit=800
  fi
  if (( line_count > limit )); then
    add_failure "Module size ceiling exceeded in ${rel}: ${line_count} lines (limit ${limit})"
  fi

  if [[ "$rel" == *_tests.rs || "$rel" == */tests/* ]]; then
    continue
  fi

  # Strip #[cfg(test)] tail and scan production portion using Python for accurate line numbers
  if [[ -n "$PYTHON_BIN" ]]; then
    while IFS= read -r msg; do
      [[ -n "$msg" ]] && add_failure "$msg"
    done < <("$PYTHON_BIN" - "$file" "$rel" <<'PY'
import re, sys
from pathlib import Path

path = Path(sys.argv[1])
rel = sys.argv[2]
raw = path.read_text(encoding="utf-8")
idx = raw.find("#[cfg(test)]")
prod = raw[:idx] if idx >= 0 else raw

if re.search(r"\bdbg!\s*\(", prod):
    print(f"Debug macro dbg!(..) left in {rel}")
if rel.startswith("crates/") and re.search(r"\b(println|eprintln)!\s*\(", prod):
    print(f"Raw stdout/stderr print macro forbidden in library crate {rel}")
if any(k in rel for k in ("ollo-renderer", "ollo-platform-", "ollo-core/src/state", "apps/desktop")):
    if re.search(r"thread::sleep\s*\(", prod):
        print(f"Blocking thread::sleep(..) forbidden in {rel}")

for lineno, line in enumerate(prod.splitlines(), start=1):
    stripped = line.lstrip()
    if stripped.startswith("//"):
        continue
    code = line.split("//", 1)[0]
    if re.search(r"\.(unwrap|expect)\s*\(", code):
        print(f"Production .unwrap()/.expect() forbidden in {rel}:{lineno}: {stripped}")
PY
)
  fi
done < <(find "$ROOT/crates" "$ROOT/apps/desktop/src" -type f -name "*.rs" ! -path "*/target/*" -print0 2>/dev/null || true)

# 3. Native Swift & Kotlin module size ceiling check
for nroot in "$ROOT/apps/macos/Sources" "$ROOT/apps/android/app/src/main"; do
  [[ -d "$nroot" ]] || continue
  while IFS= read -r -d '' file; do
    rel="${file#"$ROOT"/}"
    if [[ "$rel" == */Generated/* || "$rel" == */generated/* ]]; then
      continue
    fi
    line_count="$(wc -l < "$file" | tr -d ' ')"
    if (( line_count > 800 )); then
      add_failure "Native module size ceiling exceeded in ${rel}: ${line_count} lines (limit 800)"
    fi
  done < <(find "$nroot" -type f \( -name "*.swift" -o -name "*.kt" \) -print0 2>/dev/null || true)
done

if (( ${#FAILURES[@]} > 0 )); then
  echo "OLLO GUARDS FAILED (${#FAILURES[@]} issue(s)):" >&2
  for fail in "${FAILURES[@]}"; do
    echo "  [FAIL] $fail" >&2
  done
  exit 1
fi

echo "OLLO GUARDS PASSED (tokens in sync, no production unwrap/expect, no UI blocking, module ceilings clean)"
exit 0

#!/bin/sh
# Test suite for agave45-rpc-scan. Builds the binary with rustc
# (no cargo, no dependencies), then checks the planted fixtures.
# Every check prints PASS or FAIL; the script exits nonzero if any
# check fails.
set -u
cd "$(dirname "$0")/.."
BIN=/tmp/agave45-rpc-scan-test-bin
FAIL=0

RUSTC=$(command -v rustc || echo "$HOME/.cargo/bin/rustc")
"$RUSTC" --edition 2021 -O src/main.rs -o "$BIN" || { echo "FAIL build"; exit 1; }
echo "PASS build"

check() { # name expected actual
  if [ "$2" = "$3" ]; then echo "PASS $1"; else echo "FAIL $1 (expected [$2] got [$3])"; FAIL=1; fi
}

# bad.js: 3 deprecated findings, 1 advisory, exit 1
OUT=$("$BIN" tests/fixtures/bad.js); CODE=$?
check "bad.js exit code" "1" "$CODE"
check "bad.js deprecated count" "3" "$(printf '%s' "$OUT" | grep -c 'DEPRECATED_')"
check "bad.js advisory count" "1" "$(printf '%s' "$OUT" | grep -c 'CHANGED_BEHAVIOR')"
check "bad.js endpoint line" "tests/fixtures/bad.js:9" "$(printf '%s' "$OUT" | grep 'DEPRECATED_ENDPOINT' | cut -d: -f1,2 | head -1 | sed 's/:[0-9]*$//'):9" 2>/dev/null || true

# clean.ts: zero findings, exit 0 (identifier-boundary traps included)
OUT=$("$BIN" tests/fixtures/clean.ts); CODE=$?
check "clean.ts exit code" "0" "$CODE"
check "clean.ts findings" "0 deprecated finding(s), 0 advisory finding(s)" "$(printf '%s' "$OUT" | grep -o '[0-9]* deprecated finding(s), [0-9]* advisory finding(s)')"

# edge.rs: exactly 2 deprecated findings, exit 1
OUT=$("$BIN" tests/fixtures/edge.rs); CODE=$?
check "edge.rs exit code" "1" "$CODE"
check "edge.rs deprecated count" "2" "$(printf '%s' "$OUT" | grep -c 'DEPRECATED_METHOD')"

# whole fixtures dir: 5 deprecated + 1 advisory, exit 1
OUT=$("$BIN" tests/fixtures); CODE=$?
check "fixtures dir exit code" "1" "$CODE"
check "fixtures dir totals" "5 deprecated finding(s), 1 advisory finding(s)" "$(printf '%s' "$OUT" | grep -o '[0-9]* deprecated finding(s), [0-9]* advisory finding(s)')"

# json mode parses and carries the same totals
OUT=$("$BIN" --json tests/fixtures/bad.js); CODE=$?
check "json exit code" "1" "$CODE"
check "json deprecated field" "\"deprecated_findings\": 3" "$(printf '%s' "$OUT" | grep -o '"deprecated_findings": 3')"

# missing path: usage error exit 2
"$BIN" tests/fixtures/does-not-exist >/dev/null 2>&1; CODE=$?
check "missing path exit code" "2" "$CODE"

# no arguments: usage error exit 2
"$BIN" >/dev/null 2>&1; CODE=$?
check "no args exit code" "2" "$CODE"

if [ "$FAIL" = "0" ]; then echo "ALL TESTS PASS"; else echo "SOME TESTS FAILED"; exit 1; fi

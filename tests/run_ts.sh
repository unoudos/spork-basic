#!/bin/bash
# Genera TypeScript (y JavaScript) de cada ejemplo, lo ejecuta con bun (y node) y compara con los resultados esperados.
# Uso: tests/run_ts.sh [bin] [archivos...]
BIN=${1:-target/release/spk}; shift
if [ $# -gt 0 ]; then FILES=("$@"); else mapfile -t FILES < <(find example -name "*.sb" -not -path "*/lib/*" | sort); fi
T=$(mktemp -d); ok=0; skip=0; fail=0
for f in "${FILES[@]}"; do
  n=$(basename "$f" .sb); exp=tests/expected/$n.out
  [ -f "$exp" ] || continue
  case "$n" in errores|*_errores) continue;; esac
  if ! "$BIN" ts "$f" -o "$T/$n.ts" 2>"$T/$n.err"; then skip=$((skip+1)); echo "SKIP $n: $(head -1 "$T/$n.err" | cut -c1-90)"; continue; fi
  "$BIN" js "$f" -o "$T/$n.js" 2>/dev/null
  timeout 20 bun "$T/$n.ts" > "$T/$n.out" 2>&1
  if ! diff -q "$T/$n.out" "$exp" >/dev/null; then fail=$((fail+1)); echo "FAIL(ts) $n"; continue; fi
  timeout 20 node "$T/$n.js" > "$T/$n.jout" 2>&1
  if diff -q "$T/$n.jout" "$exp" >/dev/null; then ok=$((ok+1)); echo "ok   $n"; else fail=$((fail+1)); echo "FAIL(js) $n"; fi
done
echo "ok=$ok fail=$fail skip=$skip  (tmp: $T)"

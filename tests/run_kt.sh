#!/bin/bash
# Compila cada ejemplo a Kotlin, lo ejecuta y compara con los resultados esperados.
# Uso: tests/run_kt.sh [bin] [archivos...]
BIN=${1:-target/release/spk}; shift
KOTLINC=${KOTLINC:-/tmp/kt/kotlinc/bin/kotlinc}
if [ $# -gt 0 ]; then FILES=("$@"); else mapfile -t FILES < <(find example -name "*.sb" -not -path "*/lib/*" | sort); fi
T=$(mktemp -d); ok=0; skip=0; fail=0
for f in "${FILES[@]}"; do
  n=$(basename "$f" .sb); exp=tests/expected/$n.out
  [ -f "$exp" ] || continue
  case "$n" in errores|*_errores) continue;; esac
  if ! "$BIN" kt "$f" -o "$T/$n.kt" 2>"$T/$n.err"; then skip=$((skip+1)); echo "SKIP $n: $(head -1 "$T/$n.err" | cut -c1-90)"; continue; fi
  if ! "$KOTLINC" "$T/$n.kt" -include-runtime -d "$T/$n.jar" 2>"$T/$n.kerr"; then fail=$((fail+1)); echo "FAIL(kotlinc) $n: $(grep -m1 error "$T/$n.kerr" | cut -c1-140)"; continue; fi
  timeout 20 env -u JAVA_TOOL_OPTIONS -u _JAVA_OPTIONS java -jar "$T/$n.jar" > "$T/$n.out" 2>&1
  if diff -q "$T/$n.out" "$exp" >/dev/null; then ok=$((ok+1)); echo "ok   $n"; else fail=$((fail+1)); echo "FAIL $n"; fi
done
echo "ok=$ok fail=$fail skip=$skip  (tmp: $T)"

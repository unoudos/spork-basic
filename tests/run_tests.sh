#!/usr/bin/env bash
# Pruebas diferenciales de Spork-Basic: cada .sb se ejecuta con el intérprete (interp)
# y en modo automático (JIT con fallback) y se comparan salida y código de salida.
# Si existe tests/expected/<nombre>.out, se compara además con esa salida esperada.
#
# Uso:  tests/run_tests.sh [--update] [ruta/al/spk] [archivos.sb ...]
#   --update   guarda la salida actual como tests/expected/<nombre>.out
# Se saltan los programas con ventana (window/ui_/draw_), que necesitan la GUI.
cd "$(dirname "$0")/.." || exit 2
export SPORK_QUIET=1   # el aviso de "sin JIT" no está en la salida del intérprete
UPDATE=0; [ "$1" = "--update" ] && { UPDATE=1; shift; }
BIN="${1:-target/release/spk}"; [ $# -gt 0 ] && shift
[ -x "$BIN" ] || BIN="${BIN}.exe"
[ -x "$BIN" ] || { echo "No encuentro el binario (compila con cargo build --release)"; exit 2; }
FILES=("$@"); [ ${#FILES[@]} -eq 0 ] && mapfile -t FILES < <(find example -name "*.sb" -not -path "*/lib/*" -not -path "example/spk3d/*" -not -path "example/bench/*" | sort)
TMO=${SPORK_TEST_TIMEOUT:-20}
mkdir -p tests/expected
pass=0; fail=0; skip=0
for f in "${FILES[@]}"; do
  n=$(basename "$f" .sb)
  if grep -qE '\b(window|draw_[a-z_]+|ui_[a-z_]+|key_down|mouse_[xy]|play_sound[a-z_]*)\(|^[[:space:]]*(form|window)[[:space:]]+"' "$f"; then
    echo "SKIP $n (usa ventana)"; skip=$((skip+1)); continue
  fi
  case "$n" in errores|*_errores) mode=check;; *) mode=run;; esac
  if [ $mode = check ]; then
    timeout $TMO "$BIN" check "$f" >/tmp/sb_a.txt 2>&1; ea=$?; cp /tmp/sb_a.txt /tmp/sb_b.txt; eb=$ea
  else
    timeout $TMO "$BIN" interp "$f" >/tmp/sb_a.txt 2>&1; ea=$?
    timeout $TMO "$BIN" "$f"        >/tmp/sb_b.txt 2>&1; eb=$?
  fi
  ok=1; why=""; note=""
  if [ $ea -eq 124 ] && [ $eb -ne 124 ]; then
    # el intérprete es demasiado lento (típico de benchmarks para el JIT): se usa la salida del modo auto
    note=" (interp > ${TMO}s, se usa la salida auto)"; cp /tmp/sb_b.txt /tmp/sb_a.txt; ea=$eb
  fi
  if [ $ea -eq 124 ] || [ $eb -eq 124 ]; then ok=0; why="timeout (interp=$ea auto=$eb)"
  elif [ $ea -ne $eb ]; then ok=0; why="distinto código de salida (interp=$ea auto=$eb)"
  elif ! cmp -s /tmp/sb_a.txt /tmp/sb_b.txt; then ok=0; why="distinta salida interp/auto"; fi
  exp="tests/expected/$n.out"
  if [ $UPDATE -eq 1 ] && [ $ok -eq 1 ]; then cp /tmp/sb_a.txt "$exp"; fi
  if [ $ok -eq 1 ] && [ -f "$exp" ] && ! cmp -s /tmp/sb_a.txt "$exp"; then ok=0; why="difiere de tests/expected/$n.out"; fi
  if [ $ok -eq 1 ]; then echo "OK   $n$note"; pass=$((pass+1))
  else echo "FAIL $n: $why"; diff /tmp/sb_a.txt /tmp/sb_b.txt | head -6; fail=$((fail+1)); fi
done
echo "--- $pass ok, $fail fallos, $skip saltados"
[ $fail -eq 0 ]

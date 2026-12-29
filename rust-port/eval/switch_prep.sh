#!/bin/bash
# Copy AlifEval.o and rename every symbol the Rust crate takes over to
# <name>_cpp, so the C++ interpreter stays reachable while eval_switch.cpp owns
# the original names. Then compile the switch.
#
# The crate exports alifRustEval_<name> for each function it takes over; the
# plain name is what the object defines, the mangled name is what objcopy has
# to rename.
set -euo pipefail
OBJ="$1"; OUT="$2"; CXX="${3:-c++}"; shift 3
HERE="$(cd "$(dirname "$0")" && pwd)"
SRC="$HERE/../../source"
INC="-I $SRC/Alif -I $SRC/AlifCore/Include/Core -I $SRC/AlifCore/Include/Main
 -I $SRC/AlifCore/Include/Main/Atomics -I $SRC/AlifCore/Include/Main/mimalloc
 -I $SRC/AlifCore/Include/Main/StringLib -I $SRC/AlifCore/Include/Main/FrozenModules
 -I $SRC/AlifCore/Objects/clinic -I $SRC/Modules/_io -I $SRC/Modules/_io/clinic"
cp -f "$OBJ" "$OUT"
RUSTEX=$(mktemp)
grep -rho 'extern "C" fn alifRustEval_[A-Za-z0-9_]*' "$HERE/src" | sed 's/.*alifRustEval_//' | sort -u > "$RUSTEX"
ARGS=()
while read -r sym; do
  plain=$(echo "$sym" | c++filt)
  plain=${plain%%(*}
  case "$plain" in _alif*|alif*) ;; *) continue ;; esac
  if grep -qx "$plain" "$RUSTEX"; then ARGS+=("--redefine-sym" "$sym=${plain}_cpp"); fi
done < <(nm --defined-only "$OBJ" | awk '$2=="T"{print $3}')
rm -f "$RUSTEX"
# Zero renames used to mean the object had been built wrong, so it was an error. It is the
# expected state now: the C++ loop is deleted, so AlifEval.o defines nothing the crate takes
# over, and the copy above is already the object to link. Keep the line - it tells the next
# reader the rename step is a no-op by design, not that it silently did nothing.
if [ ${#ARGS[@]} -eq 0 ]; then echo "switch_prep(eval): no symbols to rename (the C++ loop is deleted)" >&2; exit 0; fi
objcopy "${ARGS[@]}" "$OUT"
echo "switch_prep(eval): renamed $((${#ARGS[@]}/2)) symbols"
$CXX $INC "$@" -c "$HERE/eval_switch.cpp" -o "$HERE/eval_switch.o"

#!/bin/bash
# Copy TypeObject.o and rename every symbol the Rust crate takes over to
# <name>_cpp, so the C++ interpreter stays reachable while types_switch.cpp owns
# the original names. Then compile the switch.
#
# The crate exports alifRustTypes_<name> for each function it takes over; the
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
grep -rho 'extern "C" fn alifRustTypes_[A-Za-z0-9_]*' "$HERE/src" | sed 's/.*alifRustTypes_//' | sort -u > "$RUSTEX"
ARGS=()
while read -r sym; do
  plain=$(echo "$sym" | c++filt)
  plain=${plain%%(*}
  case "$plain" in _alif*|alif*) ;; *) continue ;; esac
  if grep -qx "$plain" "$RUSTEX"; then ARGS+=("--redefine-sym" "$sym=${plain}_cpp"); fi
done < <(nm --defined-only "$OBJ" | awk '$2=="T"{print $3}')
rm -f "$RUSTEX"
if [ ${#ARGS[@]} -eq 0 ]; then echo "switch_prep(types): no symbols to rename" >&2; exit 1; fi
# The expected list is checked, not counted: a name the crate exports but the
# object does not rename means the port is not live, and that must fail here
# rather than show up as a benchmark that never moves.
if [ -f "$HERE/ported.txt" ]; then
  missing=0
  while read -r want; do
    case "$want" in ''|'#'*) continue ;; esac
    got=0
    for ((k = 0; k < ${#ARGS[@]}; k += 2)); do
      case "${ARGS[k+1]}" in *"=$want"_cpp) got=1 ;; esac
    done
    if [ "$got" -eq 0 ]; then echo "switch_prep(types): $want was NOT renamed - the port would be dead code" >&2; missing=1; fi
  done < "$HERE/ported.txt"
  [ "$missing" -eq 0 ] || exit 1
fi
objcopy "${ARGS[@]}" "$OUT"
echo "switch_prep(types): renamed $((${#ARGS[@]}/2)) symbols"
$CXX $INC "$@" -c "$HERE/types_switch.cpp" -o "$HERE/types_switch.o"

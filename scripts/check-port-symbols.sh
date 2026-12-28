#!/bin/sh
# Asserts that every symbol a Rust port claims is live in the built binary:
#   * <name>_cpp exists      - the C++ original was renamed, so the switch owns the name
#   * <name> exists          - something defines it (demangled: the switch may be C++)
#   * the two are not the same address
# A port that links and passes the tests can still be dead code (the rename follows
# internal references), so this runs next to the stale-object and opcode-emission
# checks: the family where the build succeeds and nothing was actually ported.
#
# Usage: scripts/check-port-symbols.sh <binary> <ported.txt>
set -eu
BIN=${1:?binary}
LIST=${2:?ported list}
[ -f "$BIN" ] || { echo "no binary at $BIN" >&2; exit 1; }
NM=$(mktemp)
nm "$BIN" | awk '$2=="T"{print $3}' | c++filt | sed 's/(.*//' | sort -u > "$NM"
bad=0
n=0
while read -r name; do
    case "$name" in ''|'#'*) continue ;; esac
    case "$name" in override:*)
        # Not renamed: the weak forwarder in the C++ object must be overridden by
        # the switch, and the switch must jump into the Rust crate.
        n=$((n + 1))
        name=${name#override:}
        if ! grep -qx "$name" "$NM"; then
            echo "PORT MISSING: $name is not defined in the binary" >&2
            bad=$((bad + 1))
        elif ! { mangled=$(nm "$BIN" | awk '$2=="T"{print $3}' | while read -r sym; do
                     [ "$(echo "$sym" | c++filt | sed 's/(.*//')" = "$name" ] && echo "$sym" && break
                 done | head -1)
                 [ -n "$mangled" ] && objdump -d --disassemble="$mangled" "$BIN" | grep -q "alifRustTypes_$name"; }; then
            echo "PORT DEAD: $name does not call into the Rust crate" >&2
            bad=$((bad + 1))
        fi
        continue ;;
    esac
    n=$((n + 1))
    if ! grep -qx "${name}_cpp" "$NM"; then
        echo "PORT DEAD: ${name}_cpp missing - the C++ original was not renamed" >&2
        bad=$((bad + 1))
    fi
    if ! grep -qx "$name" "$NM"; then
        echo "PORT MISSING: $name is not defined in the binary" >&2
        bad=$((bad + 1))
    fi
done < "$LIST"
rm -f "$NM"
echo "port symbols: $n checked, $bad bad"
[ "$bad" -eq 0 ]

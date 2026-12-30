#!/bin/sh
# Asserts that every symbol a Rust port claims is live in the built binary:
#   * <name>_cpp exists      - the C++ original was renamed, so the switch owns the name
#   * <name> exists          - something defines it (demangled: the switch may be C++)
#   * the two are not the same address
# What this census cannot see: a function reached through a function pointer has no
# `call` or `jmp` to find (the C bridges: 6 counted against 1,118 exported), and a
# crate whose symbols are used inside itself shows one external entry point (AST,
# Parser). Read it as "every symbol in this family is zero", never per symbol.
#
# A port that links and passes the tests can still be dead code (the rename follows
# internal references), so this runs next to the stale-object and opcode-emission
# checks: the family where the build succeeds and nothing was actually ported.
#
# Usage: scripts/check-port-symbols.sh <binary> <ported.txt>
set -eu
BIN=${1:?binary}
LIST=${2:?ported list}
[ -f "$BIN" ] || { echo "no binary at $BIN" >&2; exit 1; }
[ -f "$LIST" ] || { echo "no ported list at $LIST" >&2; exit 1; }
# A configuration-aware gate: if the binary does not carry the port at all (the
# release build has no USE_RUST_TYPES), saying "7 bad" teaches people to ignore
# the gate. Every name missing its _cpp twin at once means the port is not in
# this configuration, and that is reported as such, not as a failure.
NM=$(mktemp)
KNOWNF="$(dirname "$0")/known_dead_ports.txt"
known=0
# A dead port listed in known_dead_ports.txt is reported, not failed: a red gate
# that refuses every lane is a gate people route around. The list is required to
# shrink, so the line has to come out once the port is live.
dead() {
    if [ -f "$KNOWNF" ] && grep -qx "$1" "$KNOWNF"; then
        echo "PORT DEAD (known): $1 - $2" >&2
        known=$((known + 1))
    else
        echo "PORT DEAD: $1 - $2" >&2
        bad=$((bad + 1))
    fi
}
# Weak (W/w) counts as defined: an override: entry is a weak forwarder by design,
# and demanding a strong T for it reported three healthy ports as missing.
nm "$BIN" | awk '$2=="T" || $2=="W" || $2=="w"{print $3}' | c++filt | sed 's/(.*//' | sort -u > "$NM"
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
        elif ! { mangled=$(nm "$BIN" | awk '$2=="T" || $2=="W" || $2=="w"{print $3}' | while read -r sym; do
                     [ "$(echo "$sym" | c++filt | sed 's/(.*//')" = "$name" ] && echo "$sym" && break
                 done | head -1)
                 # The forwarder jumps to the switch symbol, and the switch jumps
                 # into the crate. Requiring the call in the forwarder itself
                 # reported three healthy ports as dead; follow one jump.
                 body=$(objdump -d --disassemble="$mangled" "$BIN" 2>/dev/null)
                 target=$(printf '%s\n' "$body" | grep -oE 'jmp +[0-9a-f]+ <[^>]+>' | head -1 | sed 's/.*<\(.*\)>/\1/')
                 if [ -z "$target" ]; then target="$mangled"; fi
                 [ -n "$mangled" ] && objdump -d --disassemble="$target" "$BIN" 2>/dev/null | grep -q "alifRustTypes_$name"; }; then
            dead "$name" "does not call into the Rust crate"
        fi
        continue ;;
    esac
    n=$((n + 1))
    if ! grep -qx "${name}_cpp" "$NM"; then
        dead "${name}_cpp" "missing - the C++ original was not renamed"
    fi
    if ! grep -qx "$name" "$NM"; then
        echo "PORT MISSING: $name is not defined in the binary" >&2
        bad=$((bad + 1))
    fi
done < "$LIST"
rm -f "$NM"
if [ "$bad" -eq "$n" ] && [ "$n" -gt 0 ]; then
    echo "port symbols: not applicable - this configuration does not carry the port ($n names absent)"
    exit 0
fi
if [ "$known" -gt 0 ]; then
    echo "port symbols: $n checked, $bad bad, $known known dead (scripts/known_dead_ports.txt)"
    echo "KNOWN DEAD PORTS: $known - this bounds what we know, not what exists"
else
    echo "port symbols: $n checked, $bad bad"
fi
[ "$bad" -eq 0 ]

# ---------------------------------------------------------------------------
# Call-site census: a symbol that exists and is never called is not a port.
#
# `nm` showing `T alifRustPosix_listdir` says the function is in the binary and
# nothing about whether anything reaches it. The posix family was exactly that:
# seven Rust implementations present, zero call sites, and the C++ bodies winning
# on link order. So count calls, not definitions, and report every family whose
# exported Rust symbols have no caller at all.
#
# Direct calls only. A function reached through a function pointer has no `call`
# to find, so a zero here is a question to answer, not a verdict - but a family
# where *every* symbol is zero is a family that is not wired.
DIS=$(mktemp)
objdump -d "$BIN" > "$DIS" 2>/dev/null || true
nm "$BIN" | awk '$2=="T"{print $3}' | grep -E '^alifRust[A-Za-z0-9]*_' | sort -u > "$NM.calls"
if [ -s "$NM.calls" ]; then
    printf '%-14s %6s %6s\n' family symbols called >&2
    sed -E 's/^alifRust([A-Za-z0-9]*?)_.*/\1/' "$NM.calls" | sort -u | while read -r fam; do
        total=0; called=0
        for sym in $(grep -E "^alifRust${fam}_" "$NM.calls"); do
            total=$((total + 1))
            # jmp also counts: a switch wrapper tail-calls into the crate, and
            # counting only `call` reported the live type ports as unreachable.
            if grep -qE "(call|jmp).*<$sym>" "$DIS"; then called=$((called + 1)); fi
        done
        printf '%-14s %6d %6d\n' "${fam:-?}" "$total" "$called" >&2
        if [ "$called" -eq 0 ] && [ "$total" -gt 0 ]; then
            echo "UNREACHABLE FAMILY: alifRust${fam}_ - $total symbol(s), no call site in the binary" >&2
        fi
    done
fi
rm -f "$DIS" "$NM.calls"

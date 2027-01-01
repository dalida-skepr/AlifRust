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
# Usage: scripts/check-port-symbols.sh [binary] [ported.txt]
# الوسيطان اختياريان بقيم افتراضية: `${1:?binary}` كان يقتل الحارس برسالة
# `line N: 1: binary` لمجرد أن المتغيّر الذي يمرّره المنادي صار فاضيًا (إزاحة
# سطر في المنادي كفت). حارس يعتمد على **موضع** وسيط في سطر نداء هشّ: الخطأ لازم
# يسمّي الملف الغائب لا رقم الوسيط.
set -eu
GUARD_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd) || exit 2

# كاتج البناء بيتغيّر تحت إيد الحارس: `nm` على كائن نصف مكتوب بيرجّع صفرًا لرمز
# معرَّف في المصدر، فيُقرأ «مفيش دليل» كأنه حكم. يُرفض القياس وقت بناء شغّال (2 = لم يُقس).
sh "$GUARD_DIR/build-in-progress.sh" || exit 2
BIN=${1:-}
LIST=${2:-}
if [ -z "$BIN" ] || [ ! -f "$BIN" ]; then
	echo "no binary at '${BIN:-(لم يُمرَّر)}' - مرّر مسار الثنائي كوسيط أول، أو ابنِ linuxBuild/build/alif" >&2
	exit 1
fi
if [ -z "$LIST" ] || [ ! -f "$LIST" ]; then
	echo "no ported list at '${LIST:-(لم يُمرَّر)}' - مرّر ملف ported*.txt كوسيط تانٍ" >&2
	exit 1
fi
# A configuration-aware gate: if the binary does not carry the port at all (the
# release build has no USE_RUST_TYPES), saying "7 bad" teaches people to ignore
# the gate. Every name missing its _cpp twin at once means the port is not in
# this configuration, and that is reported as such, not as a failure.
NM=$(mktemp)
KNOWNF="$GUARD_DIR/known_dead_ports.txt"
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
# كل الأسماء غائبة كان يُطبع ويخرج **0**: «غير قابل للتطبيق» يمرّ كنجاح، فلا أحد
# يعرف أن هذا البناء لا يحمل البورت. التصنيف يبقى ظاهرًا، لكنه ليس نجاحًا: 2.
if [ "$bad" -eq "$n" ] && [ "$n" -gt 0 ]; then
    echo "port symbols: NOT APPLICABLE - this configuration does not carry the port ($n of $n names absent); nothing was measured"
    exit 2
fi
if [ "$n" -eq 0 ]; then
    echo "port symbols: NOT MEASURED - the port list is empty; nothing was measured" >&2
    exit 2
fi
if [ "$known" -gt 0 ]; then
    echo "port symbols: $n checked, $bad bad, $known known dead (scripts/known_dead_ports.txt)"
    echo "KNOWN DEAD PORTS: $known - this bounds what we know, not what exists"
else
    echo "port symbols: $n checked, $bad bad"
fi
[ "$bad" -eq 0 ]

# ---------------------------------------------------------------------------
# Reachability census: called, address-taken, or neither.
#
# A call-site count alone is the wrong instrument: a method table
# (`{"name", (AlifCPPFunction)alifRustRandom_getRandBits, ...}`) takes the
# function's address and never emits a call or a jmp, so Random, Time and Codecs
# all read as dead while a sabotage proof showed all three live.
#
# Counting address-taken as reachable fixes those three and then over-corrects:
# with that rule nothing is flagged at all (0 of 34 families), including Posix,
# which a sabotage proved dead - because the dead table holding the posix
# pointers is itself in the binary. So this census is a screen for symbols that
# are neither called nor referenced anywhere, and nothing more. The test that
# decides a family is sabotage: break one Rust function and see whether a program
# that should use it changes its output. Dead code does not change output.
if [ -x scripts/port_callsites.py ] || [ -f scripts/port_callsites.py ]; then
    python3 scripts/port_callsites.py "$BIN" || true
fi

#!/bin/sh
# Fails when the opcode set the compiler emits drifts from the pinned map, or when
# an opcode the compiler emits has no arm in the Rust dispatch.
#
# Measured from the compiler's own output (ALIF_OPCODE_DUMP), never from a switch's
# TARGET blocks: an opcode can be handled inside another handler's block and never
# appear as a TARGET of its own, and a TARGET comparison reported "no gaps" while a
# program died on the port.
#
# The C++ eval loop is gone (the frame-default function was replaced by the Rust one),
# so this check no longer builds a counting binary or reads a C++ handler list. It
# builds the shipped profile with the compiler-side dump hook, measures what the
# compiler emits, and compares that against the pinned baseline and against the Rust
# dispatch's arms - see scripts/opcode_emission_check.py.
#
# Sets measured: corpus, examples, benchmarks. The benchmarks set was added after a
# measurement showed it emits no opcode the other two do not (511 programs, the same 88
# opcodes), so it widens the evidence without touching the pinned baseline.
#
# Run from the repo root after ./configure:
#   scripts/check-opcode-emission.sh
# It patches one source file, builds a measuring binary, then restores it.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

# `--revert || true` كان يبلع فشل الاسترجاع: المصدر يبقى معدَّلًا والشجرة وسخة بلا
# إشارة، وكل قياس بعد كده على شجرة معدَّلة. الفشل يُعلَن، ويُفحص بـ`git diff`.
cleanup() {
    if ! python3 scripts/opcode_instrument.py --revert >/dev/null 2>&1; then
        echo "FAIL: الاسترجاع (--revert) فشل - المصدر قد يبقى معدَّلًا. شغّل:" >&2
        echo "  python3 scripts/opcode_instrument.py --revert && git diff --stat" >&2
        rm -f linuxBuild/build/alif-opcode-dump
        return 1
    fi
    if ! git diff --quiet -- source; then
        echo "FAIL: source/ معدَّل بعد الاسترجاع - الشجرة موسخة" >&2
        git diff --stat -- source >&2
        rm -f linuxBuild/build/alif-opcode-dump
        return 1
    fi
    rm -f linuxBuild/build/alif-opcode-dump
}
trap cleanup EXIT INT TERM

python3 scripts/opcode_instrument.py --apply
(
    cd linuxBuild
    rm -f build/obj/AlifCore/Objects/CodeObject.o build/alif
    # بلا -j خارجي: الهدف يوزّع بنفسه، و-j من برّه يكسر الـjobserver في الـsub-make
    # ("wait: No child processes"). وMAKEFLAGS= يمنع توريث jobserver من أب.
    MAKEFLAGS= make release >/dev/null
)
cp linuxBuild/build/alif linuxBuild/build/alif-opcode-dump

python3 scripts/opcode_emission_check.py \
    --bin linuxBuild/build/alif-opcode-dump \
    --baseline benchmarks/eval/opcode-emission.txt \
    --set corpus --set examples --set benchmarks

#!/bin/bash
# Gate for the eval-loop stage.
#
# Builds the interpreter twice - C++ (default) and USE_RUST_EVAL=1 - and
# compares their output on every program we have: the six benchmarks, the
# tests, the examples and the repro cases. Identical output on all of them is
# the first half of the gate; the second half is the timing budget in
# benchmarks/eval-baseline.md (not slower than 190M opcodes/s).
#
#   benchmarks/eval/check.sh            build both, compare
#   benchmarks/eval/check.sh --fast     reuse build/alif_cpp and build/alif_eval
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
BUILD="$ROOT/linuxBuild/build"
CPP="$BUILD/alif_cpp"
EVAL="$BUILD/alif_eval"

build_both() {
    ( cd "$ROOT/linuxBuild" && ./configure >/dev/null ) || return 1
    rm -f "$BUILD/alif"
    ( cd "$ROOT/linuxBuild" && make release USE_RUST_TYPES=1 -j4 >/tmp/alif-gate-cpp.log 2>&1 ) || { echo "C++ build FAILED"; tail -15 /tmp/alif-gate-cpp.log; return 1; }
    cp -f "$BUILD/alif" "$CPP"
    rm -f "$BUILD/alif"
    ( cd "$ROOT/linuxBuild" && USE_RUST_EVAL=1 USE_RUST_TYPES=1 make release -j4 >/tmp/alif-gate-eval.log 2>&1 ) || { echo "USE_RUST_EVAL build FAILED"; tail -15 /tmp/alif-gate-eval.log; return 1; }
    cp -f "$BUILD/alif" "$EVAL"
    # The Rust entry point must really be in the binary, or the flag silently did
    # nothing. Read the symbols into a variable first: under `set -o pipefail`,
    # `nm | grep -q` fails on SIGPIPE even when the match is there.
    local syms
    syms=$(nm "$EVAL" 2>/dev/null)
    case "$syms" in
        *alifRustEval_alifEval_evalFrameDefault*) ;;
        *) echo "FAIL: alifRustEval_alifEval_evalFrameDefault is not in the binary"; return 1 ;;
    esac
    case "$syms" in
        *alifEval_evalFrameDefault_cpp*) ;;
        *) echo "FAIL: the C++ interpreter is not reachable under _cpp"; return 1 ;;
    esac
}

ALL=0
FAST=0
for arg in "$@"; do
    case "$arg" in
        --fast) FAST=1 ;;
        --all) ALL=1 ;;
    esac
done

# Each phase stops on its first difference unless --all is given: a gate wants a
# fast no, but "how many are behind the first one" needs the whole list.
stop_or_continue() {
    [ "$1" -eq 0 ] && return 0
    [ "$ALL" -eq 1 ] && return 0
    exit 1
}

if [ "$FAST" -ne 1 ]; then
    build_both || exit 1
else
    # --fast reuses the copies from the last full run, which is only honest if
    # they are still what the tree builds. Refuse rather than compare two stale
    # binaries and call it a pass.
    for b in "$CPP" "$EVAL"; do
        if [ ! -x "$b" ]; then
            echo "FAIL: $b is missing; run without --fast"
            exit 1
        fi
        newer=$(find "$ROOT/source" "$ROOT/rust-port" -newer "$b" -type f \( -name '*.cpp' -o -name '*.h' -o -name '*.rs' \) -print -quit 2>/dev/null)
        if [ -n "$newer" ]; then
            echo "FAIL: $(basename "$b") is older than $newer; run without --fast"
            exit 1
        fi
        # A .rs change alone never reaches the binary: make links the cargo
        # staticlib, it does not build it. So compare the staticlib itself, or a
        # fresh relink of a stale library reads as green.
        lib="$ROOT/rust-port/eval/target/release/libalif_eval.a"
        newer=$(find "$ROOT/rust-port/eval/src" -newer "$lib" -type f -name '*.rs' -print -quit 2>/dev/null)
        if [ -n "$newer" ]; then
            echo "FAIL: libalif_eval.a is older than $newer; cargo build --release in rust-port/eval, then rebuild"
            exit 1
        fi
    done
fi

pass=0; fail=0
for f in "$ROOT"/benchmarks/b*.alif "$ROOT"/tests/*.alif "$ROOT"/examples/*.alif "$ROOT"/rust-port/repro/*.alif; do
    rel="${f#$ROOT/}"
    dir="$(dirname "$f")"; base="$(basename "$f")"
    a=$( cd "$dir" && timeout 60 "$CPP" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    b=$( cd "$dir" && timeout 60 "$EVAL" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    if [ "$a" == "$b" ]; then
        pass=$((pass+1))
    else
        fail=$((fail+1)); echo "DIFF $rel"
    fi
done
echo "identical: $pass  differ: $fail"
stop_or_continue "$fail"

# --- phase 2: the ported loop actually runs ----------------------------------
# The phase above proves the wiring: without ALIF_RUST_LOOP the entry point is a
# passthrough to the C++ interpreter. This phase sets ALIF_RUST_LOOP=1, so the
# ported loop executes every instruction, and requires byte-identical output.
# An unported opcode aborts loudly, so a gap shows up here as a diff rather than
# as a silent wrong answer.
rpass=0; rfail=0
for f in "$ROOT"/benchmarks/b*.alif "$ROOT"/tests/*.alif "$ROOT"/examples/*.alif "$ROOT"/rust-port/repro/*.alif; do
    rel="${f#$ROOT/}"
    dir="$(dirname "$f")"; base="$(basename "$f")"
    a=$( cd "$dir" && timeout 120 "$CPP" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    b=$( cd "$dir" && ALIF_RUST_LOOP=1 timeout 120 "$EVAL" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    if [ "$a" == "$b" ]; then
        rpass=$((rpass+1))
    else
        rfail=$((rfail+1)); echo "DIFF (rust loop) $rel"
    fi
done
echo "rust loop identical: $rpass  differ: $rfail"
stop_or_continue "$rfail"

# --- phase 3: the Rust object protocol ---------------------------------------
# ALIF_RUST_OBJ=1 sends the object-protocol paths the port implements in Rust
# through Rust instead of the C++ bridge. Same requirement: byte-identical.
opass=0; ofail=0
for f in "$ROOT"/benchmarks/b*.alif "$ROOT"/tests/*.alif "$ROOT"/examples/*.alif "$ROOT"/rust-port/repro/*.alif; do
    rel="${f#$ROOT/}"
    dir="$(dirname "$f")"; base="$(basename "$f")"
    a=$( cd "$dir" && timeout 120 "$CPP" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    b=$( cd "$dir" && ALIF_RUST_LOOP=1 ALIF_RUST_OBJ=1 timeout 120 "$EVAL" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    if [ "$a" == "$b" ]; then
        opass=$((opass+1))
    else
        ofail=$((ofail+1)); echo "DIFF (rust object) $rel"
    fi
done
echo "rust object identical: $opass  differ: $ofail"
stop_or_continue "$ofail"

# --- phase 4: every frame goes through the Rust loop --------------------------
# ALIF_RUST_HOOK=1 installs the Rust loop as the interpreter's evalFrame, so
# nested calls and method calls run in Rust too, not just the outermost frame.
# This is the phase that proves the port, not the wiring.
hpass=0; hfail=0
for f in "$ROOT"/benchmarks/b*.alif "$ROOT"/tests/*.alif "$ROOT"/examples/*.alif "$ROOT"/rust-port/repro/*.alif; do
    rel="${f#$ROOT/}"
    dir="$(dirname "$f")"; base="$(basename "$f")"
    a=$( cd "$dir" && timeout 120 "$CPP" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    b=$( cd "$dir" && ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1 timeout 120 "$EVAL" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    if [ "$a" == "$b" ]; then
        hpass=$((hpass+1))
    else
        hfail=$((hfail+1)); echo "DIFF (rust hook) $rel"
    fi
done
echo "rust hook identical: $hpass  differ: $hfail"
stop_or_continue "$hfail"

# --- phase 5: the Rust object paths, with every frame in Rust -----------------
# Phase 3 runs the Rust object protocol without the hook, which only reaches the
# outermost frame. This phase turns on both, so the object paths run everywhere.
opass2=0; ofail2=0
for f in "$ROOT"/benchmarks/b*.alif "$ROOT"/tests/*.alif "$ROOT"/examples/*.alif "$ROOT"/rust-port/repro/*.alif; do
    rel="${f#$ROOT/}"
    dir="$(dirname "$f")"; base="$(basename "$f")"
    a=$( cd "$dir" && timeout 120 "$CPP" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    b=$( cd "$dir" && ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1 ALIF_RUST_OBJ=1 timeout 120 "$EVAL" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    if [ "$a" == "$b" ]; then
        opass2=$((opass2+1))
    else
        ofail2=$((ofail2+1)); echo "DIFF (rust object + hook) $rel"
    fi
done
echo "rust object + hook identical: $opass2  differ: $ofail2"
stop_or_continue "$ofail2"

# --- phase 6: the unboxed-integer boundary, checked ---------------------------
# The representation stage lets a stack slot hold an integer that is not an
# object. Nothing outside the loop may ever see one, and ALIF_RUST_ASSERT=1 makes
# every bridge call and container store refuse it. This phase runs the same
# programs with that check on, so the representation cannot drift underneath a
# gate that would otherwise still print the right answers.
apass=0; afail=0
for f in "$ROOT"/benchmarks/b*.alif "$ROOT"/tests/*.alif "$ROOT"/examples/*.alif "$ROOT"/rust-port/repro/*.alif; do
    rel="${f#$ROOT/}"
    dir="$(dirname "$f")"; base="$(basename "$f")"
    a=$( cd "$dir" && timeout 120 "$CPP" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    b=$( cd "$dir" && ALIF_RUST_ASSERT=1 timeout 120 "$EVAL" "$base" 2>&1 </dev/null | sed "s|$ROOT|<repo>|g"; echo "rc=$?" )
    if [ "$a" == "$b" ]; then
        apass=$((apass+1))
    else
        afail=$((afail+1)); echo "DIFF (assert boundary) $rel"
    fi
done
echo "assert boundary identical: $apass  differ: $afail"
stop_or_continue "$afail"

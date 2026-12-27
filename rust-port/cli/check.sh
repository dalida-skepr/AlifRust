#!/bin/bash
# The gate for the ported CLI (USE_RUST_CLI=1).
#
# It builds two binaries and requires them to answer identically:
#   build/alif-cpp   - the C++ entry, the reference
#   build/alif-rust  - the Rust CLI, with ALIF_CPP_CLI=1 still selecting the C++
#                      entry inside it
#
# What it compares, all byte for byte and exit status for exit status:
#   1. every tests/cli*.sh transcript, against its .expected and against the
#      other binary's transcript;
#   2. every tests/*.alif program, so a CLI change that breaks the language path
#      cannot pass;
#   3. the pty surfaces (no arguments, and `-`), where the reference segfaults:
#      the port has to segfault the same way, with the same status and the same
#      bytes, because it makes the same call.
#
# It also refuses a stale build: a .rs or bridge change never reaches the binary
# on its own, because make links the crate rather than building it.
#
# Usage: rust-port/cli/check.sh [--no-build]
set -uo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
BUILD="$ROOT/linuxBuild"
CPP_BIN="$BUILD/build/alif-cpp"
RUST_BIN="$BUILD/build/alif-rust"

if [ -x /workspace/toolchain/cargo/bin/cargo ]; then
# The toolchain lives under /workspace in the development sandbox; on CI it is on
# PATH already, so only pin it when that tree exists.
if [ -d /workspace/toolchain/rustup ]; then

    	export PATH=/workspace/toolchain/cargo/bin:$PATH
    	export RUSTUP_HOME=/workspace/toolchain/rustup
    	export CARGO_HOME=/workspace/toolchain/cargo
fi
elif ! command -v cargo >/dev/null 2>&1; then
	echo "NO RUST TOOLCHAIN - install the pinned 1.83.0 toolchain or put cargo on PATH"
	exit 1
fi

fails=0
fail() {
	echo "FAIL: $*"
	fails=$((fails + 1))
}

if [ "${1:-}" != "--no-build" ]; then
	echo "== crates and bridges"
	if ! "$ROOT/rust-port/build.sh" >/tmp/alif-cli-crates.log 2>&1; then
		echo "RUST BUILD FAILED"
		grep -E "error" /tmp/alif-cli-crates.log | head -20
		exit 1
	fi

	echo "== C++ reference"
	rm -f "$BUILD/build/obj/Alif/alif.o" "$BUILD/build/alif"
	if ! ( cd "$BUILD" && make release -j"$(nproc)" ) >/tmp/alif-cli-cpp.log 2>&1; then
		echo "CPP BUILD FAILED"
		tail -20 /tmp/alif-cli-cpp.log
		exit 1
	fi
	cp "$BUILD/build/alif" "$CPP_BIN"

	echo "== Rust CLI"
	# make does not track a change of CPPFLAGS, so the object that carries the
	# entry point has to go before the flag can take effect.
	rm -f "$BUILD/build/obj/Alif/alif.o" "$BUILD/build/alif"
	if ! ( cd "$BUILD" && make release USE_RUST_CLI=1 -j"$(nproc)" ) >/tmp/alif-cli-rust.log 2>&1; then
		echo "RUST CLI BUILD FAILED"
		tail -20 /tmp/alif-cli-rust.log
		exit 1
	fi
	cp "$BUILD/build/alif" "$RUST_BIN"
fi

for b in "$CPP_BIN" "$RUST_BIN"; do
	[ -x "$b" ] || { echo "missing binary: $b (run without --no-build)"; exit 1; }
done

echo "== the Rust CLI is the one in the binary"
nm "$RUST_BIN" >/tmp/alif-cli-symbols.txt 2>/dev/null
if grep -q " T alifRustCli_main" /tmp/alif-cli-symbols.txt; then
	echo "alifRustCli_main: present"
else
	fail "alifRustCli_main is not in $RUST_BIN - the Rust CLI is not what runs"
fi

echo "== staleness"
for src in "$HERE/src/lib.rs" "$HERE/src/bridges.rs" "$HERE/Cargo.toml" "$HERE/bridges.cpp"; do
	if [ "$src" -nt "$BUILD/build/alif" ]; then
		fail "$(basename "$src") is newer than the binary - rebuild before trusting this run"
	fi
done

echo "== CLI tests"
if ! "$ROOT/scripts/run-cli-tests.sh" "$CPP_BIN" cpp | tail -1; then
	fail "the C++ reference does not match the recorded transcripts"
fi
if ! "$ROOT/scripts/run-cli-tests.sh" "$RUST_BIN" rust | tail -1; then
	fail "the Rust CLI does not match the recorded transcripts"
fi

echo "== transcript diff (cpp against rust)"
a=$(mktemp -d)
b=$(mktemp -d)
TRANSCRIPT_DIR="$a" "$ROOT/scripts/run-cli-tests.sh" "$CPP_BIN" cpp >/dev/null 2>&1
TRANSCRIPT_DIR="$b" "$ROOT/scripts/run-cli-tests.sh" "$RUST_BIN" rust >/dev/null 2>&1
if diff -r "$a" "$b" >/tmp/alif-cli-transcripts.diff 2>&1; then
	echo "transcripts identical"
else
	fail "the two binaries answer differently:"
	head -30 /tmp/alif-cli-transcripts.diff
fi
rm -rf "$a" "$b"

echo "== language programs"
differ=0
same=0
for f in "$ROOT"/tests/*.alif "$ROOT"/examples/*.alif; do
	[ -f "$f" ] || continue
	( cd "$(dirname "$f")" && timeout 120 "$CPP_BIN" "$(basename "$f")" >/tmp/alif-cli-p.out 2>&1 </dev/null; echo "rc=$?" >>/tmp/alif-cli-p.out )
	( cd "$(dirname "$f")" && timeout 120 "$RUST_BIN" "$(basename "$f")" >/tmp/alif-cli-r.out 2>&1 </dev/null; echo "rc=$?" >>/tmp/alif-cli-r.out )
	if cmp -s /tmp/alif-cli-p.out /tmp/alif-cli-r.out; then
		same=$((same + 1))
	else
		differ=$((differ + 1))
		fail "program differs: ${f#"$ROOT"/}"
		diff /tmp/alif-cli-p.out /tmp/alif-cli-r.out | head -10
	fi
done
echo "identical: $same  differ: $differ"

echo "== pty (the reference segfaults here; the port has to segfault the same way)"
pty_compare() {
	name="$1"
	shift
	( cd "$BUILD/build" && script -qec "$CPP_BIN $*" /dev/null >/tmp/alif-cli-pty-cpp.out 2>&1; echo "rc=$?" >>/tmp/alif-cli-pty-cpp.out )
	( cd "$BUILD/build" && script -qec "$RUST_BIN $*" /dev/null >/tmp/alif-cli-pty-rust.out 2>&1; echo "rc=$?" >>/tmp/alif-cli-pty-rust.out )
	if cmp -s /tmp/alif-cli-pty-cpp.out /tmp/alif-cli-pty-rust.out; then
		echo "same on a pty: $name ($(tail -1 /tmp/alif-cli-pty-cpp.out))"
	else
		fail "pty differs: $name"
		diff /tmp/alif-cli-pty-cpp.out /tmp/alif-cli-pty-rust.out | head -10
	fi
}
if command -v script >/dev/null 2>&1; then
	pty_compare "no arguments"
	pty_compare "- (stdin)" -
else
	echo "script(1) not available: pty comparison skipped"
fi

echo
if [ "$fails" -eq 0 ]; then
	echo "CLI GATE: PASS"
	exit 0
fi
echo "CLI GATE: FAIL ($fails)"
exit 1

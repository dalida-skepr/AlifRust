#!/bin/sh
# Toolchain location for the build scripts.
#
# Sourced, never executed. The rule is: use the toolchain that is already on
# PATH, and fall back to this project's sandbox layout only when there is no
# cargo at all. Hard-pinning /workspace/toolchain broke CI twice and breaks any
# fresh box with "rustup could not choose a version of cargo", because that
# directory does not exist there.
if ! command -v cargo >/dev/null 2>&1 && [ -x /workspace/toolchain/cargo/bin/cargo ]; then
	export PATH=/workspace/toolchain/cargo/bin:$PATH
	export RUSTUP_HOME=/workspace/toolchain/rustup
	export CARGO_HOME=/workspace/toolchain/cargo
fi

# The pre-deletion reference binary

The C++ evaluation loop is the second opinion for every handler the Rust loop runs. Deleting it is
only safe if the second opinion stays reachable, and it does: this commit is the last one that can
build it, so the binary is reproducible from history rather than kept as an opaque file.

| fact | value |
|---|---|
| commit | `13748e94a9bff7c7b1de8b63d6b86d6cdfc9b385` |
| build time | 2026-12-29 07:34:12 EET |
| size | 7,805,648 bytes |
| md5 | `7ec2ace6e81ad038a6ec02ba6363f619` |
| profile | C++-only: `make release`, no `USE_RUST_EVAL` (nm shows no `alifRustEval_alifEval_evalFrameDefault`) |
| gate at that build | 568 passed, 0 failed, 4 known diffs, 2 known crashes |

Rebuild it from this commit with:

    git worktree add /tmp/ref 13748e94
    source scripts/rust-env.sh          # cargo is at /workspace/toolchain/cargo/bin
    cd /tmp/ref/linuxBuild && make release

Why it matters: the 53 handlers in class C of `coverage-ledger.md` are executed by nothing in this
tree. After the deletion they have one implementation and no second opinion, and the only way to
settle a future disagreement about what one of them should do is to run the same program against a
binary built here. The same is true for the 72 class B handlers if a startup-path regression is ever
suspected: this binary is the only remaining witness of how the C++ loop behaved.

Do not delete this file when the loop is deleted. It is the record that the reference survives.

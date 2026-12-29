# The pre-deletion reference binary

The C++ evaluation loop is the second opinion for every handler the Rust loop runs. Deleting it is
only safe if the second opinion stays reachable, and it does: the commit below is on `origin/main` and
builds the reference, so the binary is reproducible from history rather than kept as an opaque file.

Both binaries were rebuilt from that commit on 2026-12-29 and measured; the sizes and hashes below are
from those builds, not copied forward.

| | reference build (canonical) - use this one | default-profile C++-only build (not the reference) |
|---|---|---|
| recipe | `scripts/build-reference.sh` flags: `USE_RUST_LEXER=0 USE_RUST_PARSER=0 USE_RUST_COMPILER=0 USE_RUST_EVAL=0 USE_RUST_CLI=0 USE_RUST_TYPES=0 USE_RUST_MODULES=0 USE_RUST_RUNTIME=0 USE_RUST_USTR=1` | `make release`, no `USE_RUST_EVAL` |
| size | 7,443,600 bytes | 7,805,648 bytes |
| md5 | `164af019a7da7f60fb72d0c2d63d8c30` | `7ec2ace6e81ad038a6ec02ba6363f619` |
| commit | `d4d5688c` (origin/main, pre-deletion) | `d4d5688c` |

The canonical reference is the one the corpus expectations are recorded against, and it is the binary
to run a class C disagreement through. The default build is the same C++ loop with the other lanes'
Rust crates linked in; it is what the frame-counter measurements were taken on, and it is **not** the
reference.

A divergence settled against the default-profile build is not the same claim as one settled against
the canonical reference. The two can disagree, because the flag set changes which lanes are C++ and
which are Rust, and the two rows above are that difference made visible: same commit, same loop,
different binary. When a class C question is settled, name the binary it was settled against, and
prefer the canonical one unless the question is specifically about the default profile.

Rebuild either from that commit:

    git worktree add /tmp/ref d4d5688c
    source scripts/rust-env.sh          # cargo lives at /workspace/toolchain/cargo/bin
    cd /tmp/ref/linuxBuild && ./../../scripts/build-reference.sh   # canonical reference
    # or: make release                    # C++-only default build

## A hash that was wrong, and why

The first version of this file named `13748e94`. That commit was a head of this branch before a
rebase, it was never pushed, and it does not exist on origin - the build lane was right to refuse it.
An archive that names an unreachable commit is not an archive. The commit above is reachable, and the
default build from it reproduces the archived binary byte for byte (`7ec2ace6`, 7,805,648), so the tree
was always reproducible; only the hash was stale.

The size difference between the two columns is the flag set, not the tree: the canonical reference
builds every other lane as C++ (`USE_RUST_*=0`) while the default build links their Rust crates.

## Why it matters after the deletion

The 53 handlers in class C of `coverage-ledger.md` are executed by nothing in this tree. After the
deletion they have one implementation and no second opinion, and the only way to settle a future
disagreement about what one of them should do is to run the same program against a binary built here.
The same is true for the 72 class B handlers if a startup-path regression is ever suspected: this
binary is the only remaining witness of how the C++ loop behaved.

Do not delete this file when the loop is deleted. It is the record that the reference survives.

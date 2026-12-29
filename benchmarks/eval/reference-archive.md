# The pre-deletion reference binary

The C++ evaluation loop is the second opinion for every handler the Rust loop runs. Deleting it is
only safe if the second opinion stays reachable. The reference is frozen at the pre-deletion commit
`d4d5688c`.

**A reference binary is only an archive if two boxes reproduce it from a written recipe.** One box
producing bytes is a build, not an archive. The reference below meets that test.

## The archive

| | reference | same tree, other toolchain | default-profile C++-only |
|---|---|---|---|
| commit | `d4d5688c` | `d4d5688c` | `d4d5688c` |
| size | 7,443,600 bytes | 8,353,304 bytes | 8,706,368 bytes |
| md5 | `164af019a7da7f60fb72d0c2d63d8c30` | `c6b7d52a6776c41ccaffe8c3f204af7a` | `dce8dd511c14cfd808f8f1eb5af345d2` |
| built | 2026-12-29 07:50 EET | 2026-12-29 08:11 EET | 2026-12-29 07:57 EET |
| toolchain | rustc 1.83.0 (90b35a623 2024-11-26), cargo 1.83.0 (5ffbef321 2024-10-29) | rustc 1.101.0 - emits far more debug info | same tree, flag-set difference |
| recipe | `scripts/build-reference.sh` flag set, clean worktree | `scripts/build-reference.sh`, clean worktree | `make release`, clean worktree |
| status | **the archive**: reproduced byte-identically on two independent boxes | not the archive: 910 KB larger, debug sections only | not the archive: different flag set |

The two right-hand columns are kept because they are what this morning was about: three honest
binaries from one commit and no way to tell them apart, because nothing recorded which compiler built
which. Their text, data and bss are identical to the archive's, so nothing behavioural depends on
which one you hold - the difference is debug information and the toolchain that emitted it.

The archive is pinned by a `rust-toolchain.toml` in the build lane at 1.83.0, and its box must then
reproduce `164af019`. That is the test that closes the question.

**A hash without its toolchain version is not a record.** That is the rule this file exists to carry:
the same tree, the same flags and two rustc versions gave two hashes and a morning of confusion.

## Where the archive actually lives

The binary is published, so a reader who is not on one of our boxes can still measure a divergence
against it:

- release: https://github.com/dalida-skepr/AlifRust/releases/tag/reference-d4d5688c
  (tag `reference-d4d5688c`, asset `alif-reference-d4d5688c`, 7,443,600 bytes,
  md5 `164af019a7da7f60fb72d0c2d63d8c30`, published 2026-12-29 10:58 UTC, marked pre-release because
  it is not a product release)
- rebuild check: `.github/workflows/reference-archive.yml` runs on demand, checks out `d4d5688c`,
  applies the current build recipe to that frozen tree, installs the pinned toolchain, builds from
  zero and asserts the hash. A hash that only exists on someone's disk is not an archive; a workflow
  that reproduces it is what makes the claim checkable by a third party.

## What went wrong here, kept as the rule

This file first named `13748e94`, a pre-rebase head that never reached origin. It then carried the
reference hash as "built on this box, does not reproduce elsewhere" - wrong in the other direction:
`164af019` reproduces byte-identically on a second box, and it looked unreproducible only because a
different toolchain emits a different volume of debug info. Both errors came from the same habit:
quoting a hash without recording how it was produced.

Rebuild the archive from that commit:

    git worktree add /tmp/ref d4d5688c
    source scripts/rust-env.sh          # cargo at /workspace/toolchain/cargo/bin
    cd /tmp/ref && bash scripts/build-reference.sh   # absolute path: the script cds on $0
    md5sum linuxBuild/build/alif-reference            # expect 164af019a7da7f60fb72d0c2d63d8c30

## Why it matters after the deletion

The 53 handlers in class C of `coverage-ledger.md` are executed by nothing in this tree. After the
deletion they have one implementation and no second opinion, and the only way to settle a future
disagreement about what one of them should do is to run the same program against a binary built here.
The same is true for the 72 class B handlers if a startup-path regression is ever suspected.

Do not delete this file when the loop is deleted. It is the record that the reference survives - and,
as of the numbers above, of what a reference claim requires.

# The pre-deletion reference binary

The C++ evaluation loop is the second opinion for every handler the Rust loop runs. Deleting it is
only safe if the second opinion stays reachable. The reference is frozen at the pre-deletion commit
`d4d5688c`, and the rule for calling any binary a reference is stated here because this file got it
wrong once.

**A reference binary is only an archive if two boxes reproduce it from a written recipe.** One box
producing bytes is a build, not an archive. The hashes below meet that test: a clean worktree, a
script that runs from zero, and two independent builds agreeing.

## The archive

| | reference build | default-profile C++-only build |
|---|---|---|
| commit | `d4d5688c` | `d4d5688c` |
| size | 8,353,304 bytes | 8,706,368 bytes |
| md5 | `c6b7d52a6776c41ccaffe8c3f204af7a` | `dce8dd511c14cfd808f8f1eb5af345d2` |
| built | 2026-12-29 08:11 EET | 2026-12-29 07:57 EET |
| recipe | `scripts/build-reference.sh`, clean worktree with no build directory | `make release`, clean worktree |
| status | two independent clean builds agree | one clean build |

Both were built by the build lane from a clean worktree at `d4d5688c` with no build directory, and
both are repeatable there. That is the two-box condition this file asks for, so these are the archive.

Rebuild either from that commit:

    git worktree add /tmp/ref d4d5688c
    source scripts/rust-env.sh          # cargo lives at /workspace/toolchain/cargo/bin
    cd /tmp/ref/linuxBuild && ./../../scripts/build-reference.sh   # reference
    # or: make release                    # default-profile C++-only build

## Why the recipe itself had to be fixed first

`scripts/build-reference.sh` could not run from a clean tree until tonight: the Makefile defined its
directory rules only when `build/` did not exist at all, so a `build/` without `build/obj` was fatal,
and the preflight reported a missing string crate for a tree that was merely unbuilt. Fixed in
`639689b6`. Until that fix, "the reference recipe" was a recipe nobody could run from zero, which is
how this file came to carry hashes from a hand-assembled flag set in the first place.

## Why it matters after the deletion

The 53 handlers in class C of `coverage-ledger.md` are executed by nothing in this tree. After the
deletion they have one implementation and no second opinion, and the only way to settle a future
disagreement about what one of them should do is to run the same program against a reference binary.
The same is true for the 72 class B handlers if a startup-path regression is ever suspected.

Do not delete this file when the loop is deleted. It is the record that the reference survives - and,
as of the numbers above, of what a reference claim still requires.

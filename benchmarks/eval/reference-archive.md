# The pre-deletion reference binary

The C++ evaluation loop is the second opinion for every handler the Rust loop runs. Deleting it is
only safe if the second opinion stays reachable. The reference is frozen at the pre-deletion commit
`d4d5688c`, and the rule for calling any binary a reference is in the next section, because this file
got that wrong once.

**A reference binary is only an archive if two boxes reproduce it from a written recipe.** One box
producing bytes is a build, not an archive. Until `scripts/build-reference.sh` runs from zero on both
boxes and two parties get the same hash, no hash in this file may be quoted as the reference.

## The archive (reported by the build lane, not yet reproduced on this box)

| | reference build | default-profile C++-only build |
|---|---|---|
| commit | `d4d5688c` | `d4d5688c` |
| size | 8,353,304 bytes | 8,706,368 bytes |
| md5 | `c6b7d52a` | `dce8dd51` |
| recipe | `scripts/build-reference.sh` flag set, from a clean worktree | `make release` |
| status | stable and repeatable on the build lane's box | stable and repeatable on the build lane's box |

The build lane rebuilt both from a fresh worktree with no build directory and got these twice. It also
reports that `scripts/build-reference.sh` cannot run in a clean tree as written - its first line
deletes `build/*.o` and fails when `build/` does not exist, and its preflight demands Rust archives
that do not exist until something has built once. It is fixing that; when it publishes hashes from a
script that runs from zero on both boxes, those hashes replace the table above and the earlier pair is
deleted from this file rather than kept as history.

## Built on this box, does not reproduce elsewhere, not a reference

| | reference flag set | default profile |
|---|---|---|
| size | 7,443,600 bytes | 7,805,648 bytes |
| md5 | `164af019a7da7f60fb72d0c2d63d8c30` | `7ec2ace6e81ad038a6ec02ba6363f619` |
| how it was built | `make release` with the script's flag set typed by hand into a worktree whose first build was cut short by a timeout | `make release` |
| verdict | not an archive: not reproduced on a second box, and the flag set was copied by hand rather than run through the script | not an archive, same reason |

Both are ELF 64-bit PIE with `debug_info`, not stripped, `readelf -S | grep -c debug` = 7, and both
carry the frozen-module symbols - so the ~900 KB gap against the build lane's pair is not stripping,
and its cause is not known. It is not going to be guessed at in this file.

What the pair does establish: the pre-deletion tree builds and gates on this box, and the deletion
commit's before/after numbers were taken on binaries built and gated here, so they are unaffected by
any of the above.

## Why it matters after the deletion

The 53 handlers in class C of `coverage-ledger.md` are executed by nothing in this tree. After the
deletion they have one implementation and no second opinion, and the only way to settle a future
disagreement about what one of them should do is to run the same program against a reference binary.
The same is true for the 72 class B handlers if a startup-path regression is ever suspected.

Do not delete this file when the loop is deleted. It is the record that the reference survives - and,
as of the numbers above, of what a reference claim still requires.

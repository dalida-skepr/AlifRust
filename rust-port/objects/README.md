# rust-port/objects

The object model, one type family at a time. Slice is the first.

## What the build lane must add to the link line

Wired the way `rust-port/ustr` is, and only in the shipped profile (the reference profile no longer
builds, by design):

- crate: `rust-port/objects`, built with `cargo build --release`, archive
  `rust-port/objects/target/release/libalif_objects.a`
- objects: `rust-port/objects/bridges.o` and `rust-port/objects/switch.o`
- rename step: `rust-port/objects/switch_prep.sh $(OBJ_DIR)/AlifCore/Objects/SliceObject.o
  $(BUILD_DIR)/SliceObject_rustc.o "$(CPP)" $(CPPFLAGS) $(INCLUDES)`, and `SliceObject.o` filtered
  out of the link in favour of `SliceObject_rustc.o`
- symbols the switch owns (these three are what the rename must move to `_cpp`):
  - `alifSlice_new`
  - `alifSlice_unpack`
  - `alifSlice_adjustIndices`

Nothing else changes: the struct, `_alifSliceType_` and the freelist stay in C++, and the builder
`_alifBuildSlice_consume2` was made non-static so the bridge can call it.

## Why the code looks the way it does

`benchmarks/eval/slice-ownership-audit.md` is the contract. The short version: `start` and `stop` are
handed to the builder as new references and stolen, `step` is borrowed, and the null-to-`None`
substitution happens before the reference is taken. The three clamps in `sliceUnpack` are behaviour,
not defensive code. Comments marked "not redundant" are exactly that - do not delete them, and do not
make the three fields uniform.

## Status

The crate builds (`cargo build --release`, warnings only) and both C++ files pass a syntax check
against the shipped profile's flags. It is **not linked yet**, so nothing runs it: no gate has been
taken on the port, and the five slice programs (256-260) are the acceptance once the wiring lands.

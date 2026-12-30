# The AlifMemory mirror: what it is, and the one time it was broken on purpose

The allocator's state is a C++ class, `AlifMemory _alifMem_`, read and written by every allocation:
frag index, fragment block, free-segment list, block pointers, and the two counters. A bridge per field
would put seven crossings on the hottest path in the interpreter, so Rust gets a `#[repr(C)]` mirror and
the offsets are checked against the C++ ones **at memory init**, once, before anything allocates.

    rust-port/objects/src/lib.rs        AlifMemoryMirror, alifRustObjects_memoryLayoutCheck
    source/AlifCore/Objects/AlifMemory.cpp   alifRustC_objects_memoryLayout (offsetof), the call at init

The check returns 0 or the 1-based index of the first field that disagrees, and `alif_mainMemoryInit`
refuses to continue on a non-zero result: a mirror that is wrong is a corrupted heap, and a startup
failure is a far better outcome than a crash an hour later.

## Broken on purpose, once

An assertion that has never fired has not been checked. Setting the expected `objNums` offset to
`+ 8` in Rust produced, on the next run of any program:

    مرآة ذاكرة رست لا تطابق بنية ++C: أول خانة مختلفة رقم 10
    Fatal Alif error: alifMain_init: فشل الحجز في الذاكرة
    (exit 1)

Restored, the binary hash returned to 6d1f28c5 and the gate to 852/0/0. The message names the field
index, so the next person to break it knows which one moved.

## What is still owed before the allocator moves

The counter split - `objAlloc` increments `objNums`, `objFree` decrements it, `dataAlloc`/`dataFree` do
not - is invisible to any program, and it is what the mirror is for. It needs a driver linked against
the real objects. That driver cannot be linked from outside `linuxBuild/Makefile.in`: it needs the
switch objects (`eval_switch.o`, `types_switch.o`) and the `*_rustc.o` objects, which are the Makefile's
business, and replicating that list by hand is the second list this repo has learned not to write.

Recipe for the build lane, to place after the CI run is green:

    target: alloccheck
      object: rust-port/objects/alloc-counter.cpp   (four calls, one assertion)
      inputs: the same objects and archives $(TARGET_ALIF) links, minus build/obj/Alif/alif.o
              (the driver has its own main), plus rust-port/objects/bridges.o and switch.o
      run:    the binary with no arguments; pass on "ALLOC: OK", fail on anything else
      proof:  make alifMem_objFree skip its decrement once, rebuild, confirm the driver fails

`alloc-counter.cpp` is committed with this file so the recipe is not a description of missing code.

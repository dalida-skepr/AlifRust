# Guards: two things that stop a new person, and one build behaviour to know

Written after hitting all three in one session. Each entry says what the guard wants,
what it says when it is not given that, and why the message is not enough on its own.

## 1. `check-expected-source.sh` needs `ALIF_REFERENCE`

Every `.expected` must be re-derivable from the frozen reference. The script looks for a
reference binary and, without one, stops before checking anything:

```
no reference binary at /workspace/refd4d/linuxBuild/build/alif-reference - set ALIF_REFERENCE
```

Set it to a binary whose md5 is in the script's `KNOWN_MD5` list:

```sh
ALIF_REFERENCE=/workspace/alif-main/ref-c6b7d52a/alif bash scripts/check-expected-source.sh
```

**The message that follows this one is misleading.** `build-release.sh` runs the guard and
then reports:

```
FATAL: .expected اتعدّل بلا إعادة اشتقاق من المرجع
```

which reads as "your expectation is stale". The expectation is fine. There was no
reference to derive from. A message that names the wrong cause costs more than no message,
because it sends the reader to look at the file that is correct.

## 2. `check-expected-manifest.sh --record` must be in the same commit

Adding a `.expected` without recording it fails the build with:

```
MISMATCH: الكوميت الأخير فيه N ملف .expected بلا تحديث scripts/expected-manifest.sha256 في نفس الكوميت
```

Recording it after the commit is not enough: the check compares the commit's contents, so
`--record` has to happen before the commit that introduces the file.

## 3. `switch_prep` rewrites source files during the build

The build renames C++ symbols in place. Source files therefore end up newer than the
object files compiled from them, and `check-stale-objects.sh` reports:

```
stale-objects: FAIL - 3 كائنًا متقادمًا
```

Nothing is actually stale; the build itself moved the timestamps. A full rebuild clears it.
This is a property of the build system, not of the change being built: a build that
rewrites its own inputs breaks any cleanliness or determinism check that runs after it.

## Divergences from the reference

`scripts/conformance_known_diffs.txt` lists every program where this build deliberately
differs from the reference. A line carries `deliberate` when the difference is chosen, and
an optional `ref=NNN` recording the reference's exit code. **`ref=` is documentation, not a
check**: the reference is frozen, so testing "does it still crash?" would pass forever and
be a guard with a fixed oracle.

The count matters to anyone reading the project: it is the answer to "how is this build
different from the original", and it should be quoted, not left in a file.

## A new type needs a dealloc, and no guard catches its absence

A type flagged `ALIF_TPFLAGS_HAVE_GC` with no `.dealloc` leaks every instance, and the
leak is invisible to the gate: the programs still pass, the output is unchanged, and only
long runs show the growth. Found on 2027-01-01 when the dict view types were wired up:
`_alifDictKeysType_` and `_alifDictValuesType_` had `HAVE_GC` and no `.dealloc`, so every
`ق.مفاتيح()` leaked its view object. Nothing failed; the gate stayed green throughout.

An automated scan of `source/AlifCore/Objects/*.cpp` finds 7 of 76 types with `HAVE_GC`
and no `.dealloc`. Five are deliberate (statically allocated types whose instances are
never freed, as in the reference). Three are open: `_alifWeakrefProxyType_`,
`_alifWeakrefCallableProxyType_` and `_alifCodeType_`.

The scan reads source text, not execution. It says where to look; it does not prove a
leak. That distinction is the point: a source-level scan is a lead, and a leak claim
needs a measurement.

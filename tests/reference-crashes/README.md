# Programs the C++ reference crashes on and this build runs

The C++ reference implementation dies with `SIGSEGV` (exit 139) on a number of
programs that the language is supposed to support. This build runs them. That is the
one measured advantage this build has over the reference, and until now it was a number
in a report: nothing failed if it went away.

This directory turns it into a check. Each program here:

- **crashes the reference** with exit 139, and
- **runs on this build** with exit 0 and the output in its `.expected` file.

`run.sh` asserts both. If the reference ever starts passing one of these, the witness is
no longer evidence and the run fails with "no longer a witness" rather than passing
quietly.

## How the set was chosen

Every `.alif` under `tests/conformance/` (963 programs) was run through the reference
binary `c6b7d52a6776c41ccaffe8c3f204af7a`. **18 exited 139.** Those 18 were then run
through this build (`a912f6d296d96bf43f3486d4e22bad71`): **6 exit 0 with correct output,
12 still crash.** Only the 6 are here.

The other 12 are not hidden: they are `delete_closure_var`, `dict_unpack_inline_crash`,
`objio29_attr_write_on_reader`, `objjson01_open_file_object`, `objlist02_concat_type`,
`objnum13_float_div_zero`, `objnum14_float_mod_zero`, `objnum15_float_floordiv_zero`,
`objnum16_float_pow_negative`, `objnum17_float_pow_overflow`, `objscope01_free_write`,
and `scope06_global_after_assign`. They crash on both builds, so they prove nothing about
this one.

## Where the expected output comes from

Not from this build. The reference produces no output at all — it crashes — so there is
no reference output to copy. Each `.expected` is derived from the program's own print
statements and the language's documented semantics, and the derivation is written in a
comment at the top of its `.alif`:

- `01_dict_comprehension` — `{ع: ع * 2 لكل ع في مدى(3)}` can only be `{0: 0, 1: 2, 2: 4}`.
- `02_exception_group_star` — one `اطبع` inside the handler, reached once.
- `03_egprep_remainder` — the unmatched handler's group is re-raised and caught outside;
  its type is `خطأ_اساس_مجموعة` and `هل_نوع` is `صح`.
- `04_egprep_two_handlers` — the second handler matches, so it prints once and execution
  continues to `اطبع("بعد")`.
- `05_egprep_handler_raises` — the exception raised inside the handler is re-raised and
  seen by the outer handler as a group.
- `06_starred_unpack` — `أ, *وسط, ج = [1, 2, 3, 4, 5]` gives `1 [2, 3, 4] 5`.

Where a program's output was not derivable this way it was not included, rather than
being copied from this build's behaviour and presented as expected.

## Running

```sh
./run.sh /path/to/alif                       # check this build only
./run.sh /path/to/alif /path/to/reference     # also assert the reference still crashes
```

Exit status is 0 only when every program matches and (when a reference is given) every
one of them still crashes it.

## Recorded limits

These are witnesses, not a fix. The reference crash is a defect in the C++ implementation
and is recorded in `عيوب-الـ-C++-الأصلية.md` and `documents/opcode-gaps.md`. Nothing here
claims the port is complete: `06_starred_unpack` in particular exists because the
reference has no arm for `UNPACK_EX` at all, and the exception-group cases because it has
no block for `CALL_INTRINSIC_2`.

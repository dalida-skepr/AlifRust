# fastsearch-trace: which branch a find/count case actually takes

A test that passes does not say which algorithm answered it. `FastSearch.h` picks between
`defaultFind`, `twoWayFind`/`twoWayCount` and `adaptiveFind` from two numbers, `n` and `m`, and
`adaptiveFind` may hand the rest of the scan to two-way partway through. A case whose comment says
"crosses the handoff" can sit in `defaultFind` forever if the needle is short, and nothing in the
output will say so.

This measures it. `mk_trace.py` reads the real header and inserts print statements after each
function's opening brace and before each dispatch `return`, so the algorithm body is the one in the
tree, unchanged. `gen_drivers.py` wraps that in two drivers, one for 8-bit and one for 16-bit units,
that call the same `findSlice`/`count` entry points the C++ does. `measure.py` feeds them cases and
prints, per case, the branch taken, the handoff when it happens (with `i`, `hits`, `w - i`, `count`),
and the result.

    tools/fastsearch-trace/build.sh          # build into /tmp/fastsearch-trace
    python3 tools/fastsearch-trace/measure.py

What it showed on `tests/conf174_find_count.alif`: every multi-char case takes `defaultFind`, every
one-char case takes `findChar`, and neither `twoWay` nor `adaptiveFind` is ever entered. The
3004-char case does not reach the handoff because `m < 6` in `FASTSEARCH` catches a 4-char needle
first. `tests/conf175_find_handoff.alif` holds the cases that do reach the other branches, and this
script prints which one each of them hits.

Use it again whenever a threshold, not a result, decides behaviour: the branch is the thing the
next port has to preserve, and the result alone cannot show whether it did.

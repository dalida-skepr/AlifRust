#!/bin/sh
# Fails when an opcode of the language has no arm in the Rust dispatch loop.
#
# The expected set is the source of truth, not the code under test:
# source/AlifCore/Include/Main/OpcodeIDs.h. Deriving it from the C++ switch (the
# old benchmarks/eval/opcode-set-cpp.txt) hid real gaps, because an opcode the C++
# handled inside another arm never appeared as a TARGET of its own - opcode 85
# (LOAD_FROM_DICT_OR_DEREF) had no Rust arm while that set called the loop complete.
#
# The 138 names split three ways and the check prints all three:
#   instrument - INSTRUMENTED_* / ENTER_EXECUTOR: never emitted by the compiler.
#   pseudo     - the >=256 block: the compiler lowers these to real jumps.
#   real       - everything the compiler can emit. Each one needs an arm, or a
#                hand-written exception below that says why it does not.
# An empty or short parse is a failure, not a pass.
# Run from the repo root: scripts/check-opcode-coverage.sh
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
python3 - "$root" <<'PY'
import re
import sys

root = sys.argv[1]
hdr = root + '/source/AlifCore/Include/Main/OpcodeIDs.h'
ids = {}
for line in open(hdr, encoding='utf-8'):
    m = re.match(r'\s*#define\s+([A-Z][A-Z0-9_]*)\s+(\d+)\s*$', line)
    if m:
        ids[m.group(1)] = int(m.group(2))
if len(ids) < 100:
    print('OpcodeIDs.h gave %d opcodes: the source of truth did not parse, so this '
          'check would pass while comparing nothing' % len(ids))
    sys.exit(1)

PSEUDO = {
    'JUMP', 'JUMP_IF_FALSE', 'JUMP_IF_TRUE', 'JUMP_NO_INTERRUPT', 'LOAD_CLOSURE',
    'POP_BLOCK', 'SETUP_CLEANUP', 'SETUP_FINALLY', 'SETUP_WITH', 'STORE_FAST_MAYBE_NULL',
}


def kind(name, num):
    if name.startswith('INSTRUMENTED') or name.startswith('MIN_INSTRUMENTED') \
            or name.startswith('MAX_INSTRUMENTED') or name == 'ENTER_EXECUTOR':
        return 'instrument'
    if num >= 256 or name in PSEUDO:
        return 'pseudo'
    return 'real'


src = open(root + '/rust-port/eval/src/evalLoop.rs', encoding='utf-8').read()
rs = set()
for m in re.finditer(r'((?:opcodes::\w+\s*\|\s*)*opcodes::\w+)\s*=>', src):
    rs.update(re.findall(r'opcodes::(\w+)', m.group(1)))

# Every entry is an opcode with no arm, and the reason is a measurement, not a guess.
EXCEPTIONS = {
    'GET_AITER': 'لا كلمات غير متزامنة في اللغة، فالبنية لا تصله (خطأ نسق)',
    'GET_ANEXT': 'لا كلمات غير متزامنة في اللغة، فالبنية لا تصله (خطأ نسق)',
    'GET_YIELD_FROM_ITER': 'لا مولّدات في اللغة، فالبنية لا تصله (خطأ نسق)',
    'GET_AWAITABLE': 'لا كلمات غير متزامنة في اللغة، فالبنية لا تصله (خطأ نسق)',
    'STORE_SLICE': 'المترجم لا يصدره: س[1:3] = [9] يمرّ بمسار آخر ويرفع خطأ_نوع',
    'CALL_INTRINSIC_2': 'يصله خلل* فيجهض 134؛ والمرجع نفسه يسقط 139، مسجَّل انهيارًا (195)',
    'CONVERT_VALUE': 'صيغة م"{س!r}" غير موجودة، فالبنية لا تصله (خطأ نسق)',
    'DELETE_DEREF': 'يصله احذف على متغيّر إغلاق، فيسقط 139 في البنّاءين - عيب لغة مسجَّل',
    'LOAD_COMMON_CONSTANT': 'لم أجد بنية تصدره؛ عدم/صح/خطأ تمرّ بمسار آخر وتعمل',
    'LOAD_FROM_DICT_OR_GLOBALS': 'لم أرصد إصداره؛ قراءة اسم عام في جسم صنف تعمل',
    'MATCH_CLASS': 'لا بيان مطابقة في اللغة، فالبنية لا تصله (خطأ نسق)',
    'SEND': 'لا مولّدات في اللغة، فالبنية لا تصله (خطأ نسق)',
}

groups = {'instrument': [], 'pseudo': [], 'real': []}
for name, num in sorted(ids.items(), key=lambda kv: kv[1]):
    groups[kind(name, num)].append(name)

for label, names in groups.items():
    print('%-10s %3d' % (label, len(names)))

real_missing = [n for n in groups['real'] if n not in rs]
uncovered = [n for n in real_missing if n not in EXCEPTIONS]
for n in real_missing:
    if n in EXCEPTIONS:
        print('known gap: %s (%d) - %s' % (n, ids[n], EXCEPTIONS[n]))
if uncovered:
    print('real opcodes with no Rust arm and no written exception: %d' % len(uncovered))
    for n in uncovered:
        print('  %s (%d)' % (n, ids[n]))
    sys.exit(1)
stale = [n for n in EXCEPTIONS if n in rs]
for n in stale:
    print('stale exception: %s now has an arm; remove it from EXCEPTIONS' % n)
if stale:
    sys.exit(1)
print('opcode coverage: %d opcodes in OpcodeIDs.h = %d instrument + %d pseudo + %d real; '
      '%d real have an arm, %d are written exceptions, %d unaccounted'
      % (len(ids), len(groups['instrument']), len(groups['pseudo']), len(groups['real']),
         len(groups['real']) - len(real_missing), len(real_missing), len(uncovered)))
PY

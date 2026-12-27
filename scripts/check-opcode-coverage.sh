#!/bin/sh
# Fails when the C++ switch implements an opcode the Rust loop has no arm for.
# The Rust loop aborts on an opcode it does not implement, so a gap here is a
# program that runs under the reference build and dies under the shipped one.
# Run from the repo root: scripts/check-opcode-coverage.sh
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
python3 - "$root" <<'PY'
import re, sys
root = sys.argv[1]
cpp = set(re.findall(r'TARGET\((\w+)\)\s*\{',
                     open(root + '/source/AlifCore/Objects/AlifEval.cpp').read()))
src = open(root + '/rust-port/eval/src/evalLoop.rs').read()
rs = set()
for m in re.finditer(r'((?:opcodes::\w+\s*\|\s*)*opcodes::\w+)\s*=>', src):
    rs.update(re.findall(r'opcodes::(\w+)', m.group(1)))
# Known gaps: a name here is a documented exception with its reason, and the
# check still fails on any opcode that is not covered and not listed.
EXCEPTIONS = {
    'EXTENDED_ARG': 'needs a compare in the dispatch head that every instruction '
                    'would pay for; waiting on whether the Alif compiler emits it at all',
}
missing = sorted(cpp - rs)
unexpected = [name for name in missing if name not in EXCEPTIONS]
for name in missing:
    if name in EXCEPTIONS:
        print('known gap: %s - %s' % (name, EXCEPTIONS[name]))
if unexpected:
    print('opcodes in the C++ switch with no Rust arm: %d' % len(unexpected))
    for name in unexpected:
        print('  ' + name)
    sys.exit(1)
print('opcode coverage: %d C++ targets, %d known gaps, nothing unexpected'
      % (len(cpp), len(missing)))
PY

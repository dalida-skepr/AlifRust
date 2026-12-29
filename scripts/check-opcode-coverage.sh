#!/bin/sh
# Fails when an opcode the C++ loop implemented has no arm in the Rust loop.
# The Rust loop aborts on an opcode it does not implement, so a gap here is a
# program that runs under the reference build and dies under the shipped one.
#
# The C++ side is read from benchmarks/eval/opcode-set-cpp.txt, frozen at commit
# d4d5688c: the switch itself was deleted at 3e369395, so reading AlifEval.cpp
# would compare the Rust loop against nothing and pass while proving nothing.
# An empty set is a failure, not a pass.
# Run from the repo root: scripts/check-opcode-coverage.sh
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
python3 - "$root" <<'PY'
import sys
root = sys.argv[1]
frozen = root + '/benchmarks/eval/opcode-set-cpp.txt'
names = [l.strip() for l in open(frozen, encoding='utf-8')
         if l.strip() and not l.strip().startswith('#')]
cpp = set(names)
if not cpp:
    print('the frozen C++ opcode set is empty: %s carries no names, so this check '
          'would pass while comparing nothing' % frozen)
    sys.exit(1)
src = open(root + '/rust-port/eval/src/evalLoop.rs', encoding='utf-8').read()
import re
rs = set()
for m in re.finditer(r'((?:opcodes::\w+\s*\|\s*)*opcodes::\w+)\s*=>', src):
    rs.update(re.findall(r'opcodes::(\w+)', m.group(1)))
# Known gaps: a name here is a documented exception with its reason, and the
# check still fails on any opcode that is not covered and not listed.
EXCEPTIONS = {}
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
print('opcode coverage: %d frozen C++ targets, %d known gaps, nothing unexpected'
      % (len(cpp), len(missing)))
PY

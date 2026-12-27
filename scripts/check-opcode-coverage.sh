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
missing = sorted(cpp - rs)
if missing:
    print('opcodes in the C++ switch with no Rust arm: %d' % len(missing))
    for name in missing:
        print('  ' + name)
    sys.exit(1)
print('opcode coverage: %d C++ targets, all covered' % len(cpp))
PY

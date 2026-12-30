#!/usr/bin/env python3
"""Every opcode the compiler emits must have an arm in the Rust dispatch.

The check this replaces built a C++ counting binary and compared the switch's
TARGET list against the Rust arms. Both halves went with the loop: the frame-default
function is not in AlifEval.cpp any more, so there is no TARGET list to read, and the
DISPATCH histogram has nothing to count. The property it was asserting is still
worth asserting, so it is measured from its two ends instead:

  emitted  what the compiler wrote, from the code-object constructor's ALIF_OPCODE_DUMP
           hook (scripts/opcode_instrument.py). It prints every instruction of every
           code object before quickening, so a branch that never runs still counts -
           that is what "the compiler can emit this" means.
  arms     what the Rust dispatch matches on, read out of rust-port/eval/src/evalLoop.rs
           with the same parser scripts/opcode_coverage.py uses.

A name in the first set and not the second is a program that compiles and then dies in
the loop. Both halves must be non-empty or the check is measuring nothing and would
pass while proving nothing - an empty measurement is a failure here, not a pass.
"""
import argparse
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import opcode_coverage as oc  # noqa: E402  (same-directory import)


# An emitted opcode with no Rust arm is a port hole and fails this check - unless it is
# listed here with the record that says the reference does not run it either. These are
# language defects, not port holes: the C++ loop segfaulted on the same programs.
# documents/opcode-gaps.md owns the rule.
#
# An entry declares what it expects: that the opcode has no arm. The day an arm appears,
# the entry is a lie and this check fails on it, the same way the conformance harness
# learned to call a deliberate-divergence line stale. An exception that outlives its
# reason is worse than no exception, because it hides the next real gap behind a green.
EXCEPTIONS = {
    'CALL_INTRINSIC_2':
        'documents/opcode-gaps.md - emitted for `خلل*`, and the reference segfaults (139) '
        'on every program that emits it; neither loop runs it. '
        'tests/conformance/195_exception_group_star.alif is pinned, never promoted.',
    'MAP_ADD':
        'documents/opcode-gaps.md - emitted for a dict comprehension, and the reference '
        'segfaults (139) on the same program; the port aborts (134). '
        'tests/conformance/210_dict_comprehension.alif is in conformance_known_crashes.txt.',
}


def read_baseline(path):
    ids = set()
    for line in open(path, encoding='utf-8'):
        line = line.strip()
        if line and not line.startswith('#'):
            ids.add(int(line.split()[0]))
    return ids


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--bin', required=True)
    ap.add_argument('--baseline',
                    default=os.path.join(oc.ROOT, 'benchmarks/eval/opcode-emission.txt'))
    ap.add_argument('--set', action='append', default=[])
    args = ap.parse_args()

    binary = args.bin if os.path.isabs(args.bin) else os.path.join(oc.ROOT, args.bin)
    if not os.path.exists(binary):
        print('[fail] no binary at %s' % binary)
        return 1
    sets = oc.program_sets()
    wanted = args.set or ['corpus', 'examples']
    for name in wanted:
        if name not in sets:
            sys.exit('unknown set: %s' % name)

    emit = {}                 # opcode id -> programs that emit it
    no_measure = []
    for name in wanted:
        for path in sets[name]:
            rel = os.path.relpath(path, oc.ROOT)
            ops, err = oc.emitted(binary, path)
            if err:
                no_measure.append((rel, err))
                continue
            for op in ops:
                emit.setdefault(op, set()).add(rel)

    if not emit:
        print('[fail] no opcode was measured at all: %d programs produced no ALIFDUMP '
              'output. Either the dump hook is not in this binary or every program '
              'failed before compiling.' % sum(len(sets[n]) for n in wanted))
        return 1

    names = oc.opcode_names()
    arms = oc.rust_implemented()
    if not arms:
        print('[fail] the Rust dispatch yielded no arms; the parser would pass while '
              'comparing against nothing')
        return 1

    wanted_ids = read_baseline(args.baseline) if os.path.exists(args.baseline) else set()
    if not wanted_ids:
        print('[fail] the pinned baseline is missing or empty: %s' % args.baseline)
        return 1

    new = sorted(set(emit) - wanted_ids)
    gone = sorted(wanted_ids - set(emit))
    unknown = sorted(op for op in emit if op not in names)
    holes = []
    known = []
    for op in sorted(emit):
        name = names.get(op)
        if name is None or name in arms:
            continue
        if name in EXCEPTIONS:
            known.append((op, name))
        else:
            holes.append(op)

    programs = sum(len(sets[n]) for n in wanted)
    print('measured %d opcodes emitted by %d programs (%s)'
          % (len(emit), programs, ', '.join(wanted)))
    print('rust dispatch arms: %d' % len(arms))

    if unknown:
        print('[fail] emitted opcode ids with no name in OpcodeIDs.h: %s'
              % ', '.join(str(op) for op in unknown))
    if new:
        print('[drift] the compiler emits opcodes the pinned baseline does not list:')
        for op in new:
            print('  %s (%d) - %d program(s)' % (names.get(op, '?'), op, len(emit[op])))
    if gone:
        print('[drift] the baseline lists opcodes no measured program emits any more:')
        for op in gone:
            print('  %s (%d)' % (names.get(op, '?'), op))
    for op, name in known:
        print('known gap: %s (%d) - %s' % (name, op, EXCEPTIONS[name]))
    stale = [name for name in sorted(EXCEPTIONS) if name in arms]
    for name in stale:
        print('[stale exception] %s now has a Rust arm: the entry in EXCEPTIONS is a '
              'lie and must go, along with its record' % name)
    if holes:
        print('[port hole] emitted by the compiler, no arm in the Rust dispatch: %d'
              % len(holes))
        for op in holes:
            print('  %s (%d) - %s' % (names.get(op, '?'), op,
                                      ', '.join(sorted(emit[op])[:4])))

    if unknown or new or gone or holes or stale:
        return 1

    print('opcode emission: %d emitted, all in the pinned baseline, %d known language '
          'gaps, nothing unaccounted for' % (len(emit), len(known)))
    if no_measure:
        print('note: %d program(s) produced no measurement' % len(no_measure))
    return 0


if __name__ == '__main__':
    sys.exit(main())

#!/usr/bin/env python3
"""Opcode coverage map: which opcodes the reference compiler emits for a set of
programs, which of those the Rust eval loop implements, and which opcodes no
program in the set reaches.

Two measurements, both from the same instrumented reference build (see
scripts/opcode_instrument.py, which applies the two env-gated hooks):

  emitted   ALIF_OPCODE_DUMP=1 makes the code-object constructor print every
            instruction of every code object it builds, before quickening, with
            the object's filename. Emission is static: an opcode in a branch that
            never runs still counts, which is what "does the corpus reach this
            construct" means.
  executed  ALIF_OPCODE_COUNT=1 makes DISPATCH() count opcodes and print the
            histogram at exit. Counts beyond an empty program's are the ones the
            program itself ran. The C++ loop also rewrites bytecode to specialized
            opcodes at runtime; the Rust loop does not (evalLoop.rs says so), so
            specialized opcodes show up here and never in the emitted column.

Usage:
  python3 scripts/opcode_coverage.py --bin linuxBuild/build/alif-cpp-count \\
      [--set corpus|suite|examples|benchmarks ...] [--out benchmarks/eval/opcode-coverage.md]
"""
import argparse
import glob
import os
import re
import subprocess
import sys
import tempfile
from collections import defaultdict

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..'))
IDS = os.path.join(ROOT, 'source/AlifCore/Include/Main/OpcodeIDs.h')
EVAL_CPP = os.path.join(ROOT, 'source/AlifCore/Objects/AlifEval.cpp')
RUST_EVAL = os.path.join(ROOT, 'rust-port/eval/src/evalLoop.rs')


def opcode_names():
    """id -> NAME from OpcodeIDs.h, ids the loop can see (< 256)."""
    names = {}
    for line in open(IDS, encoding='utf-8', errors='replace'):
        m = re.match(r'#define\s+([A-Z][A-Z0-9_]*)\s+(\d+)\s*$', line)
        if m and int(m.group(2)) < 256:
            names.setdefault(int(m.group(2)), m.group(1))
    return names


def cpp_handlers():
    """Names with a TARGET(...) block in the C++ eval loop."""
    text = open(EVAL_CPP, encoding='utf-8', errors='replace').read()
    return set(re.findall(r'TARGET\(([A-Z][A-Z0-9_]*)\)\s*\{', text))


def rust_implemented():
    """Names the Rust dispatch matches on. Arms run over several lines joined by
    `|`, and a name that is only mentioned in a comment is not an arm: the loop
    aborts through unported() for anything it does not match."""
    out = set()
    if not os.path.exists(RUST_EVAL):
        return out
    text = open(RUST_EVAL, encoding='utf-8', errors='replace').read()
    text = re.sub(r'//[^\n]*', '', text)
    for m in re.finditer(
            r'((?:opcodes::[A-Z][A-Z0-9_]*\s*\|\s*)*opcodes::[A-Z][A-Z0-9_]*)\s*=>', text):
        out.update(re.findall(r'opcodes::([A-Z][A-Z0-9_]*)', m.group(1)))
    return out


def specialized_forms():
    """id -> (name, base) for every opcode the C++ loop produces by rewriting
    bytecode at runtime. The compiler never emits these, so their absence from the
    Rust loop is a speed gap, not a port hole."""
    path = os.path.join(ROOT, 'source/AlifCore/Include/Core/AlifCore_OpcodeMetaData.h')
    out = {}
    if not os.path.exists(path):
        return out
    pat = re.compile(r'\s*([A-Z][A-Z0-9_]*),\s*//\s*([A-Z][A-Z0-9_]*)\s*//\s*(\d+)\s*$')
    for line in open(path, encoding='utf-8', errors='replace'):
        m = pat.match(line)
        if not m:
            continue
        base, name, op = m.group(1), m.group(2), int(m.group(3))
        if op < 256 and base != name:
            out[op] = (name, base)
    return out


def program_sets():
    return {
        'corpus': sorted(glob.glob(os.path.join(ROOT, 'tests/conformance/*.alif'))),
        'suite': sorted(glob.glob(os.path.join(ROOT, 'tests/*.alif'))),
        'examples': sorted(glob.glob(os.path.join(ROOT, 'examples/*.alif'))),
        'benchmarks': sorted(glob.glob(os.path.join(ROOT, 'benchmarks/**/*.alif'),
                                       recursive=True)),
    }


def run(binary, path, env_extra, timeout=30):
    env = dict(os.environ)
    env.update(env_extra)
    try:
        return subprocess.run([binary, path], capture_output=True, timeout=timeout,
                              env=env), None
    except subprocess.TimeoutExpired:
        return None, 'timeout'


def emitted(binary, path):
    """Opcode ids the compiler emitted for this file, from ALIFDUMP lines."""
    proc, err = run(binary, path, {'ALIF_OPCODE_DUMP': '1'})
    if err:
        return set(), err
    want = os.path.abspath(path)
    seen = set()
    any_dump = False
    for line in proc.stderr.decode('utf-8', 'replace').splitlines():
        if not line.startswith('ALIFDUMP\t'):
            continue
        any_dump = True
        _, fname, op = (line.split('\t') + ['', ''])[:3]
        if os.path.abspath(fname) == want:
            seen.add(int(op))
    if not any_dump:
        return set(), 'no ALIFDUMP output'
    return seen, ''


def counts(binary, path):
    proc, err = run(binary, path, {'ALIF_OPCODE_COUNT': '1'})
    if err:
        return {}, err
    out = {}
    for line in proc.stderr.decode('utf-8', 'replace').splitlines():
        m = re.match(r'OPTICK (\d+) (\d+)', line)
        if m:
            out[int(m.group(1))] = int(m.group(2))
    return out, ''


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--bin', required=True)
    ap.add_argument('--set', action='append', default=[])
    ap.add_argument('--out',
                    default=os.path.join(ROOT, 'benchmarks/eval/opcode-coverage.md'))
    ap.add_argument('--write-baseline',
                    help='write the emitted opcode set to this file and exit')
    ap.add_argument('--check-baseline',
                    help='compare the emitted opcode set with this file; exit 1 on '
                         'drift or on an emitted opcode the Rust loop does not match')
    args = ap.parse_args()

    binary = args.bin if os.path.isabs(args.bin) else os.path.join(ROOT, args.bin)
    sets = program_sets()
    wanted = args.set or ['corpus', 'suite', 'examples', 'benchmarks']
    for name in wanted:
        if name not in sets:
            sys.exit('unknown set: %s' % name)

    base_src = os.path.join(tempfile.gettempdir(), 'opcode-baseline.alif')
    with open(base_src, 'w', encoding='utf-8') as f:
        f.write('\n')
    baseline, berr = counts(binary, base_src)
    if berr or not baseline:
        sys.exit('baseline run failed: %s' % (berr or 'no OPTICK output'))

    emit = defaultdict(lambda: defaultdict(set))     # set -> opcode -> programs
    execu = defaultdict(lambda: defaultdict(set))
    notes = []
    for name in wanted:
        for path in sets[name]:
            rel = os.path.relpath(path, ROOT)
            ops, err = emitted(binary, path)
            if err:
                notes.append((rel, 'emitted: ' + err))
            for op in ops:
                emit[name][op].add(rel)
            cnt, cerr = counts(binary, path)
            if cerr:
                notes.append((rel, 'executed: ' + cerr))
            for op, n in cnt.items():
                if n > baseline.get(op, 0):
                    execu[name][op].add(rel)

    names = opcode_names()
    cpp = cpp_handlers()
    rust = rust_implemented()
    special = specialized_forms()
    all_emit = set().union(*[set(emit[n]) for n in wanted]) if wanted else set()
    all_exec = set().union(*[set(execu[n]) for n in wanted]) if wanted else set()

    lines = []
    lines.append('# Opcode coverage map\n')
    lines.append('Generated by `scripts/opcode_coverage.py` against the reference '
                 'build instrumented by `scripts/opcode_instrument.py`. '
                 'Reproduce with:\n')
    lines.append('```\npython3 scripts/opcode_instrument.py --apply   # patches the two '
                 'env-gated hooks, then build\n'
                 'python3 scripts/opcode_coverage.py --bin linuxBuild/build/alif-cpp-count\n'
                 'python3 scripts/opcode_instrument.py --revert\n```\n')
    lines.append('Sets measured: %s (%s programs).\n'
                 % (', '.join(wanted),
                    ', '.join('%s=%d' % (n, len(sets[n])) for n in wanted)))
    lines.append('`emitted` is static: every instruction the compiler put in the '
                 'program\'s own code objects, including branches that never ran. '
                 '`executed` counts only what ran, above what an empty program runs. '
                 'The C++ loop rewrites bytecode to specialized opcodes at runtime '
                 'and the Rust loop never does, so specialized opcodes can appear in '
                 '`executed` and never in `emitted`.\n')

    lines.append('\n## Every opcode\n')
    lines.append('| opcode | id | C++ handler | Rust loop | emitted | executed |')
    lines.append('|---|---|---|--:|--:|--:|')
    for op, nm in sorted(names.items()):
        lines.append('| `%s` | %d | %s | %s | %s | %s |'
                     % (nm, op, 'yes' if nm in cpp else 'no',
                        'yes' if nm in rust else 'NO',
                        ' | '.join(str(len(emit[n].get(op, ()))) or '.'
                                   for n in wanted),
                        ' | '.join(str(len(execu[n].get(op, ()))) or '.'
                                   for n in wanted)))

    never = sorted((op, nm) for op, nm in names.items()
                   if nm in cpp and op not in all_emit and op not in special)
    lines.append('\n## Holes: a C++ handler that no measured program emits\n')
    lines.append('These are the constructs the corpus cannot catch a port hole in, '
                 'because nothing in it compiles to the opcode.\n')
    if never:
        lines.append('| opcode | id | Rust loop |\n|---|---|---|')
        for op, nm in never:
            lines.append('| `%s` | %d | %s |' % (nm, op, 'yes' if nm in rust else 'NO'))
    else:
        lines.append('None.')

    holes = sorted((op, nm) for op, nm in names.items()
                   if op in all_emit and nm not in rust)
    lines.append('\n## Port holes: emitted by the compiler, not matched by the Rust loop\n')
    if holes:
        lines.append('| opcode | id | programs that emit it |\n|---|---|---|')
        for op, nm in holes:
            progs = sorted({p for n in wanted for p in emit[n].get(op, ())})
            sample = ', '.join('`%s`' % p for p in progs[:4])
            more = '' if len(progs) <= 4 else ' (+%d more)' % (len(progs) - 4)
            lines.append('| `%s` | %d | %s%s |' % (nm, op, sample, more))
    else:
        lines.append('None.')

    unhandled = sorted((op, nm) for op, nm in names.items()
                       if nm not in cpp and op in all_exec)
    lines.append('\n## Executed with no C++ handler of its own (specialized rewrites)\n')
    if unhandled:
        lines.append(', '.join('`%s` (%d)' % (nm, op) for op, nm in unhandled))
    else:
        lines.append('None.')

    quick = sorted((op, v[0], v[1]) for op, v in special.items() if op in all_exec)
    lines.append('\n## Specialized forms the reference executed (never emitted, so the '
                 'Rust loop never sees them)\n')
    if quick:
        lines.append('| opcode | id | base opcode |\n|---|---|---|')
        for op, nm, base in quick:
            lines.append('| `%s` | %d | `%s` |' % (nm, op, base))
    else:
        lines.append('None.')

    if notes:
        lines.append('\n## Programs that produced no measurement\n')
        for rel, why in notes:
            lines.append('- `%s`: %s' % (rel, why))

    emitted_lines = ['%d %s' % (op, names.get(op, '?')) for op in sorted(all_emit)]
    if args.write_baseline:
        with open(args.write_baseline, 'w', encoding='utf-8') as f:
            f.write('\n'.join(emitted_lines) + '\n')
        print('[baseline] wrote %d opcodes to %s' % (len(emitted_lines),
                                                     args.write_baseline))
        return 0

    text = '\n'.join(lines) + '\n'
    with open(args.out, 'w', encoding='utf-8') as f:
        f.write(text)
    print('\n'.join(text.splitlines()[-40:]))
    print('\n[wrote %s]' % os.path.relpath(args.out, ROOT))
    if args.check_baseline:
        want = set()
        if os.path.exists(args.check_baseline):
            for line in open(args.check_baseline, encoding='utf-8'):
                line = line.strip()
                if line and not line.startswith('#'):
                    want.add(int(line.split()[0]))
        new = sorted(all_emit - want)
        gone = sorted(want - all_emit)
        if new:
            print('[drift] opcodes the compiler emits that the baseline does not list:')
            for op in new:
                print('  %s (%d)' % (names.get(op, '?'), op))
        if gone:
            print('[drift] baseline opcodes no program emits any more:')
            for op in gone:
                print('  %s (%d)' % (names.get(op, '?'), op))
        # Two different gaps, and only one of them is ours to block on:
        #   blocking - the C++ loop runs the opcode and the Rust loop has no arm,
        #              so a program that works on the reference dies on the port.
        #   named    - the compiler emits it and neither loop runs it (the C++ loop
        #              crashes or skips on that path), so the port is not behind the
        #              reference. Listed, not blocking.
        blocking = [(op, nm) for op, nm in holes if op in all_exec]
        named = [(op, nm) for op, nm in holes if op not in all_exec]
        if blocking:
            print('[port hole] the C++ loop runs this opcode, the Rust loop has no arm:')
            for op, nm in blocking:
                print('  %s (%d)' % (nm, op))
        if named:
            print('[language gap] emitted, but neither loop runs it (does not block):')
            for op, nm in named:
                print('  %s (%d)' % (nm, op))
        if new or gone or blocking:
            return 1
        print('[baseline] no drift, no port hole: %d opcodes' % len(all_emit))
        return 0

    print('[coverage] emitted %d distinct opcodes; %d handlers never emitted; '
          '%d emitted-but-not-in-Rust; %d executed without a handler'
          % (len(all_emit), len(never), len(holes), len(unhandled)))


if __name__ == '__main__':
    sys.exit(main())

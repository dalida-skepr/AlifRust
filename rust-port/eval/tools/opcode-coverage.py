#!/usr/bin/env python3
"""Which opcodes the corpus actually executes, per loop, beyond the startup baseline.

A global counter read is not coverage. The interpreter executes ~72 opcodes before
the program under test runs - the startup module defines classes, imports, raises -
so a plain histogram of a corpus run reports mostly the bootstrap and hides the
program. Measured that way this tree looked like 45 executed opcodes when the real
number is 85, and 39 opcodes recorded as "never reached" turned out to be running
every time.

So this subtracts an empty program first, then reports per opcode:
  emitted   - the file that can emit it (filled in by hand; see the reachability doc)
  rust      - the Rust loop dispatched it during the corpus
  cpp       - the C++ loop dispatched it during the corpus
  beyond    - it was reached by a program, not only by the baseline

Usage:
  rust-port/eval/tools/opcode-coverage.py [--bin PATH] [--corpus GLOB]

Requires a build made with -DALIF_CPP_EVAL_COUNT, otherwise the cpp column is
empty and the report says so instead of pretending the C++ loop ran nothing.
"""
import argparse, glob, json, os, re, subprocess, sys, tempfile

ENV_KEYS = ('ALIF_RUST_COUNT', 'ALIF_RUST_COUNT_ALL')

def counts(binary, path):
    env = dict(os.environ)
    env['ALIF_RUST_COUNT'] = '1'
    env['ALIF_RUST_COUNT_ALL'] = '1'
    proc = subprocess.run([binary, path], capture_output=True, text=True, env=env, timeout=120)
    rust, cpp = set(), set()
    for line in proc.stderr.split('\n'):
        m = re.match(r'\[opcount\] (\d+) (\d+)$', line)
        if m:
            rust.add(int(m.group(1)))
        m = re.match(r'\[cppopcount\] (\d+) (\d+)$', line)
        if m:
            cpp.add(int(m.group(1)))
    return rust, cpp

def main():
    here = os.path.dirname(os.path.abspath(__file__))
    root = os.path.abspath(os.path.join(here, '..', '..', '..'))
    ap = argparse.ArgumentParser()
    ap.add_argument('--bin', default=os.path.join(root, 'linuxBuild', 'build', 'alif'))
    ap.add_argument('--corpus', default=os.path.join(root, 'tests', 'conformance', '*.alif'))
    ap.add_argument('--json', dest='json_out')
    args = ap.parse_args()

    empty = os.path.join(tempfile.mkdtemp(), 'empty.alif')
    open(empty, 'w').write('# empty\n')
    base_rust, base_cpp = counts(args.bin, empty)

    rust, cpp, programs = set(), set(), 0
    for path in sorted(glob.glob(args.corpus)):
        r, c = counts(args.bin, path)
        rust |= r
        cpp |= c
        programs += 1

    if not cpp:
        sys.stderr.write('note: no [cppopcount] lines. Build with -DALIF_CPP_EVAL_COUNT '
                         'or the C++ column is meaningless.\n')

    result = {
        'programs': programs,
        'baseline_rust': sorted(base_rust),
        'baseline_cpp': sorted(base_cpp),
        'rust': sorted(rust),
        'cpp': sorted(cpp),
        'beyond_baseline': sorted(rust - base_rust),
        'never': sorted(set(range(256)) - rust - cpp),
    }
    if args.json_out:
        json.dump(result, open(args.json_out, 'w'), indent=1)
    print(f'programs {programs}')
    print(f'baseline (empty program): rust {len(base_rust)} cpp {len(base_cpp)}')
    print(f'corpus: rust {len(rust)} cpp {len(cpp)}')
    print(f'reached beyond baseline: {len(result["beyond_baseline"])} {result["beyond_baseline"]}')

if __name__ == '__main__':
    main()

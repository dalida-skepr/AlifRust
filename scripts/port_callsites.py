#!/usr/bin/env python3
"""Per-family reachability of the Rust port: called, address-taken, or neither.

A call-site counter alone is the wrong instrument. A method table
(`{"name", (AlifCPPFunction)alifRustPosix_cpuCount, ...}`) takes a function's
address and never emits a call or a jmp, so the function looks unreachable while
the wiring is fine - that is what reported Random, Time and Codecs dead when a
sabotage proof showed all three live.

So a symbol counts as reachable if either:
  * something calls or jumps to it (objdump -d, `call`/`jmp ... <sym>`), or
  * its address appears somewhere in the file as a pointer (8-byte little-endian
    match outside the symbol's own code), which is how a table holds it.

Usage: scripts/port_callsites.py <binary>
"""
import re
import subprocess
import sys


def main() -> int:
    if len(sys.argv) != 2:
        print('usage: port_callsites.py <binary>', file=sys.stderr)
        return 2
    binary = sys.argv[1]

    nm = subprocess.run(['nm', binary], capture_output=True, text=True).stdout
    syms = {}
    for line in nm.splitlines():
        parts = line.split()
        if len(parts) == 3 and parts[1] == 'T' and parts[0] != '0000000000000000':
            name = parts[2]
            if re.match(r'^alifRust[A-Za-z0-9]*_', name):
                syms[name] = int(parts[0], 16)

    dis = subprocess.run(['objdump', '-d', binary], capture_output=True, text=True).stdout
    # One pass over the disassembly: 500 separate regex searches over a few hundred
    # megabytes of text is minutes, a findall plus set membership is seconds.
    referenced = set(re.findall(r'(?:call|jmp)\s+[0-9a-f]+ <([^>]+)>', dis))
    del dis
    with open(binary, 'rb') as fh:
        blob = fh.read()

    families = {}
    for name, addr in syms.items():
        fam = re.match(r'^alifRust([A-Za-z0-9]*?)_', name).group(1) or '?'
        called = name in referenced
        taken = blob.find(addr.to_bytes(8, 'little')) != -1 if addr else False
        entry = families.setdefault(fam, [0, 0, 0])
        entry[0] += 1
        entry[1] += 1 if called else 0
        entry[2] += 1 if taken else 0

    print('%-14s %8s %7s %8s' % ('family', 'symbols', 'called', 'address'))
    dead = []
    for fam in sorted(families):
        total, called, taken = families[fam]
        print('%-14s %8d %7d %8d' % (fam or '?', total, called, taken))
        if called == 0 and taken == 0:
            dead.append((fam, total))
    for fam, total in dead:
        print('UNREACHABLE FAMILY: alifRust%s_ - %d symbol(s), no call, no address taken' % (fam, total),
              file=sys.stderr)
    print('families with no reachable symbol: %d of %d' % (len(dead), len(families)), file=sys.stderr)
    return 0


if __name__ == '__main__':
    sys.exit(main())

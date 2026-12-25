#!/usr/bin/env python3
"""Survey AlifParser.cpp rule functions and report how many follow the plain
pegen template that a mechanical Rust transcription can handle."""
import re, sys, json

src = open('/workspace/alif/source/AlifCore/Objects/AlifParser.cpp', encoding='utf-8').read()

# split into function bodies: <ret> name(AlifParser* _p) { ... }
funcs = []
for m in re.finditer(r'\n(?:static\s+)?([A-Za-z_][\w\*]*)\s+(\w+)\(AlifParser\* _p\)\s*\{', src):
    start = m.end()
    depth = 1; i = start
    while i < len(src) and depth:
        if src[i] == '{': depth += 1
        elif src[i] == '}': depth -= 1
        i += 1
    body = src[start:i-1]
    funcs.append((m.group(2), body))

feat = {
    'loop': lambda b: 'alifParserEngine_insertMemo' in b or '_loop' in b,
    'memo': lambda b: 'isMemorized' in b,
    'lookahead': lambda b: 'lookahead' in b,
    'err': lambda b: 'RAISE_' in b or 'raiseError' in b,
    'checkpoint': lambda b: 'checkpoint' in b.lower() or 'tokenMetadata' in b,
    'goto': lambda b: 'goto' in b,
    'rawptr': lambda b: '->V.' in b,
}
stats = {k: 0 for k in feat}
plain = []
for name, body in funcs:
    flags = [k for k, f in feat.items() if f(body)]
    for k in flags: stats[k] += 1
    if not flags: plain.append(name)

print(f"rules found: {len(funcs)}")
for k, v in stats.items():
    print(f"  uses {k}: {v}")
print(f"plain (no loops/memo/lookahead/errors/checkpoints/goto): {len(plain)}")
print("  " + ", ".join(plain[:25]))

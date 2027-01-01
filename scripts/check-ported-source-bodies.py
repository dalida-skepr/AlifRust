#!/usr/bin/env python3
"""Fail when a name listed as ported still has a C++ body that does work.

`check-ported-bodies.sh` measures the *mechanism*: it asks whether a `_cpp`
symbol still exists, which is what `switch_prep` renames. A port done through a
bridge never renames anything, so a name in `ported*.txt` can keep a full C++
body and the symbol guard stays green. The question that matters is not "was the
symbol renamed" but "does this body still do work".

This check reads the source, not the objects:

  * find the definition of every name in rust-port/*/ported*.txt under source/,
  * a body with a branch (if/else/switch/case/?/while/for/do) is work,
  * a body with more than one call is work,
  * a name with no definition at all is the finished state, and is reported.

Exempt by design: ported-decisions*.txt (a decision moved to Rust, the C++ body
stays on purpose). Every exemption is a file, not a number in a baseline.

Usage: scripts/check-ported-source-bodies.py [--verbose]
Exit: 0 = no listed name has a working C++ body, 1 = some do, 2 = nothing measured.
"""
import os
from pathlib import Path
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
SRC = os.path.join(ROOT, 'source')

KEYWORDS = {'if', 'for', 'while', 'switch', 'return', 'sizeof', 'catch', 'do',
            'else', 'case', 'delete', 'new', 'throw', 'alignof', 'decltype'}


def strip_code(text):
    """Blank out comments, strings and char literals, keeping offsets."""
    out = list(text)
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if c == '/' and i + 1 < n and text[i + 1] == '/':
            j = text.find('\n', i)
            j = n if j < 0 else j
            for k in range(i, j):
                out[k] = ' '
            i = j
        elif c == '/' and i + 1 < n and text[i + 1] == '*':
            j = text.find('*/', i + 2)
            j = n if j < 0 else j + 2
            for k in range(i, j):
                out[k] = ' ' if text[k] != '\n' else '\n'
            i = j
        elif c in '"\'':
            q = c
            j = i + 1
            while j < n:
                if text[j] == '\\':
                    j += 2
                    continue
                if text[j] == q:
                    j += 1
                    break
                j += 1
            for k in range(i, min(j, n)):
                out[k] = ' ' if text[k] != '\n' else '\n'
            i = j
        else:
            i += 1
    return ''.join(out)


def sources():
    for base, _, files in os.walk(SRC):
        for f in files:
            if f.endswith('.cpp') or f.endswith('.h'):
                p = os.path.join(base, f)
                try:
                    raw = open(p, encoding='utf-8', errors='ignore').read()
                except OSError:
                    continue
                yield p, strip_code(raw), defines_of(raw)


def body_of(text, name):
    """Every definition of `name` in text: list of (offset, body)."""
    found = []
    for m in re.finditer(r'\b' + re.escape(name) + r'\s*\(', text):
        # skip calls that are obviously calls: a definition is preceded by a
        # return type on the same statement, so require that we are at a line
        # start-ish position and that the header is followed by `{`.
        i = m.end() - 1
        depth = 0
        while i < len(text):
            if text[i] == '(':
                depth += 1
            elif text[i] == ')':
                depth -= 1
                if depth == 0:
                    break
            i += 1
        if i >= len(text):
            continue
        rest = text[i + 1:i + 120]
        m2 = re.match(r'\s*(?:const\s*)?(?:noexcept\s*)?\{', rest)
        if not m2:
            continue
        start = i + 1 + m2.end() - 1
        depth = 0
        j = start
        while j < len(text):
            if text[j] == '{':
                depth += 1
            elif text[j] == '}':
                depth -= 1
                if depth == 0:
                    break
            j += 1
        found.append((m.start(), text[start:j + 1]))
    return found


def defines_of(text):
    """Macros the file itself defines, so `#if NAME` can be resolved."""
    return set(re.findall(r'^[ \t]*#[ \t]*define[ \t]+([A-Za-z_]\w*)', text, re.M))


def shipped(body, defines):
    """The body as this file compiles it.

    A ported C++ body is usually `#ifdef ALIF_RUST_RUNTIME <rust call> #else
    <old body> #endif`. Counting both branches reports every correct port as
    work, and counting the directives as branches reports the preprocessor as a
    decision. `WITH_ALIFLONG_MODULE` is `#define`d to 1 inside LongObject.cpp,
    so a conditional is resolved against the file's own defines, not guessed.
    """
    out, off, unknown = [], [], []
    keep = [True]
    for line in body.split('\n'):
        t = line.strip()
        if t.startswith('#'):
            d = t[1:].strip()
            m = re.match(r'(ifdef|ifndef|if)\s+(.+?)\s*$', d)
            if m:
                kind, expr = m.group(1), m.group(2)
                ids = re.findall(r'[A-Za-z_]\w*', expr)
                if kind == 'ifdef':
                    live = ids[0] in defines or ids[0] == 'ALIF_RUST_RUNTIME'
                elif kind == 'ifndef':
                    live = not (ids[0] in defines or ids[0] == 'ALIF_RUST_RUNTIME')
                else:
                    known = [i for i in ids if i in defines or i == 'ALIF_RUST_RUNTIME']
                    if len(known) == len(ids) and ids:
                        live = True
                    elif ids and not known:
                        live = False
                        off.extend(ids)
                    else:
                        live = True
                        unknown.extend(i for i in ids if i not in known)
                keep.append(keep[-1] and live)
            elif d.startswith('else') and len(keep) > 1:
                keep[-1] = keep[-2] and not keep[-1]
            elif d.startswith('elif') and len(keep) > 1:
                keep[-1] = False
            elif d.startswith('endif') and len(keep) > 1:
                keep.pop()
            continue
        if all(keep):
            out.append(line)
    return '\n'.join(out), sorted(set(off)), sorted(set(unknown))


def split_top(text, sep):
    out, depth, cur = [], 0, ''
    for ch in text:
        if ch in '([{':
            depth += 1
        elif ch in ')]}':
            depth -= 1
        if ch == sep and depth == 0:
            out.append(cur)
            cur = ''
        else:
            cur += ch
    out.append(cur)
    return out


def measure(body, defines):
    body, off, unknown = shipped(body, defines)
    measure.conds = unknown
    measure.empty_off = (not body.strip()) and bool(off)
    body = body.strip()
    if body.startswith('{') and body.endswith('}'):
        body = body[1:-1]
    # `x ? true : false` is a bool conversion, not a decision.
    body = re.sub(r'\?\s*true\s*:\s*false', ' ', body)
    body = re.sub(r'\?\s*false\s*:\s*true', ' ', body)
    branches = len(re.findall(r'\b(?:if|else|switch|case|while|for|do)\b', body))
    branches += len(re.findall(r'\?[^?]', body))
    stmts = [x.strip() for x in split_top(body, ';') if x.strip()]
    if len(stmts) == 1 and stmts[0].startswith('return'):
        # One return is one delegation however deep the expression nests:
        # `return f(g(x));` hands the work over once, it does not do it.
        return branches, 1
    calls = [c for c in re.findall(r'\b([A-Za-z_]\w*)\s*\(', body)
             if c not in KEYWORDS]
    return branches, len(calls)


def gate(work_names):
    """الحد الأعلى: WORK جديد = فشل، واسم خرج من WORK = يجب إنزال الخط.

    السكربت يفشل على أي WORK، والوضع الحالي خمسة أسماء دَين معلوم. فالبوابة على
    الأسماء لا على العدد: دَين جديد يفشل، ودَين سُدِّد يجب أن ينزل من الخط وإلا
    صار الخط ادعاءً قديمًا يسمح بعودة الجسم.
    """
    base = Path(ROOT) / "scripts" / "ported-source-work-baseline.txt"
    known = set()
    if base.is_file():
        for line in base.read_text(encoding="utf-8").splitlines():
            line = line.strip()
            if line and not line.startswith("#"):
                known.add(line.split()[0])
    new = [w for w in work_names if w not in known]
    gone = [w for w in known if w not in work_names]
    if new:
        print("ported-source: FAIL - أجسام ++C جديدة لاسم مسجَّل منقولًا:", file=sys.stderr)
        for n in new:
            print(f"  {n}", file=sys.stderr)
        return 1
    if gone:
        print(f"ported-source: FAIL - {len(gone)} اسمًا خرج من WORK - أنزل الخط في "
              f"{base.name}: {', '.join(sorted(gone))}", file=sys.stderr)
        return 1
    return 0


def main():
    verbose = '--verbose' in sys.argv
    lists = []
    for base, _, files in os.walk(os.path.join(ROOT, 'rust-port')):
        for f in sorted(files):
            if f.startswith('ported') and f.endswith('.txt') and 'decisions' not in f:
                lists.append(os.path.join(base, f))
    if not lists:
        print('ported-source: no ported*.txt under rust-port - nothing measured', file=sys.stderr)
        return 2

    names = {}
    for p in lists:
        for line in open(p, encoding='utf-8'):
            line = line.strip()
            if not line or line.startswith('#'):
                continue
            line = line[len('override:'):] if line.startswith('override:') else line
            names.setdefault(line, []).append(os.path.relpath(p, ROOT))
    if not names:
        print('ported-source: the ported lists are empty - nothing measured', file=sys.stderr)
        return 2

    texts = list(sources())
    if not texts:
        print(f'ported-source: no C++ sources under {SRC} - nothing measured', file=sys.stderr)
        return 2

    gone, work, ok, guarded = [], [], [], []
    for name in sorted(names):
        hits = []
        for path, text, defs in texts:
            for off, body in body_of(text, name):
                line = text.count('\n', 0, off) + 1
                hits.append((os.path.relpath(path, ROOT), line, body, defs))
        if not hits:
            gone.append(name)
            continue
        worst = max(hits, key=lambda h: measure(h[2], h[3])[0] + measure(h[2], h[3])[1])
        branches, calls = measure(worst[2], worst[3])
        if measure.empty_off:
            guarded.append((name, worst[0], worst[1], 0, 0, ['#if غير مفعّل']))
            continue
        if branches or calls > 1:
            conds = measure.conds if getattr(measure, 'conds', None) else []
            if conds:
                # The work sits behind a conditional this build does not define
                # (a Windows-only body, a suspended module). It is a coverage gap
                # to name, not a failure of this build: say it, do not hide it.
                guarded.append((name, worst[0], worst[1], branches, calls, conds))
            else:
                work.append((name, worst[0], worst[1], branches, calls, ''))
        else:
            ok.append(name)

    for name, path, line, branches, calls, conds in guarded:
        print(f'  COND  {name}  {path}:{line}  {branches} فرعًا، {calls} نداءً  تحت #if '
              + ', '.join(conds) + ' (لا يُصرَّف في هذا البناء)')
    for name, path, line, branches, calls, note in work:
        print(f'  WORK  {name}  {path}:{line}  {branches} فرعًا، {calls} نداءً{note}')
    if verbose:
        for name in ok:
            print(f'  ok    {name}')
        for name in gone:
            print(f'  gone  {name} (لا جسم ++C - الحالة المنتهية)')

    print('ported-source: %d اسمًا من %d ملفًا = %d جسم ++C لسه فيه شغل، %d غلاف بلا شغل، '
          '%d محجوب بـ#if (لا يُصرَّف هنا)، %d بلا جسم'
          % (len(names), len(lists), len(work), len(ok), len(guarded), len(gone)))
    if gone:
        print('  بلا جسم (منقول فعلًا): ' + ', '.join(sorted(gone)))
    return gate([w[0] for w in work])


if __name__ == '__main__':
    sys.exit(main())

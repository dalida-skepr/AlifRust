#!/usr/bin/env python3
"""يصنّف جسم ++C لكل اسم منقول: شيم تفويض أم جسم حقيقي.

المشكلة التي وُلد لأجلها: حارس `check-ported-bodies.sh` كان يعدّ «الجسم موجود»
فيسأل عن ٥٤ اسمًا، وأغلبها أغلفة سطر واحد تنادي رست — وهي الحالة الطبيعية لأي
اسم منقول لا يزال ++C يناديه. الحارس الذي لا يفرّق بين «جسم» و«تفويض» يولّد
ضوضاء تقتل الإشارة: واحد حقيقي يغرق في ثلاثة وخمسين كاذبًا.

القاعدة (قابلة للقياس لا للحدس):
  شيم  = الجسم يفوّض إلى `alifRust*`، ولا تفرّع فيه (`if`/`for`/`while`/`switch`/
          `case`/`?:`)، وعباراته ≤ 3.
  حقيقي = كل ما عدا ذلك: فيه تفرّع واحد على الأقل، أو لا يفوّض إلى رست أصلًا.

الاستخدام:  names on stdin  ⇒  `name<TAB>shim|real|missing`
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SOURCE = os.path.join(ROOT, 'source')

BRANCH = re.compile(r'\b(if|for|while|switch)\s*\(|\bcase\b')
# `?:` بين قيمتين حرفيتين من نفس النوع تحويل لا قرار: `x ? true : false` هو
# `int -> bool`. عدّه تفرّعًا يجعل أغلفة التفويض أجسامًا حقيقية — وقعت فعلًا في
# `jump_thread`. أما فرعان مختلفان ذوا معنى (اسم، نداء، تعبير) فهو قرار.
TERNARY = re.compile(r'\?\s*([^?:;]*?)\s*:\s*([^?:;]*)')
LITERALS = {'true', 'false', '0', '1', '-1'}


def is_conversion(match):
    a = match.group(1).strip()
    b = match.group(2).strip()
    if a == b:
        return True
    if a in ('true', 'false') and b in ('true', 'false'):
        return True
    if re.fullmatch(r'-?\d+', a) and re.fullmatch(r'-?\d+', b):
        return True
    return False


def has_branch(inner):
    if BRANCH.search(inner):
        return True
    return any(not is_conversion(m) for m in TERNARY.finditer(inner))
RUST_CALL = re.compile(r'\balifRust\w+\s*\(')
MAX_STATEMENTS = 3


def strip_comments(text):
    out = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if c == '/' and i + 1 < n and text[i + 1] == '/':
            j = text.find('\n', i)
            j = n if j < 0 else j
            i = j
        elif c == '/' and i + 1 < n and text[i + 1] == '*':
            j = text.find('*/', i + 2)
            j = n if j < 0 else j + 2
            out.append('\n' * text.count('\n', i, j))
            i = j
        elif c in '"\'':
            q, j = c, i + 1
            while j < n:
                if text[j] == '\\':
                    j += 2
                    continue
                if text[j] == q:
                    j += 1
                    break
                j += 1
            out.append(text[i:j])
            i = j
        else:
            out.append(c)
            i += 1
    return ''.join(out)


SIG = re.compile(r'^[A-Za-z_][A-Za-z0-9_ \*&:<>,]*?\b([A-Za-z_]\w*)\s*\(', re.M)


def bodies(path):
    """(name, body) لكل تعريف دالة في الملف."""
    raw = strip_comments(open(path, encoding='utf-8', errors='ignore').read())
    for m in SIG.finditer(raw):
        name = m.group(1)
        if name in ('if', 'for', 'while', 'switch', 'return', 'sizeof'):
            continue
        i = raw.find('(', m.start())
        depth = 0
        while i < len(raw):
            if raw[i] == '(':
                depth += 1
            elif raw[i] == ')':
                depth -= 1
                if depth == 0:
                    break
            i += 1
        j = i + 1
        while j < len(raw) and raw[j] in ' \t\r\n':
            j += 1
        if j >= len(raw) or raw[j] != '{':
            continue
        depth, k = 0, j
        while k < len(raw):
            if raw[k] == '{':
                depth += 1
            elif raw[k] == '}':
                depth -= 1
                if depth == 0:
                    break
            k += 1
        yield name, raw[j:k + 1]


def classify(body):
    inner = body.strip()
    if inner.startswith('{'):
        inner = inner[1:]
    if inner.endswith('}'):
        inner = inner[:-1]
    if has_branch(inner):
        return 'real'
    if not RUST_CALL.search(inner):
        return 'real'
    statements = [s for s in inner.split(';') if s.strip()]
    return 'shim' if len(statements) <= MAX_STATEMENTS else 'real'


def main():
    # الاسم هو أول كلمة في السطر: ملفات `ported*.txt` تحمل تعليقًا بعده
    # (`UStrIter_next      # القرار في ...`)، و`join` في الحارس يأخذ الحقل الأول
    # تلقائيًا. لو أخذنا السطر كاملًا لصار الاسم لا يطابق تعريفًا في الشجرة.
    wanted = {line.split()[0] for line in sys.stdin if line.split()}
    found = {}
    for dirpath, _, files in os.walk(SOURCE):
        for fn in files:
            if not fn.endswith('.cpp'):
                continue
            path = os.path.join(dirpath, fn)
            try:
                for name, body in bodies(path):
                    if name in wanted and name not in found:
                        found[name] = classify(body)
            except OSError:
                continue
    for name in sorted(wanted):
        print('%s\t%s' % (name, found.get(name, 'missing')))


if __name__ == '__main__':
    main()

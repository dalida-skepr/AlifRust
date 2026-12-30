#!/usr/bin/env python3
"""جسران بنفس الاسم وتوقيعين مختلفين = اختطاف صامت لدلالة لين تانية.

`--allow-multiple-definition` في ربط لينكس لا يكشف المكرر، بل **يختار واحدًا بهدوء**.
حدث فعلًا: `alifRustC_objects_errSetString(AlifObject*, const char*)` في
`bridges_numeric.cpp` و`(AlifIntT, const char*)` في `bridges_abstract.cpp`؛ الرابط أخذ
واحدًا، فنداءات لين الأرقام مرّرت مؤشر استثناء فقُرئ كـ«نوع» (المؤشر ≠ ٠) ⇒ `ValueError`
بدل `OverflowError`. برنامجان سقطا في البوابة، لا في الربط.

الفحص **بالتوقيع لا بالاسم**: نفس الاسم بنفس التوقيع في ملفين مكرر أيضًا، لكنه ليس
اختطافًا؛ نفس الاسم بتوقيعين مختلفين هو العيب.

الخروج: 0 نضيف، 1 تعارض توقيعات، 2 تعذّر الفحص.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUST = os.path.join(ROOT, 'rust-port')

# تعريف: نوع الإرجاع + الاسم + الأقواس + جسم يبدأ بـ{
DEF = re.compile(
    r'([A-Za-z_][A-Za-z0-9_\s\*]*?)\b(alifRustC_[A-Za-z0-9_]+|_alif[A-Za-z0-9_]+)\s*'
    r'\(([^;{}()]*)\)\s*\{', re.S)


def strip_names(params):
    """يشيل أسماء المعاملات ويبقي الأنواع: `AlifObject* _o` ⇒ `AlifObject*`."""
    out = []
    for p in params.split(','):
        p = ' '.join(p.split())
        if not p or p == 'void':
            out.append(p)
            continue
        parts = p.split(' ')
        if len(parts) > 1 and re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]*', parts[-1]):
            parts = parts[:-1]
        out.append(' '.join(parts))
    return ', '.join(out)


def main():
    seen = {}
    files = 0
    defs = 0
    for dirpath, _, names in os.walk(RUST):
        if 'target' in dirpath.split(os.sep):
            continue
        for n in sorted(names):
            if not n.endswith('.cpp'):
                continue
            # ملفات `*_def.cpp` في rust-port/modules جسور باسم آخر: لينك ويندوز مسك
            # تعريفين مكررين فيها (time_def، signal_def) لا الحارس. الفحص يشملها.
            if not (n.startswith('bridges') or n.startswith('switch') or '_def' in n):
                continue
            path = os.path.join(dirpath, n)
            rel = os.path.relpath(path, ROOT)
            text = open(path, encoding='utf-8', errors='replace').read()
            files += 1
            for m in DEF.finditer(text):
                ret, name, params = m.group(1), m.group(2), m.group(3)
                sig = '%s (%s)' % (' '.join(ret.split()), strip_names(params))
                defs += 1
                seen.setdefault(name, []).append((rel, sig))

    # التكرار المتماثل أيضًا عيب: نفس الاسم في ملفين يعني تعريفين في نفس الهدف،
    # ولينكس يمرّره بـ--allow-multiple-definition بينما ويندوز يعطي LNK2005.
    # كل انقسام ملف ينتج هذا الصنف، فالحارس يمسكه بالاسم لا بالتوقيع.
    # تعريف جسر في source/ مخالفة بنيوية: مكان تعريفات الجسور rust-port/**/bridges*.cpp.
    # الانقسام ينقل التعريف ويترك الأصل، فيبقى التعريفان ويختار الرابط واحدًا بهدوء.
    # جسر ينادي نفسه: غلاف حول دالة ++C يكتب `return alifRustC_X(...)` داخل جسم
    # `alifRustC_X` نفسه - نداء تكراري بلا نهاية، لا خطأ تصريف. حدث فعلًا مع
    # alifRustC_eval_exceptionHandler (void* ← AlifCodeObject*).
    recursive = []
    for dirpath, _, names in os.walk(RUST):
        if 'target' in dirpath.split(os.sep):
            continue
        for n in sorted(names):
            if not n.endswith('.cpp'):
                continue
            # ملفات `*_def.cpp` في rust-port/modules جسور باسم آخر: لينك ويندوز مسك
            # تعريفين مكررين فيها (time_def، signal_def) لا الحارس. الفحص يشملها.
            if not (n.startswith('bridges') or n.startswith('switch') or '_def' in n):
                continue
            path = os.path.join(dirpath, n)
            text = open(path, encoding='utf-8', errors='replace').read()
            for m in DEF.finditer(text):
                name = m.group(2)
                body = text[m.end():m.end() + 4000]
                depth = 1
                cut = len(body)
                for i, ch in enumerate(body):
                    if ch == '{':
                        depth += 1
                    elif ch == '}':
                        depth -= 1
                        if depth == 0:
                            cut = i
                            break
                if re.search(r'\b%s\s*\(' % re.escape(name), body[:cut]):
                    recursive.append('%s: %s' % (os.path.relpath(path, ROOT), name))

    # جسر معرَّف في source/ وفي ملف جسور معًا: التعريفان في الهدف نفسه، والرابط
    # يختار واحدًا بهدوء. التعريف في source/ وحده مشروع (ملفات `*_switch.cpp` تملك
    # الأسماء الأصلية، و٤٢٨ تعريفًا تعيش هناك) - فالقاعدة على التقاطع لا على الموضع.
    stray = []
    src = os.path.join(ROOT, 'source')
    for dirpath, _, names in os.walk(src):
        for n in sorted(names):
            if not n.endswith('.cpp'):
                continue
            path = os.path.join(dirpath, n)
            text = open(path, encoding='utf-8', errors='replace').read()
            for m in DEF.finditer(text):
                name = m.group(2)
                # `alifRustC_` وحده. أما `_alif*` فتعريفه في ملف جسور **مقصود**: هو كيف
                # تأخذ لينة رست اسم ++C الأصلي بلا تعديل مواقع النداء (١٤ حالة اليوم،
                # مثل `_alifRuntime_initialize` في runtime/bridges.cpp مقابل
                # AlifLifeCycle.cpp). حارس يعدّها تعارضًا يطبع ١٤ سطرًا كاذبًا ويُقفل.
                if name.startswith('alifRustC_') and name in seen:
                    where = ', '.join(sorted({rel for rel, _ in seen[name]}))
                    stray.append('%s: %s (also in %s)'
                                 % (os.path.relpath(path, ROOT), name, where))

    def platform_pair(rels):
        # الاستثناء الوحيد المقبول: ملفان لا يُصرَّفان في الهدف نفسه أبدًا - بديلان
        # بالمنصة (`*_posix.cpp` و`*_win.cpp`). التعليل هنا لا في تعليق على المدخل:
        # أي زوج غير مطابق للقاعدة يُعدّ تعارضًا.
        if len(rels) != 2:
            return False
        a, b = sorted(rels)
        if a.endswith('_posix.cpp') and b.endswith('_win.cpp') \
                and a[:-len('_posix.cpp')] == b[:-len('_win.cpp')]:
            return True
        # النمط الثاني في الشجرة: الملف الأساسي هو طرف POSIX (time_def.cpp) والنظير
        # `time_def_win.cpp`. نفس المنطق: واحد منهما فقط يدخل هدفًا واحدًا.
        if b.endswith('_win.cpp') and a == b[:-len('_win.cpp')] + '.cpp':
            return True
        return False

    clashes = {}
    for n, v in seen.items():
        rels = {rel for rel, _ in v}
        sigs = {sig for _, sig in v}
        if len(rels) > 1 and platform_pair(rels) and len(sigs) == 1:
            continue
        if len(sigs) > 1 or len(rels) > 1:
            clashes[n] = v
    if recursive:
        print('FATAL: %d bridge(s) call themselves - a wrapper whose body calls its own name:'
              % len(recursive), file=sys.stderr)
        for item in recursive:
            print('  %s' % item, file=sys.stderr)
        print('  That is infinite recursion on any platform that resolves the call to this '
              'definition, and a duplicate symbol where it does not.', file=sys.stderr)
        return 1
    if stray:
        print('FATAL: %d bridge name(s) defined both in source/ and in a bridge file:'
              % len(stray), file=sys.stderr)
        for item in stray:
            print('  %s' % item, file=sys.stderr)
        return 1
    if clashes:
        print('FATAL: %d symbol(s) defined in more than one file (or with different '
              'signatures):' % len(clashes),
              file=sys.stderr)
        for name in sorted(clashes):
            print('  %s' % name, file=sys.stderr)
            for rel, sig in clashes[name]:
                print('    %s: %s' % (rel, sig), file=sys.stderr)
        print('  The linker takes one of them silently (--allow-multiple-definition) and the '
              'other lane calls it with the wrong shape.', file=sys.stderr)
        return 1
    print('check-bridge-signatures: %d definitions in %d bridge files, no name carries two '
          'signatures' % (defs, files))
    return 0


if __name__ == '__main__':
    sys.exit(main())

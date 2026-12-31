#!/usr/bin/env python3
"""`unsigned long` في جسر `extern "C"` = بايتات تُكتب بمقاس وتُقرأ بمقاس آخر.

`alifRustC_exceptions_layout(unsigned long* _out)` كتب ثمانية أعداد ٣٢ بت على MSVC في
مصفوفة خطوتها ٦٤ بت، فقرأت رست `88 | (32 << 32)` = ١٣٧٤٣٨٩٥٣٥٦٠ بدل ٨٨. على لينكس
`unsigned long` ٦٤ بت فما ظهر شيء. هذا تلف ذاكرة صامت، لا انفجار: القيم تُقرأ وتُكتب في
غير موضعها ويظهر العطل في مكان آخر تمامًا.

القاعدة: المعامل لا يكون نوعًا عرضه يختلف بين LP64 وMSVC. `int64_t`/`uint64_t`/`size_t`
هي الشكل المفضّل (ضمانة معيار). `long long` مقبولة لأنها ٦٤ بت على المنصتين، لكنها اتفاق
عُرف لا ضمانة معيار: الجسور الجديدة تُكتب بـ`int64_t` من أول مرة. `long`/`unsigned long`
مرفوضة.

`c_long`/`c_ulong` في الجانب الآخر: الحارس كان يمسح `.cpp` وحده، و`rust-port` فيه
٥٣ موضعًا بـ`c_long`/`c_ulong` (objects/src/long.rs ٢٦، long_numeric.rs ٩، range.rs ٨،
cli/src/bridges.rs ٥، cli/src/lib.rs ٤، eval/src/evalLoop.rs ١) لم يمسحها شيء. `c_ulong`
في رست هو `unsigned long` بعينه: ٦٤ بت على لينكس و٣٢ على MSVC. فالحارس كان يحرس جانبًا
واحدًا من الجسر - والاقتطاع (`mod01_math`: ٢٠! رجع 2192834560 = ٢٠! بقيّة ٢^٣٢) جاء من
الجانب الذي لا يُفحص.

الجانب الآخر يُفحص هنا: كل `c_long`/`c_ulong` في توقيع داخل `extern "C"` أو في دالة
`#[no_mangle]` مخالفة، لأن التوقيع هو ما يعبر الحدّ. `c_longlong`/`u64`/`i64`/`usize`
مقبولة (`c_longlong` ٦٤ بت على المنصتين). المواضع القائمة مسجّلة في
`scripts/rust_long_baseline.txt` بعددها وسبب بقائها: العدد لا يزيد، وأي ملف جديد فيه
مخالفة يُسقط الفحص. `--selftest` يشغّل الكاشف على نموذج معروف: لو لم يمسك `c_ulong`
فالحارس أعمى ويفشل الفحص نفسه.

الخروج: 0 نظيف، 1 مخالفة، 2 تعذّر الفحص.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUST = os.path.join(ROOT, 'rust-port')

FN = re.compile(r'\b([A-Za-z_][A-Za-z0-9_]*)\s*\(([^;{}()]*)\)\s*\{')
# أنواع عرضها يختلف: long وunsigned long، وليس long long.
# `long long` عرضه ٦٤ بت على المنصتين، فلا يُرفض. يُستبدل قبل الفحص حتى لا يُقرأ
# `long` الثاني في `long long` مخالفةً.
BAD = re.compile(r'\bunsigned\s+long\b|\blong\b')


def normalise(p):
    return p.replace('unsigned long long', 'ullong').replace('long long', 'llong')


def is_bridge(n):
    # كل `.cpp` تحت rust-port، لا الأسماء المعروفة وحدها: `shim.cpp`، `layoutcheck.cpp`،
    # `formatcases.cpp`، `gil-lockpath.cpp`، `gil-teardown.cpp` كلها جسور `extern "C"`
    # بأسماء لا تشبه `bridges*`. الفحص على الدوال `alifRustC_*`/`_alif*` لا على اسم الملف.
    return n.endswith('.cpp')


# الجانب الرست: `c_long`/`c_ulong` هو `long`/`unsigned long` بعينه. يُفحص التوقيع
# الذي يعبر الحدّ: داخل `extern "C"` وفي دوال `#[no_mangle]`.
RUST_BAD = re.compile(r'\bc_ulong\b|\bc_long\b')
EXTERN_BLOCK = re.compile(r'extern\s+"C"\s*\{(.*?)\}', re.S)
EXTERN_FN = re.compile(r'\bfn\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(([^)]*)\)\s*(?:->\s*([^;{]+?))?\s*;', re.S)
NO_MANGLE_FN = re.compile(r'#\[no_mangle\][^;{]*?\bfn\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(([^)]*)\)\s*(?:->\s*([^;{]+?))?\s*\{', re.S)


def rust_hits_in(text):
    """(name, offending_type) لكل موضع في نصّ رست."""
    out = []
    for m in EXTERN_BLOCK.finditer(text):
        body = m.group(1)
        for f in EXTERN_FN.finditer(body):
            name, params, ret = f.group(1), f.group(2), f.group(3) or ''
            for t in RUST_BAD.finditer(params + ' ' + ret):
                out.append((name, t.group(0)))
    for f in NO_MANGLE_FN.finditer(text):
        name, params, ret = f.group(1), f.group(2), f.group(3) or ''
        for t in RUST_BAD.finditer(params + ' ' + ret):
            out.append((name, t.group(0)))
    return out


# الفخّ الثالث: معامل ٦٤ بت يُقصّ **داخل جسم الجسر**. `alifRustC_longFromUnsignedLong(
# uint64_t _v)` كان يمرّر `(unsigned long)_v` إلى واجهة ++C، فيُقصّ إلى ٣٢ بت على MSVC
# (mod01_math: ٢٠! رجع 2192834560 = ٢٠! بقيّة ٢^٣٢). توقيع الجسر نظيف، والقصّ في السطر
# الثاني - فحارس التوقيعات لا يراه.
WIDE_PARAM = re.compile(r'\b(?:uint64_t|int64_t|size_t|unsigned\s+long\s+long|long\s+long)\s+'
                        r'([A-Za-z_][A-Za-z0-9_]*)')


def narrow_casts_in(name, params, body):
    """أسماء معاملات ٦٤ بت تُقصّ إلى long/unsigned long داخل الجسم."""
    out = []
    wide = WIDE_PARAM.findall(params)
    for pname in wide:
        for m in re.finditer(r'\((?:unsigned\s+long|long)\)\s*' + re.escape(pname) + r'\b', body):
            out.append((name, pname))
            break
    return out


def scan_casts():
    per_file = {}
    for dirpath, _, names in os.walk(RUST):
        if 'target' in dirpath.split(os.sep):
            continue
        for n in sorted(names):
            if not n.endswith('.cpp'):
                continue
            path = os.path.join(dirpath, n)
            text = open(path, encoding='utf-8', errors='replace').read()
            for m in FN.finditer(text):
                name, plist = m.group(1), m.group(2)
                if not (name.startswith('alifRustC_') or name.startswith('_alif')):
                    continue
                # الجسم ينتهي عند القوس المطابق لتوقيعه، لا عند نافذة بطول ثابت:
                # نافذة ١٢٠٠ حرف قرأت الدالة اللي بعدها، فأشارت على
                # `alifRustC_Main_alifList_new` (سليمة: alifList_new يأخذ AlifSizeT)
                # بدل ما تسكت. أداة بتشتغل على نطاق أوسع من الهدف تُنتج إشارة كاذبة،
                # والإشارة الكاذبة تعلّم الناس تجاهل الحارس.
                depth = 1
                i = m.end()
                while i < len(text) and depth:
                    c = text[i]
                    if c == '{':
                        depth += 1
                    elif c == '}':
                        depth -= 1
                    i += 1
                body = text[m.end():i - 1]
                # التعليقات تُشال قبل الفحص: تعليق يشرح الفخّ كان يُقرأ مخالفةً.
                body = re.sub(r'/\*.*?\*/', ' ', body, flags=re.S)
                body = re.sub(r'//[^\n]*', ' ', body)
                hits = narrow_casts_in(name, plist, body)
                if hits:
                    per_file.setdefault(os.path.relpath(path, ROOT), []).extend(hits)
    return per_file


def scan_rust():
    per_file = {}
    for dirpath, _, names in os.walk(RUST):
        if 'target' in dirpath.split(os.sep):
            continue
        for n in sorted(names):
            if not n.endswith('.rs'):
                continue
            path = os.path.join(dirpath, n)
            hits = rust_hits_in(open(path, encoding='utf-8', errors='replace').read())
            if hits:
                per_file[os.path.relpath(path, ROOT)] = hits
    return per_file


BASELINE = os.path.join(ROOT, 'scripts', 'rust_long_baseline.txt')


CAST_BASELINE = os.path.join(ROOT, 'scripts', 'bridge_cast_baseline.txt')


def read_baseline(path=None):
    """relpath -> العدد المسموح. سطر: `path  count  reason`."""
    allowed = {}
    path = path or BASELINE
    if not os.path.exists(path):
        return allowed
    for line in open(path, encoding='utf-8'):
        line = line.strip()
        if not line or line.startswith('#'):
            continue
        parts = line.split(None, 2)
        if len(parts) >= 2:
            allowed[parts[0]] = int(parts[1])
    return allowed


def selftest():
    sample = """
extern "C" {
    pub fn alifRustC_good(v: u64, n: usize) -> i64;
    pub fn alifRustC_bad(v: c_ulong) -> P;
    pub fn alifRustC_ok2(v: c_longlong) -> u64;
}
#[no_mangle]
pub unsafe extern "C" fn alifRustC_bad2(x: i64) -> c_long { 0 }
"""
    hits = rust_hits_in(sample)
    names = sorted(n for n, _ in hits)
    cast_sample = 'AlifObject* alifRustC_x(uint64_t _v) { return f((unsigned long)_v); }\n'
    cm = FN.search(cast_sample)
    cast_hits = narrow_casts_in(cm.group(1), cm.group(2), cast_sample[cm.end():]) if cm else []
    cast_ok = [h for h in cast_hits if h[0] == 'alifRustC_x']
    clean_sample = 'AlifObject* alifRustC_y(uint64_t _v) { return f((unsigned long long)_v); }\n'
    cm2 = FN.search(clean_sample)
    cast_clean = narrow_casts_in(cm2.group(1), cm2.group(2), clean_sample[cm2.end():]) if cm2 else []
    if not cast_ok or cast_clean:
        print('FATAL: selftest - cast detector: narrow=%r clean=%r' % (cast_hits, cast_clean),
              file=sys.stderr)
        return 1
    if names != ['alifRustC_bad', 'alifRustC_bad2']:
        print('FATAL: selftest - الكاشف لم يمسك c_ulong/c_long في نموذج معروف: %r' % (names,),
              file=sys.stderr)
        return 1
    print('check-bridge-widths --selftest: caught %s and the (unsigned long)_v cast, left '
          'c_longlong/u64/usize and (unsigned long long)_v alone' % (names,))
    return 0


def main():
    hits = []
    files = 0
    params = 0
    for dirpath, _, names in os.walk(RUST):
        if 'target' in dirpath.split(os.sep):
            continue
        for n in sorted(names):
            if not is_bridge(n):
                continue
            path = os.path.join(dirpath, n)
            text = open(path, encoding='utf-8', errors='replace').read()
            files += 1
            for m in FN.finditer(text):
                name, plist = m.group(1), m.group(2)
                if not (name.startswith('alifRustC_') or name.startswith('_alif')):
                    continue
                for p in plist.split(','):
                    p = ' '.join(p.split())
                    if not p or p == 'void':
                        continue
                    params += 1
                    if BAD.search(normalise(p)):
                        hits.append('%s: %s(%s)' % (os.path.relpath(path, ROOT), name, p))
    # القصّ داخل جسم الجسر: توقيع نظيف وسطر ثانٍ يقتطع.
    casts = scan_casts()
    # الجانب الرست: نفس السؤال على التوقيعات التي تعبر الحدّ من الجهة الأخرى.
    rust = scan_rust()
    allowed = read_baseline()
    rust_new = []
    for path, rhits in sorted(rust.items()):
        cap = allowed.get(path)
        if cap is None:
            rust_new.append('%s: %d site(s) not in scripts/rust_long_baseline.txt: %s'
                            % (path, len(rhits), ', '.join('%s(%s)' % h for h in rhits[:4])))
        elif len(rhits) > cap:
            rust_new.append('%s: %d site(s), baseline allows %d: %s'
                            % (path, len(rhits), cap, ', '.join('%s(%s)' % h for h in rhits[:4])))
    if rust:
        total = sum(len(v) for v in rust.values())
        print('check-bridge-widths: %d c_long/c_ulong site(s) in rust bridge signatures across %d '
              'file(s) (baseline in scripts/rust_long_baseline.txt)' % (total, len(rust)))
        for path, rhits in sorted(rust.items()):
            print('  %s: %d (%s)' % (path, len(rhits), ', '.join(sorted({t for _, t in rhits}))))
    if hits:
        print('FATAL: %d bridge parameter(s) use a width that differs between LP64 and MSVC:'
              % len(hits), file=sys.stderr)
        for h in hits:
            print('  %s' % h, file=sys.stderr)
        print('  Use size_t (the counterpart of usize) or uint64_t/int64_t. `unsigned long` is '
              '64 bits on Linux and 32 on MSVC: the bytes are written at one width and read at '
              'another, silently.', file=sys.stderr)
        return 1
    if casts:
        total_c = sum(len(v) for v in casts.values())
        print('check-bridge-widths: %d bridge(s) narrow a 64-bit parameter to long/unsigned long '
              'inside the body (baseline in scripts/bridge_cast_baseline.txt)' % total_c)
        for path, chits in sorted(casts.items()):
            for nm, pn in chits:
                print('  %s: %s narrows %s' % (path, nm, pn))
    cast_allowed = read_baseline(CAST_BASELINE)
    cast_new = []
    for path, chits in sorted(casts.items()):
        cap = cast_allowed.get(path)
        if cap is None or len(chits) > cap:
            cast_new.append('%s: %d site(s), baseline %s: %s'
                            % (path, len(chits), cap if cap is not None else 'absent',
                               ', '.join('%s(%s)' % h for h in chits)))
    if cast_new:
        print('FATAL: %d bridge file(s) narrow a 64-bit parameter beyond the committed baseline:'
              % len(cast_new), file=sys.stderr)
        for h in cast_new:
            print('  %s' % h, file=sys.stderr)
        print('  Use alifLong_fromLongLong / alifLong_fromUnsignedLongLong (or an API that takes '
              '64 bits). The signature looks clean and the truncation happens one line down.',
              file=sys.stderr)
        return 1
    if rust_new:
        print('FATAL: %d rust file(s) carry c_long/c_ulong in a bridge signature beyond the '
              'committed baseline:' % len(rust_new), file=sys.stderr)
        for h in rust_new:
            print('  %s' % h, file=sys.stderr)
        print('  c_ulong is unsigned long: 64 bits on Linux, 32 on MSVC. Use u64/i64 (or '
              'c_longlong) in the signature and convert at the boundary.', file=sys.stderr)
        return 1
    print('check-bridge-widths: %d parameters in %d bridge files, none of platform-dependent width'
          % (params, files))
    return 0


if __name__ == '__main__':
    if '--selftest' in sys.argv[1:]:
        sys.exit(selftest())
    sys.exit(main())

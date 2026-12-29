#!/usr/bin/env python3
"""تحقّق أن كل رمز تناديه posix.rs يُحلّ في ثنائي مبنيّ.

القائمة **مشتقّة** من `rust-port/modules/src/posix.rs`، لا مكتوبة بيد: قائمة
يدوية تصير هي الشيء الذي يخفي الرمز الناقص التالي.

ما يثبته: أن الاسم يُحلّ في الثنائي. وما لا يثبته: أن جسم رست هو المنفَّذ — ذلك
يحتاج تخريبًا، ولا يُستشهد بهذا الفحص كدليل على أن دالة نُقلت.

الاستعمال: scripts/check-posix-entrypoints.py <binary>
حالات الخروج: 0 الكل موجود، 1 رموز مفقودة، 2 الملف غير موجود أو لا أداة رموز.

**شرط: الثنائي غير مجرَّد.** ثنائي مجرَّد يعطي جدول رموز فارغًا كـ`/bin/true`
تمامًا، فيفشل بناءٌ سليم ويبدو الفشل كرمز ناقص. لذلك يُشغَّل الفحص على **مخرَج
البناء** لا على الأثر المشحون؛ وإن جرّد مسار الإصدار يومًا، فهذا هو السبب الذي
يُكتب في السجل بدل أن يُعاد اشتقاقه.
"""
import os
import re
import shutil
import subprocess
import sys

# رسائل هذا الفحص عربية، وطرفية ويندوز الافتراضية cp1252 فتُسقط السكربت بـ
# UnicodeEncodeError عند أول اسم مفقود - فيبدو الفحص معطوبًا وهو يبلّغ عن شيء.
# الإخراج UTF-8 مع بديل، فلا يسقط الفحص بسبب ترميز.
try:
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')
except Exception:
    pass

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, '..', 'rust-port', 'modules', 'src', 'posix.rs')


def called_names():
    text = open(SRC, encoding='utf-8').read()
    return sorted(set(re.findall(r'alifRustC_[A-Za-z0-9_]+', text)))


def defined_names(binary):
    """أسماء الرموز في الثنائي: nm على لينكس، dumpbin على ويندوز."""
    nm = shutil.which('nm')
    if nm:
        run = subprocess.run([nm, binary], capture_output=True, text=True)
        if run.returncode == 0:
            # نجح nm: مجموعة فارغة تعني «كلها مفقودة» (ثنائي مجرَّد)، لا خطأ أداة
            return {line.split()[2] for line in run.stdout.splitlines()
                    if len(line.split()) >= 3 and line.split()[1] in ('T', 't')}
    for tool in ('dumpbin', 'dumpbin.exe'):
        dumpbin = shutil.which(tool)
        if dumpbin:
            out = subprocess.run([dumpbin, '/symbols', binary],
                                 capture_output=True, text=True).stdout
            return set(re.findall(r'alifRustC_[A-Za-z0-9_]+', out))
    return None


def main():
    if len(sys.argv) < 2:
        print('check-posix: مرّر مسار الثنائي', file=sys.stderr)
        return 2
    binary = sys.argv[1]
    if not os.path.isfile(binary):
        print(f'check-posix: لا يوجد ثنائي: {binary}', file=sys.stderr)
        return 2
    if not os.path.isfile(SRC):
        print(f'check-posix: لا يوجد {SRC}', file=sys.stderr)
        return 2

    called = called_names()
    defined = defined_names(binary)
    if defined is None:
        print(f'check-posix: لا nm ولا dumpbin لهذا الثنائي: {binary}', file=sys.stderr)
        return 2

    missing = [n for n in called if n not in defined]
    for name in missing:
        print(f'مفقود: {name}')
    if missing:
        print(f'check-posix: {len(missing)} من {len(called)} رمزًا مفقود في {binary}',
              file=sys.stderr)
        return 1
    print(f'check-posix: {len(called)} رمزًا كلها موجودة في {binary}')
    return 0


if __name__ == '__main__':
    sys.exit(main())

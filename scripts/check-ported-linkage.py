#!/usr/bin/env python3
"""حارس ربط المنقول: كل اسم في ported*.txt يجب أن يكون تصريحه ++C صريحًا.

النقل لا يكتمل حين يُكتب الكود، بل حين يربط **بناء نظيف**. الحالة التي أنشأت
هذا الحارس: `_alifTuple_resize` نُقل إلى رست، والتصريح في `Main/TupleObject.h`
بقي `ALIFAPI_FUNC(...)` أي ربط ++C واسم مُشوَّه، والتعريف في رست صريح
(`T _alifTuple_resize`). لا يتقابلان، والربط يسقط بـundefined reference —
ولكن **فقط في بناء من الصفر**؛ البناء التزايدي يربط كائنات من قبل النقل فيمرّ.

فيُسأل السؤال قبل الربط: هل كل تصريح ++C لاسم منقول داخل `extern "C"`؟
يقرأ كل `rust-port/*/ported*.txt`، ويمشي على كل ترويسة تحت `Include/`، ويفشل
على أول تصريح لاسم منقول خارج `extern "C"`.

صفر اسم مقيس = فشل (exit 2): الحارس الذي قاس صفرًا لم يقل شيئًا.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PORTS = sorted(ROOT.glob("rust-port/*/ported*.txt"))


def ported_names():
    names, crates = set(), 0
    for f in PORTS:
        crates += 1
        for line in f.read_text(encoding="utf-8", errors="replace").splitlines():
            line = line.strip()
            if not line or line.startswith("#") or line.startswith("override:"):
                continue
            names.add(line.split()[0])
    return names, crates


def cxx_defined(build):
    """أسماء لها تعريف ++C باقٍ (رمز مُشوَّه `_Z...`). تلك حالة الشوّاظ المقصودة:
    جسم ++C رقيق بالاسم الأصلي ينادي جسر C، فتبقى التصريحات ++C كما هي. الحارس
    يخص **الأسماء التي اختفى جسمها ++C** ولم يبق لها إلا تعريف رست."""
    names = set()
    if not build.is_dir():
        return names
    # الثنائي هو المرجع لا الكائنات: تعريفات ++C الملفوفة توجد في كائنات الجسور
    # خارج `build/obj`، ومسح الكائنات وحده يعطي «لا تعريف ++C» كاذبًا فيصرخ
    # الحارس على شوّاظ سليمة. الحارس الذي يصرخ على الفاضي يُعطَّل بعد أسبوع.
    import subprocess
    targets = [build / "alif", build / "freezemodule"]
    targets = [str(t) for t in targets if t.is_file()]
    if not targets:
        targets = [str(o) for o in build.rglob("*.o")]
    try:
        out = subprocess.run(["nm", "--defined-only", *targets],
                             capture_output=True, text=True, timeout=120).stdout
    except Exception:
        return names
    mangled = [ln.split()[-1] for ln in out.splitlines()
               if len(ln.split()) >= 3 and ln.split()[-1].startswith("_Z")]
    if not mangled:
        return names
    # فكّ التشويه بـ`c++filt` لا بتقريب نصي: `_Z19alifLong_fromDoubled` هو
    # `alifLong_fromDouble(double)`، وحدّ الاسم لا يُعرف من النص المُشوَّه.
    try:
        dem = subprocess.run(["c++filt"], input="\n".join(mangled),
                             capture_output=True, text=True, timeout=120).stdout
    except Exception:
        return names
    for d in dem.splitlines():
        names.add(d.split("(")[0].strip())
    return names


def headers():
    for d in sorted(ROOT.glob("Include")) + sorted(ROOT.glob("source/**/Include")):
        for p in d.rglob("*.h"):
            yield p
    # الترويسات قد تكون تحت source/<pkg>/Include، والمجلد الجذري Include إن وُجد
    for p in ROOT.glob("source/**/*.h"):
        yield p


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def scan(path):
    """يعيد [(سطر, نص)] لكل تصريح/تعريف يحتمل أنه لاسم منقول."""
    raw = path.read_text(encoding="utf-8", errors="replace")
    text = strip_comments(raw)
    out = []
    stack = []          # لكل قوس: هل هو extern "C"؟
    pending_extern = False
    for i, line in enumerate(text.splitlines(), 1):
        s = line.strip()
        if re.match(r'extern\s*"C"', s) and "{" not in s:
            pending_extern = True
            continue
        is_extern_open = bool(re.match(r'extern\s*"C"\s*\{', s))
        inside = any(stack)
        for ch in s:
            if ch == "{":
                if is_extern_open and not stack[-1] if False else False:
                    pass
                stack.append(is_extern_open or pending_extern)
                if is_extern_open or pending_extern:
                    pending_extern = False
                    is_extern_open = False
            elif ch == "}":
                if stack:
                    stack.pop()
        out.append((i, s, inside))
    return out


def main():
    names, crates = ported_names()
    build = ROOT / "linuxBuild" / "build"
    if not build.is_dir():
        print("ported-linkage: لا مجلد بناء - لا شيء مقيس", file=sys.stderr)
        return 2
    have_cxx = cxx_defined(build)
    if not names:
        print("ported-linkage: صفر اسم منقول - لا شيء مقيس", file=sys.stderr)
        return 2
    if crates == 0:
        print("ported-linkage: صفر ملف ported*.txt - لا شيء مقيس", file=sys.stderr)
        return 2

    seen = set()
    bad = []
    files = 0
    for h in headers():
        key = str(h.resolve())
        if key in seen:
            continue
        seen.add(key)
        files += 1
        try:
            decls = scan(h)
        except OSError:
            continue
        for lineno, text, inside in decls:
            if not text.endswith(";") or "=" in text or text.startswith("return"):
                continue
            # `static` داخل ترويسة = دالة محلية لوحدة تصريف واحدة، لا تُربط خارجها
            if text.startswith("static ") or " static " in text:
                continue
            for n in names:
                if n in have_cxx:
                    continue
                if re.search(r"(?<![A-Za-z0-9_])" + re.escape(n) + r"\s*\(", text):
                    # تعريف داخل جسم دالة لا يهم؛ التصريح هو ما يُربط
                    if not inside:
                        bad.append((str(h.relative_to(ROOT)), lineno, n, text.strip()[:90]))
    if files == 0:
        print("ported-linkage: صفر ترويسة قُرئت - لا شيء مقيس", file=sys.stderr)
        return 2

    base = ROOT / "scripts" / "ported-linkage-baseline.txt"
    known = set()
    if base.is_file():
        for line in base.read_text(encoding="utf-8").splitlines():
            line = line.strip()
            if line and not line.startswith("#"):
                known.add(line.split()[0])
    fresh = [b for b in bad if b[2] not in known]
    print(f"ported-linkage: {len(names)} اسمًا منقولة، {files} ترويسة، {len(bad)} تصريحًا خارج extern \"C\" (خط أساس {len(known)}، جديد {len(fresh)})")
    if fresh:
        print('ported-linkage: FAIL - تصريح ++C لاسم منقول بلا extern "C" (الربط يسقط في بناء نظيف):', file=sys.stderr)
        for f, ln, n, t in fresh:
            print(f"  {f}:{ln}  {n}  |  {t}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

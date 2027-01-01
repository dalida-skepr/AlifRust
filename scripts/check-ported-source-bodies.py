#!/usr/bin/env python3
"""حارس جسم المصدر: هل الاسم المسجَّل «منقولًا» له جسم ++C حقيقي في المصدر؟

`check-ported-bodies.sh` يقيس آلية `switch_prep` (إعادة تسمية الرمز إلى `_cpp`).
النقل بالجسر لا يعيد تسمية، فالاسم يمرّ من ذلك الحارس وله جسم ++C كامل يعمل —
ويُعدّ «بورتًا» في العدّاد. والعدّاد هو المقياس الوحيد لحجم الشغل الباقي، فنفخه
يجعل الخطة تقول «خلصنا» ونحن في النصف.

هذا الحارس يسأل السؤال على مستوى **المصدر**: لكل اسم في `ported*.txt`، هل يوجد
تعريفه في `source/**/*.cpp`، وهل جسمه أكثر من تفويض واحد؟
`ported-decisions*.txt` و`decision*.txt` معفاة: صنفها «قرار منقول، جسم باقٍ» بالتعريف.

أمثلة لحالات أخطأ فيها هذا الحارس أول ما كُتب، وكلها بقيت في التصنيف:
- **سطر التوقيع**: كان يدخل في نص الجسم فيبدو كل شوّاظ جسمًا حقيقيًا. الحل: الجسم يبدأ بعد أول `{`.
- **نداء واحد بلا `return`**: `clear_slots_port` جسمه `clear_slots(_type, _self);` وهو شوّاظ
  `ALIF_PORT_WEAK` بالتصميم. الحل: نداء واحد = تفويض، بـ`return` أو بغيره.
- **موزّع وقت الترجمة**: `#ifdef ALIF_RUST_RUNTIME return rust(...); #else return cpp(...); #endif`
  فرعان كلاهما `return`، ولا يُصرَّف في بناء رست إلا الأول. الحل: أسطر `#` تُسقَط، والموزّع تفويض.
- **`static` في ترويسة**: دالة محلية لوحدة تصريف، لا تُربط خارجها.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def names():
    out = {}
    for f in sorted(ROOT.glob("rust-port/*/ported*.txt")):
        if "decision" in f.name:
            continue
        crate = f.parent.name
        for line in f.read_text(encoding="utf-8", errors="replace").splitlines():
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            if line.startswith("override:"):
                line = line.split(":", 1)[1].strip()
            n = line.split()[0]
            out.setdefault(n, crate)
    return out


def bodies(sources):
    """يعيد {name: (file, lineno, body_text)} لأول تعريف يجده."""
    found = {}
    decl = re.compile(r"^[A-Za-z_][\w\s\*&:<>,]*?\b([A-Za-z_]\w*)\s*\([^;]*$")
    for p in sources:
        try:
            text = p.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        lines = text.splitlines()
        for i, line in enumerate(lines):
            if "(" not in line or line.strip().startswith(("//", "*", "#")):
                continue
            m = decl.match(line.rstrip())
            if not m:
                continue
            name = m.group(1)
            # ابحث عن القوس الافتتاحي حتى 12 سطرًا للأمام
            depth = 0
            started = False
            body = []
            for j in range(i, min(i + 400, len(lines))):
                seg = lines[j]
                for ch in seg:
                    if ch == "{":
                        depth += 1
                        started = True
                    elif ch == "}":
                        depth -= 1
                if started:
                    body.append(seg)
                if started and depth == 0:
                    break
                if not started and seg.rstrip().endswith(";"):
                    break
            if started and name not in found:
                txt = "\n".join(body)
                # الجسم يبدأ بعد أول `{` - بدونه يدخل سطر التوقيع في العدّ
                # فيصير كل شوّاظ «جسمًا حقيقيًا»، وهو إنذار كاذب على أسماء سليمة.
                k = txt.find("{")
                if k >= 0:
                    txt = txt[k + 1:]
                found[name] = (str(p.relative_to(ROOT)), i + 1, txt)
    return found


def trivial(body):
    inner = body
    if inner.startswith("{"):
        inner = inner[1:]
    if inner.rstrip().endswith("}"):
        inner = inner.rstrip()[:-1]
    # أسطر المعالج الأولي تُسقَط: نمط `#ifdef ALIF_RUST_RUNTIME return alifRustRun_...;
    # #else return x_cpp(...); #endif` هو موزّع وقت الترجمة - في بناء رست لا يبقى
    # إلا نداء رست، فهو بورت لا جسم باقٍ. وبدون هذا السطر يصرخ الحارس على كل
    # اسم في حارة الموديولات، وهي تستخدم النمط ده بالتصميم.
    inner = "\n".join(l for l in inner.splitlines() if not l.strip().startswith("#"))
    stmts = [s.strip() for s in re.split(r"[;{}]", inner) if s.strip()]
    # تعليقات فقط = جسم فارغ
    stmts = [s for s in stmts if not s.startswith("//")]
    if not stmts:
        return True
    # نداء واحد فقط (`return f(...)` أو `f(...)`) = تفويض. `clear_slots_port` مثلًا
    # جسمه `clear_slots(_type, _self);` بلا `return`، فكان يُحسب جسمًا كاملًا.
    if len(stmts) == 1 and re.match(r"(return\s+)?[A-Za-z_]\w*\s*\(.*\)$", stmts[0], re.S):
        return True
    # موزّع وقت الترجمة: فرعان كلاهما `return`، وأحدهما محروس بـALIF_RUST_RUNTIME.
    # في بناء رست لا يُصرَّف إلا نداء رست، فالجسم ++C غير موجود في الثنائي.
    if "ALIF_RUST_RUNTIME" in body and stmts and all(x.startswith("return") for x in stmts):
        return True
    return False


def main():
    ns = names()
    if not ns:
        print("ported-source-bodies: صفر اسم منقول - لا شيء مقيس", file=sys.stderr)
        return 2
    srcs = list(ROOT.glob("source/**/*.cpp"))
    if not srcs:
        print("ported-source-bodies: صفر ملف مصدر - لا شيء مقيس", file=sys.stderr)
        return 2
    found = bodies(srcs)
    real, trivial_n, absent = [], 0, 0
    for n in sorted(ns):
        if n not in found:
            absent += 1
            continue
        f, ln, b = found[n]
        if trivial(b):
            trivial_n += 1
        else:
            real.append((n, f, ln))
    print(f"ported-source-bodies: {len(ns)} اسمًا منقولة: {len(real)} لها جسم ++C غير تفويض، "
          f"{trivial_n} تفويض/فارغ، {absent} بلا تعريف في المصدر")
    base = ROOT / "scripts" / "ported-source-bodies-baseline.txt"
    known = set()
    if base.is_file():
        for line in base.read_text(encoding="utf-8").splitlines():
            line = line.strip()
            if line and not line.startswith("#"):
                known.add(line.split()[0])
    fresh = [r for r in real if r[0] not in known]
    if len(real) < len(known):
        print(f"ported-source-bodies: خط الأساس فيه {len(known)} والآن {len(real)} - أنزل الخط", file=sys.stderr)
        return 1
    if fresh:
        print("FAIL - أسماء جديدة مسجَّلة منقولة ولها جسم ++C يعمل:", file=sys.stderr)
        for n, f, ln in fresh[:40]:
            print(f"  {n}  {f}:{ln}", file=sys.stderr)
        if len(fresh) > 40:
            print(f"  ... و{len(fresh)-40} غيرها", file=sys.stderr)
        return 1
    if real:
        print(f"ported-source-bodies: {len(real)} اسمًا بدَين معلوم (خط الأساس {len(known)}) - العدّاد حد أعلى لا قياس", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())

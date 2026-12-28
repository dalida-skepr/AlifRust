import io

p = "skills/alif/SKILL.md"
s = io.open(p, encoding="utf-8").read()

pairs = [
    ("| `f\"نص {س}\"` | لا توجد نصوص f؛ الحرف اللاتيني f ليس بادئة |",
     "| `f\"نص {س}\"` | لا توجد نصوص f؛ الحرف اللاتيني f ليس بادئة (مقيس: `tests/conformance/probe04_fstring.alif`، خطأ نسق) |"),
    ("| `elif` / `والا اذا` | لا وجود لـ«والا اذا» |",
     "| `elif` / `والا اذا` | لا وجود لـ«والا اذا» (مقيس: `tests/conformance/probe05_elseif.alif`، خطأ نسق) |"),
    ("| `1e3` أو `1.5e-3` | لا توجد صيغة أسّية للأعداد العشرية |",
     "| `1e3` أو `1.5e-3` | لا توجد صيغة أسّية للأعداد العشرية (مقيس: `tests/conformance/probe06_exponent.alif`، خطأ نسق) |"),
    ("| `7 / 2` أو `7 // 2` أو `7 % 2` | `/` و`//` و`%` ليست عوامل حساب في ألف |",
     "| `7 / 2` أو `7 // 2` أو `7 % 2` | `/` و`//` و`%` ليست عوامل حساب في ألف (مقيس: `tests/conformance/probe08_slash.alif`، و`/` هو حرف استمرار السطر) |"),
    ("| `2 ** 3` | `**` غير موجود |",
     "| `2 ** 3` | `**` غير موجود (مقيس: `tests/conformance/probe07_power_star.alif`، خطأ نسق) |"),
    ("    السياق. كتابة `__init__` تعطي «الاسم غير معرف».",
     "    السياق. تعريف `__init__` مقبول لكنه لا يُنادى أبدًا، فالصفات التي يضبطها لا توجد\n    (مقيس: `tests/conformance/probe09_init.alif`)."),
]

for old, new in pairs:
    assert old in s, old[:40]
    s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("AR annotated 2")

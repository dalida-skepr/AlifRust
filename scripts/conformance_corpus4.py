#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Fourth conformance batch: the standard library modules that exist, partly
implemented functions, numeric formatting edges, containers with unhashable
keys, exception groups, aliasing through multiplication, and a few probes whose
only job is to pin what a name does or does not do.

It also writes the two module files for the circular import pair, so the pair in
107/108 resolves: the import sys

# رسائل هذا السكربت قد تكون عربية، وطرفية ويندوز الافتراضية cp1252 فتُسقطه
# بـ UnicodeEncodeError عند أول رسالة - أي عند الفشل، وهو أسوأ موضع للسقوط.
# الإخراج UTF-8 مع بديل، مرة واحدة هنا لا عند كل طباعة.
try:
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')
except Exception:
    pass
tem looks beside the program, and the two modules
sit beside it.
"""
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tests", "conformance")

P = {}

# --- the circular pair, as modules beside the programs ----------------------
P["دائري_ا"] = '''اطبع("ا قبل")
استورد دائري_ب
اطبع("ا بعد")
'''

P["دائري_ب"] = '''اطبع("ب قبل")
استورد دائري_ا
اطبع("ب بعد")
'''

# --- the standard library modules -------------------------------------------
P["129_math_import"] = '''استورد الرياضيات
اطبع("استورد الرياضيات")
'''

P["130_math_abs"] = '''استورد الرياضيات
اطبع(الرياضيات.قيمة_مطلقة(-7), الرياضيات.قيمة_مطلقة(7), الرياضيات.قيمة_مطلقة(0))
'''

P["131_math_sqrt"] = '''استورد الرياضيات
اطبع(الرياضيات.جذر(16))
'''

P["132_math_floor"] = '''استورد الرياضيات
اطبع(الرياضيات.طابق(2.7))
'''

P["133_math_pi"] = '''استورد الرياضيات
اطبع(الرياضيات.باي)
'''

P["134_math_trig"] = '''استورد الرياضيات
اطبع(الرياضيات.جيب(0))
'''

P["135_math_missing_name"] = '''من الرياضيات استورد لا_يوجد
'''

P["136_sys_module"] = '''استورد النظام
اطبع("استورد النظام")
'''

P["137_sys_missing_name"] = '''من النظام استورد لا_يوجد
'''

# --- numeric formatting edges ----------------------------------------------
P["138_format_negative"] = '''اطبع(م"{-5:03}")
اطبع(م"{-5:>6}")
اطبع(م"{-5:<6}|")
'''

P["139_format_big_float"] = '''اطبع(م"{2 ^ 53:ف}")
اطبع(م"{2 ^ 53 + 1:ف}")
اطبع(م"{0.000001:ف}")
'''

P["140_int_str_roundtrip"] = '''اطبع(نص(2 ^ 53 + 1))
اطبع(صحيح(نص(2 ^ 53 + 1)))
اطبع(نص(2 ^ 53 + 1) == نص(2 ^ 53))
'''

# --- containers ------------------------------------------------------------
P["141_dict_unhashable"] = '''ف = {}
ف[[1]] = 2
'''

P["142_set_ops"] = '''ا = مميزة([1, 2])
ب = مميزة([2, 3])
اطبع(مرتب(ا | ب))
اطبع(مرتب(ا & ب))
اطبع(مرتب(ا - ب))
'''

P["143_dict_values_iter"] = '''ف = {"ا": 1, "ب": 2}
لكل قيمة في ف.قيم():
	اطبع(قيمة)
لكل مفتاح في ف.مفاتيح():
	اطبع(مفتاح)
'''

P["144_list_multiply_alias"] = '''س = [[]] * 3
س[0].اضف(1)
اطبع(س)
اطبع(طول(س))
'''

P["145_str_immutable_slice"] = '''ن = "abc"
ن[0] = "x"
'''

# --- exceptions and control ------------------------------------------------
P["146_exception_group"] = '''حاول:
	اطلق ExceptionGroup("مجموعة", [خطأ_قيمة("ا"), خطأ_نوع("ب")])
خلل ExceptionGroup ك خ:
	اطبع("التقطناها")
	اطبع(نص(خ))
'''

P["147_deep_recursion"] = '''دالة عميق(ن):
	اذا ن == 0:
		ارجع 0
	ارجع 1 + عميق(ن - 1)
اطبع(عميق(5000))
'''

P["148_bool_int_compare"] = '''اطبع(صح == 1, خطأ == 0, صح < 2, خطأ > -1)
اطبع(مرتب([صح, خطأ, صح]))
'''

P["149_lambda_default"] = '''ع = خطية س=5: س * 2
اطبع(ع())
اطبع(ع(3))
اطبع(مصفوفة(مقرون([1, 2], ["ا", "ب"])))
'''

P["150_negative_step_string"] = '''ن = "abcde"
اطبع(ن[-1:-3:-1])
اطبع(ن[4:1:-2])
اطبع(ن[::-1])
'''

P["151_nested_call_chain"] = '''دالة خارجي():
	دالة داخلي():
		ارجع 42
	ارجع داخلي
اطبع(خارجي()())
'''

P["152_print_unicode_sep"] = '''اطبع("ا", "ب", "ج", الفاصل="|", النهاية=".\\n")
اطبع("سطر")
'''


def main():
    os.makedirs(OUT, exist_ok=True)
    for name, src in P.items():
        with open(os.path.join(OUT, name + ".alif"), "w", encoding="utf-8") as f:
            f.write(src)
    print("wrote %d programs" % len(P))


if __name__ == "__main__":
    main()

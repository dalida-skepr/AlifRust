#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Sixth conformance batch: are the guards catchable, or do they kill the process?

For each limit the reference enforces there is a program that trips it inside
حاول/خلل (the language's try/except) and prints something after catching it. A
limit that raises and can be caught is a different language from a limit that
aborts, and "the two builds fail identically" hides the difference until the
error is caught.

Also: recursion through a method call and through a comprehension, int to float
at extreme exponents, a large dict, and huge slice steps.

Operators use tokens: <div> division, <mod> remainder, <floor> floor division.
"""
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tests", "conformance")

P = {}

P["171_catch_recursion"] = '''دالة عميق(ن):
	اذا ن == 0:
		ارجع 0
	ارجع 1 + عميق(ن - 1)
حاول:
	اطبع(عميق(2000))
خلل خطأ_اثناء_التشغيل:
	اطبع("التقطنا خطأ_اثناء_التشغيل")
اطبع("بعد المحاولة")
'''

P["172_catch_recursion_any"] = '''دالة عميق(ن):
	اذا ن == 0:
		ارجع 0
	ارجع 1 + عميق(ن - 1)
حاول:
	عميق(2000)
خلل الخطأ ك خ:
	اطبع(نص(خ))
اطبع("بعد المحاولة")
'''

P["173_catch_digit_limit"] = '''حاول:
	اطبع(طول(نص(10 ^ 5000)))
خلل الخطأ ك خ:
	اطبع("التقطنا:", نص(خ))
اطبع("بعد المحاولة")
'''

P["174_catch_range_limit"] = '''حاول:
	اطبع(طول(مدى(1000000000000)))
خلل الخطأ ك خ:
	اطبع("التقطنا:", نص(خ))
اطبع("بعد المحاولة")
'''

P["175_catch_string_repeat"] = '''حاول:
	ن = "ا" * 100000000
	اطبع(طول(ن))
خلل الخطأ ك خ:
	اطبع("التقطنا:", نص(خ))
اطبع("بعد المحاولة")
'''

P["176_recursion_via_method"] = '''صنف عداد:
	دالة نزل(هذا, ن):
		اذا ن == 0:
			ارجع 0
		ارجع 1 + هذا.نزل(ن - 1)
حاول:
	اطبع(عداد().نزل(2000))
خلل الخطأ ك خ:
	اطبع("التقطنا:", نص(خ))
'''

P["177_recursion_via_comp"] = '''دالة عميق(ن):
	اذا ن == 0:
		ارجع 0
	ارجع 1 + عميق(ن - 1)
حاول:
	اطبع(طول([عميق(2000)]))
خلل الخطأ ك خ:
	اطبع("التقطنا:", نص(خ))
'''

P["178_int_to_float_extreme"] = '''اطبع(عشري(10 ^ 400))
'''

P["179_int_to_float_small"] = '''اطبع(عشري(1) <div> عشري(10 ^ 400))
'''

P["180_huge_dict"] = '''ف = {}
لكل س في مدى(100000):
	ف[س] = س
اطبع(طول(ف), ف[0], ف[99999])
'''

P["181_huge_slice_step"] = '''س = [0, 1, 2, 3, 4]
اطبع(س[::1000000000])
اطبع(س[1000000000::2])
اطبع(س[::2][::-1])
'''

P["182_error_family_caught"] = '''حاول:
	اطبع(طول(مدى(5)))
خلل الخطأ ك خ:
	اطبع("طول:", نص(خ))
حاول:
	اطبع(اقصى(مدى(5)))
خلل الخطأ ك خ:
	اطبع("اقصى:", نص(خ))
حاول:
	اطبع(قاموس([("ا", 1)]))
خلل الخطأ ك خ:
	اطبع("قاموس:", نص(خ))
'''

P["183_catch_then_continue"] = '''دالة عميق(ن):
	اذا ن == 0:
		ارجع 0
	ارجع 1 + عميق(ن - 1)
لكل جولة في مدى(3):
	حاول:
		عميق(2000)
		اطبع("بلا خطأ")
	خلل الخطأ ك خ:
		اطبع("جولة", جولة, "التقطت")
اطبع("انتهى")
'''

P["184_nested_catch"] = '''دالة عميق(ن):
	اذا ن == 0:
		ارجع 0
	ارجع 1 + عميق(ن - 1)
حاول:
	حاول:
		عميق(2000)
	خلل الخطأ ك خ:
		اطبع("الداخلي التقط")
		اطلق خطأ_قيمة("من المعالج")
خلل خطأ_قيمة ك خ:
	اطبع("الخارجي التقط:", نص(خ))
'''

P["185_repeat_safe_limit"] = '''ن = "ا" * 10000000
اطبع(طول(ن))
اطبع(طول("" * 1000000000))
اطبع(طول("ا" * 0))
'''


def main():
    os.makedirs(OUT, exist_ok=True)
    for name, src in P.items():
        src = (src.replace("<div>", chr(92))
                  .replace("<mod>", chr(92) * 2)
                  .replace("<floor>", chr(92) + "*"))
        with open(os.path.join(OUT, name + ".alif"), "w", encoding="utf-8") as f:
            f.write(src)
    print("wrote %d programs" % len(P))


if __name__ == "__main__":
    main()

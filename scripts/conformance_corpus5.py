#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Fifth conformance batch: the guards, not the features.

Every program here pushes a limit the reference enforces - recursion depth,
allocation size, string length, int/str digit count, argument count, nesting
depth, recursive repr - so the two builds either stop the same way or the corpus
records where they part.

Operators use tokens: <div> division, <mod> remainder, <floor> floor division.
"""
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tests", "conformance")

P = {}

P["153_mutual_recursion"] = '''دالة زوجي(ن):
	اذا ن == 0:
		ارجع صح
	ارجع فردي(ن - 1)
دالة فردي(ن):
	اذا ن == 0:
		ارجع خطأ
	ارجع زوجي(ن - 1)
اطبع(زوجي(2000))
'''

P["154_deep_list_nesting"] = '''س = []
لكل _ في مدى(500):
	س = [س]
اطبع(هل_نوع(س, مصفوفة))
اطبع(طول(س))
'''

P["155_deep_dict_nesting"] = '''ف = {}
لكل _ في مدى(500):
	ف = {"ك": ف}
اطبع(هل_نوع(ف, قاموس))
اطبع(طول(ف))
'''

P["156_big_list_alloc"] = '''س = [0] * 1000000
اطبع(طول(س), س[0], س[-1])
'''

P["157_long_string_repeat"] = '''ن = "ا" * 1000000
اطبع(طول(ن), ن[0], ن[-1])
'''

P["158_huge_int_digits"] = '''س = 10 ^ 5000
اطبع(طول(نص(س)))
'''

P["159_huge_int_parse"] = '''اطبع(طول(نص(صحيح("9" * 5000))))
'''

P["160_huge_int_multiply"] = '''س = 10 ^ 1000
ص = س * س
اطبع(طول(نص(ص)))
'''

P["161_huge_power"] = '''اطبع(طول(نص(2 ^ 100000)))
'''

P["162_huge_range"] = '''ر = مدى(1000000000000)
اطبع(طول(ر))
'''

P["163_huge_slice"] = '''س = [1, 2, 3]
اطبع(س[1000000000:], س[:1000000000], طول(س[0:1000000000]))
'''

P["164_recursive_repr"] = '''س = []
س.اضف(س)
اطبع(س)
'''

P["165_deep_call_traceback"] = '''دالة ن(ع):
	اذا ع == 0:
		ارجع 1 <floor> 0
	ارجع ن(ع - 1)
ن(60)
'''

P["166_many_args"] = '''دالة جمع_كثير(*وسائط):
	ارجع طول(وسائط)
اطبع(جمع_كثير(1, 2, 3, 4, 5, 6, 7, 8, 9, 10))
اطبع(جمع_كثير())
'''

P["167_nested_compare"] = '''ا = [[[1, 2], [3]], [[4]]]
ب = [[[1, 2], [3]], [[4]]]
ج = [[[1, 2], [3]], [[5]]]
اطبع(ا == ب, ا == ج, ا < ج)
'''

P["168_big_output"] = '''اطبع(مصفوفة(مدى(5000)))
'''

P["169_string_big_format"] = '''ن = "ا" * 100000
اطبع(طول(م"{ن}"))
اطبع(طول(ن + ن))
'''

P["170_int_str_base"] = '''اطبع(صحيح("ff", 16), صحيح("101", 2), صحيح("17", 8))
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

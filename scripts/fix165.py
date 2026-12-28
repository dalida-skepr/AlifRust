#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""165 was written with a floor division by zero inside, so it was testing the
division crash (65_div_by_zero) and not the traceback of a deep call chain.
Rewrite it to raise an ordinary error at the bottom of a 60-frame chain."""
import os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
p = os.path.join(ROOT, "tests", "conformance", "165_deep_call_traceback.alif")
src = """دالة ن(ع):
	اذا ع == 0:
		اطلق خطأ_قيمة("من العمق")
	ارجع ن(ع - 1)
ن(60)
"""
open(p, "w", encoding="utf-8").write(src)
print("rewritten 165_deep_call_traceback")

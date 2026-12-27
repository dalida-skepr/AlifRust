#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Seventh batch: the recursion guard's calibration.

The reference raises at a specific depth, not "somewhere deep", and its traceback
elides the repeated frames by a specific count. A port that raises at 1068 instead
of 999 passes every "far past the limit" program and is still wrong, so each depth
gets its own program: 100, 200, 500 and 998 must run to completion, 999, 1000,
2000 and 4000 must raise, and the elision line is part of what is compared.

One program catches the error at 999 and keeps going, so a guard that aborts the
process instead of raising is caught too.
"""
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tests", "conformance")

REC = '''دالة عميق(ن):
	اذا ن == 0:
		ارجع 0
	ارجع 1 + عميق(ن - 1)
'''

P = {}

for depth in (100, 200, 500, 998):
    P["186_guard_runs_%d" % depth] = REC + "اطبع(عميق(%d))\n" % depth

for depth in (999, 1000, 2000, 4000):
    P["187_guard_raises_%d" % depth] = REC + "اطبع(عميق(%d))\n" % depth

P["188_guard_caught_at_999"] = REC + '''حاول:
	اطبع(عميق(999))
خلل خطأ_اثناء_التشغيل ك خ:
	اطبع("التقطنا:", نص(خ))
اطبع(عميق(998))
'''

P["189_guard_boundary_pair"] = REC + '''اطبع(عميق(998))
حاول:
	عميق(999)
	اطبع("لم يرفع")
خلل خطأ_اثناء_التشغيل:
	اطبع("رفع عند ٩٩٩")
'''


def main():
    os.makedirs(OUT, exist_ok=True)
    for name, src in P.items():
        with open(os.path.join(OUT, name + ".alif"), "w", encoding="utf-8") as f:
            f.write(src)
    print("wrote %d programs" % len(P))


if __name__ == "__main__":
    main()

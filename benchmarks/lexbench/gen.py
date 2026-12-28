#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Generate lexbench.alif: the lexing benchmark input.

The original file lived in one workspace and is gone, along with the generator
that made it. What survived is its shape, recorded in benchmarks/parsebench/
README.md: 3,048,803 bytes, 596,201 tokens, 2,200 blocks, 48,400 statements,
SEED 20251225. This generator reproduces that shape from the recorded
parameters. It does not try to land on the exact byte and token counts - those
belonged to a generator nobody can read any more - it produces a file of the
same size, with the same number of blocks and statements, so the lexer and the
parser see the same workload.

Usage:
    python3 benchmarks/lexbench/gen.py /tmp/lexbench.alif
    python3 benchmarks/lexbench/gen.py /tmp/lexbench.alif --blocks 2200
"""
import io
import random
import sys

SEED = 20251225
BLOCKS = 2200
STATEMENTS_PER_BLOCK = 22

# Arabic identifiers and text on purpose: the language's own script is the
# interesting input for a lexer, and the original file was written in it.
NAMES = ["س", "ص", "ع", "ق", "م", "ن", "ه", "ي", "ا", "ب", "ج", "د", "ر", "ز",
         "عدد_صحيح", "عدد_عشري", "قائمة_اعداد", "قاموس_قيم", "نص_طويل", "نتيجة",
         "مجموع", "فرق", "حاصل", "باقي", "مؤقت", "عداد", "فهرس", "طول_القائمة"]
TEXTS = ["ابجد هوز حطي كلمن سعفص قرشت ثخذ ضظغ",
         "لغة الف مكتوبة بالعربية من اولها الى اخرها",
         "اختبار المحلل المعجمي على نص طويل فيه مسافات كثيرة",
         "مثال نصي طويل بعض الشيء ليزيد عدد البايتات دون ان يزيد عدد الرموز",
         "نص فيه ارقام 12345 وحروف لاتينية abcdef وعلامات ترقيم"]
OPS = ["+", "-", "*", "\\", "^"]


def block(rng, index):
    """One function: STATEMENTS_PER_BLOCK statements, no runtime work."""
    out = ["# كتلة %d" % index, "دالة كتلة_%d(س, ص):" % index]
    for _ in range(STATEMENTS_PER_BLOCK):
        kind = rng.randrange(8)
        name = rng.choice(NAMES)
        if kind == 0:
            out.append("\t%s = %d" % (name, rng.randrange(-1000, 100000)))
        elif kind == 1:
            out.append("\t%s = %d.%d" % (name, rng.randrange(0, 1000), rng.randrange(0, 1000)))
        elif kind == 2:
            out.append('\t%s = "%s"' % (name, rng.choice(TEXTS)))
        elif kind == 3:
            out.append("\t%s = س %s ص" % (name, rng.choice(OPS)))
        elif kind == 4:
            out.append("\tاذا س > %d:" % rng.randrange(0, 100))
            out.append("\t\t%s = [%d, %d, %d]" % (name, rng.randrange(9), rng.randrange(9),
                                                  rng.randrange(9)))
        elif kind == 5:
            out.append("\tلكل ع في مدى(%d):" % rng.randrange(1, 20))
            out.append("\t\tس = س + ع")
        elif kind == 6:
            out.append('\t%s = م"{س} و {ص}"' % name)
        else:
            out.append("\tس = س + 1")
    out.append("\tارجع س")
    return out


def main(argv):
    path = argv[1] if len(argv) > 1 else "/tmp/lexbench.alif"
    blocks = BLOCKS
    if "--blocks" in argv:
        blocks = int(argv[argv.index("--blocks") + 1])
    rng = random.Random(SEED)
    lines = ["# ملف قياس التحليل المعجمي - مولَّد بـgen.py، البذرة %d، %d كتلة"
             % (SEED, blocks)]
    for i in range(blocks):
        lines.extend(block(rng, i))
    text = "\n".join(lines) + "\n"
    with io.open(path, "w", encoding="utf-8") as f:
        f.write(text)
    data = text.encode("utf-8")
    print("wrote %s: %d bytes, %d blocks, %d statements, %d lines"
          % (path, len(data), blocks, blocks * STATEMENTS_PER_BLOCK, len(lines)))


if __name__ == "__main__":
    main(sys.argv)

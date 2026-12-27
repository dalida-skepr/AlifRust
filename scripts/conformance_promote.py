#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Promote the conformance corpus programs that both builds agree on into the
conf01_ test series: copy the program and record its .expected from the C++
reference, the way scripts/run-tests.sh compares (stdout and stderr merged).

The programs that disagree are not promoted; they stay in tests/conformance/
as findings. 37_file_io is not promoted either: it writes a file, and the test
series runs every program from the repository root.
"""
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CORPUS = os.path.join(ROOT, "tests", "conformance")
REF = os.path.join(ROOT, "linuxBuild", "build", "alif-cpp")
CAND = os.path.join(ROOT, "linuxBuild", "build", "alif")
ADDRESS = re.compile(r"0x[0-9a-f]{6,}")
SKIP = {"02_float", "04_bitwise", "37_file_io",
        "90_file_no_close", "91_file_two_handles", "92_file_read_after_close",
        "93_file_missing", "94_file_append", "95_file_binary"}

if not os.path.exists(REF):
    sys.exit("no reference binary at %s" % REF)

names = sorted(f[:-5] for f in os.listdir(CORPUS) if f.endswith(".alif"))
promoted = 0
for name in names:
    if name in SKIP:
        continue
    src = os.path.join(CORPUS, name + ".alif")
    dst_name = "conf%02d_%s.alif" % (promoted + 1, name.split("_", 1)[1])
    dst = os.path.join(ROOT, "tests", dst_name)
    shutil.copyfile(src, dst)
    run = subprocess.run([REF, dst], cwd=ROOT, stdout=subprocess.PIPE,
                         stderr=subprocess.STDOUT)
    # Only a program the two builds agree on belongs in the series: a program
    # that is a finding has to keep showing up as a diff, not as a test that
    # fails on the shipped build forever.
    other = subprocess.run([CAND, dst], cwd=ROOT, stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT)
    if other.stdout != run.stdout or other.returncode != run.returncode:
        # An address that moves between runs is not a divergence: compare the
        # two outputs with addresses masked before calling it one.
        if (ADDRESS.sub("0xADDR", run.stdout.decode("utf-8", "replace"))
                != ADDRESS.sub("0xADDR", other.stdout.decode("utf-8", "replace"))
                or other.returncode != run.returncode):
            os.remove(dst)
            print("skip (the two builds differ): %s" % name)
            continue
    # A crash is a finding too, not a test to keep: the program is not
    # promoted, and the empty output it would pin must never pass the gate.
    if run.returncode < 0 or other.returncode < 0:
        os.remove(dst)
        print("skip (a build dies on signal %d): %s"
              % (-min(run.returncode, other.returncode), name))
        continue
    text = run.stdout.decode("utf-8", "replace").replace(ROOT, "<repo>")
    if ADDRESS.search(text):
        # A memory address in the output cannot be pinned in an .expected file.
        os.remove(dst)
        print("skip (address in output): %s" % name)
        continue
    with open(dst[:-5] + ".expected", "w", encoding="utf-8") as f:
        f.write(text)
    promoted += 1

print("promoted %d programs to tests/confNN_*.alif" % promoted)

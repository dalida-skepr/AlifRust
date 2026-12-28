#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Promote the conformance corpus programs that both builds agree on into the
conf01_ test series: copy the program and record its .expected from the C++
reference, the way scripts/run-tests.sh compares (stdout and stderr merged).

The programs that disagree are not promoted; they stay in tests/conformance/
as findings. 37_file_io is not promoted either: it writes a file, and the test
series runs every program from the repository root.
"""
import io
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
KNOWN_CRASHES_FILE = os.path.join(ROOT, "scripts", "conformance_known_crashes.txt")
KNOWN_DIFFS_FILE = os.path.join(ROOT, "scripts", "conformance_known_diffs.txt")
KNOWN_DIFFS = set()
if os.path.exists(KNOWN_DIFFS_FILE):
    for line in io.open(KNOWN_DIFFS_FILE, encoding="utf-8"):
        line = line.split("#", 1)[0].strip()
        if line:
            KNOWN_DIFFS.add(line)

KNOWN_CRASHES = set()
if os.path.exists(KNOWN_CRASHES_FILE):
    for line in io.open(KNOWN_CRASHES_FILE, encoding="utf-8"):
        line = line.split("#", 1)[0].strip()
        if line:
            KNOWN_CRASHES.add(line)

SKIP = {"02_float", "04_bitwise", "37_file_io",
        "90_file_no_close", "91_file_two_handles", "92_file_read_after_close",
        "93_file_missing", "94_file_append", "95_file_binary"}

if not os.path.exists(REF):
    sys.exit("no reference binary at %s" % REF)

MANIFEST = os.path.join(ROOT, "scripts", "conformance_generated.txt")
TESTS = os.path.join(ROOT, "tests")

# What this script generated last time comes from a committed manifest, never
# from the file name: the repository also carries hand-written confNN tests from
# main, and inferring ownership from names is how they were overwritten before.
previous = set()
if os.path.exists(MANIFEST):
    previous = {line.strip() for line in io.open(MANIFEST, encoding="utf-8")
                if line.strip()}
for rel in previous:
    path = os.path.join(ROOT, rel)
    for victim in (path, path[:-5] + ".expected"):
        if os.path.exists(victim):
            os.remove(victim)

names = sorted(f[:-5] for f in os.listdir(CORPUS) if f.endswith(".alif"))
# A number already used by a file this script did not write belongs to main.
reserved = set()
for f in os.listdir(TESTS):
    if f.startswith("conf") and f.endswith(".alif"):
        if os.path.join("tests", f) not in previous:
            reserved.add(f.split("_", 1)[0])

generated = []

promoted = 0
port_holes = []
new_crashes = []
for name in names:
    if name in SKIP:
        continue
    src = os.path.join(CORPUS, name + ".alif")
    index = promoted + 1
    while "conf%02d" % index in reserved:
        index += 1
    dst_name = "conf%02d_%s.alif" % (index, name.split("_", 1)[1])
    dst = os.path.join(ROOT, "tests", dst_name)
    shutil.copyfile(src, dst)
    # stdin comes from /dev/null, the way scripts/run-tests.sh does it: a
    # program that reads input must see end-of-file, not block the whole run.
    run = subprocess.run([REF, dst], cwd=ROOT, stdin=subprocess.DEVNULL,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    # Only a program the two builds agree on belongs in the series: a program
    # that is a finding has to keep showing up as a diff, not as a test that
    # fails on the shipped build forever.
    other = subprocess.run([CAND, dst], cwd=ROOT, stdin=subprocess.DEVNULL,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if other.stdout != run.stdout or other.returncode != run.returncode:
        # An address that moves between runs is not a divergence: compare the
        # two outputs with addresses masked before calling it one.
        if (ADDRESS.sub("0xADDR", run.stdout.decode("utf-8", "replace"))
                != ADDRESS.sub("0xADDR", other.stdout.decode("utf-8", "replace"))
                or other.returncode != run.returncode):
            os.remove(dst)
            if name in KNOWN_DIFFS:
                print("skip (documented difference, see scripts/conformance_known_diffs.txt): %s"
                      % name)
            elif run.returncode >= 0 and other.returncode != run.returncode:
                # The reference ran the program and the port did not: that is a
                # port hole, and a port hole blocks a release. Record it and
                # fail at the end instead of skipping it quietly.
                port_holes.append(name)
                print("PORT HOLE (the reference works, the port does not): %s"
                      % name)
            else:
                print("skip (the two builds differ): %s" % name)
            continue
    # A crash is a finding too, not a test to keep: the program is not
    # promoted, and the empty output it would pin must never pass the gate.
    if run.returncode < 0 or other.returncode < 0:
        os.remove(dst)
        if name in KNOWN_CRASHES:
            print("skip (known language crash, signal %d): %s"
                  % (-min(run.returncode, other.returncode), name))
        else:
            # A crash nobody has written down is a regression until it is one.
            new_crashes.append(name)
            print("CRASH (not in scripts/conformance_known_crashes.txt): %s" % name)
        continue
    text = run.stdout.decode("utf-8", "replace").replace(ROOT, "<repo>")
    if ADDRESS.search(text):
        # A memory address in the output cannot be pinned in an .expected file.
        os.remove(dst)
        print("skip (address in output): %s" % name)
        continue
    with open(dst[:-5] + ".expected", "w", encoding="utf-8") as f:
        f.write(text)
    generated.append(os.path.relpath(dst, ROOT))
    promoted += 1

io.open(MANIFEST, "w", encoding="utf-8").write("\n".join(generated) + "\n")
print("promoted %d programs to tests/confNN_*.alif" % promoted)
if new_crashes:
    print("undocumented crashes: %d" % len(new_crashes))
    for name in new_crashes:
        print("  %s" % name)
if port_holes or new_crashes:
    # documents/port-gaps.md owns the record; this is the gate that enforces it.
    print("port holes: %d (documents/port-gaps.md)" % len(port_holes))
    for name in port_holes:
        print("  %s" % name)
    sys.exit(1)

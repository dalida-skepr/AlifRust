#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Promote the conformance corpus programs that both builds agree on into the
conf01_ test series: copy the program and record its .expected from the C++
reference, the way scripts/run-tests.sh compares (stdout and stderr merged).

The programs that disagree are not promoted; they stay in tests/conformance/
as findings. 37_file_io is not promoted either: it writes a file, and the test
series runs every program from the repository root.

Two rules this file exists to enforce, both learned the hard way:

1. A program keeps the number it was given the first time it was promoted.
   The number is stored in scripts/conformance_generated.txt next to the corpus
   program it belongs to, and is never derived from a sort index again. It used
   to be `index = promoted + 1` over a sorted listing, so one program joining
   near the front of the sort renumbered every file after it: a merge that made
   fifteen more programs promotable rewrote the whole series (1033 paths).
   A new program takes the next free number at the end.

   Never hand-name a confNN file. A name written by hand is a number the
   manifest does not know, so the next pass writes its own number for the same
   program and the gate runs it twice under two names (conf424/conf425, 2026-12-28).
   Take the number the promoter prints and nothing else.

2. The run writes before it deletes, and it never touches an existing .expected
   until the whole corpus has been measured. The program files are written at
   their final path first (the bytes are the corpus copy, so an unchanged
   program is not a change), the expected outputs are staged, and only a run
   that finishes moves them into place and removes what is no longer promoted.
   The old order - delete every file in the manifest, then run - meant an
   interrupted run, a timeout, or even a dry run destroyed the series: a
   `--plan` pass that was supposed to write nothing deleted 746 files before it
   printed its plan. Do not move that delete back to the front.

--plan prints the assignment (and any program that would change name) without
writing a single file.
"""
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CORPUS = os.path.join(ROOT, "tests", "conformance")
# المرجع هو البناء الذي استُبعدت منه كل الأجساد المنقولة (scripts/build-reference.sh),
# لا alif-cpp: ذاك بناء مختلط يمرّر -DALIF_RUST_RUNTIME، فاتفاقه مع بناء رست على
# المقاطع العشرة يعني تنفيذًا واحدًا مرتين (2026-12-28).
REF = os.path.join(ROOT, "linuxBuild", "build", "alif-reference")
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
        # برامج الإلحاق غير معزولة: تُلحق بملف يبقى في جذر المستودع، فالدورة
        # الثانية تعطي خرجًا مختلفًا، والبوابة تنحدر من نفسها.
        "file02_append", "io03_append",
        "90_file_no_close", "91_file_two_handles", "92_file_read_after_close",
        "93_file_missing", "94_file_append", "95_file_binary"}

if not os.path.exists(REF):
    sys.exit("no reference binary at %s" % REF)

MANIFEST = os.path.join(ROOT, "scripts", "conformance_generated.txt")
# لا توليد في tests/: السلسلة الثانية تُعاد من المخطّط وحده، فتتضاعف البوابة.
if "--write-tests" not in sys.argv and os.environ.get("ALIF_PROMOTE_WRITE_TESTS") != "1":
    sys.exit("promote: generating tests/confNN_*.alif is retired; pin in place under tests/conformance/ instead")
TESTS = os.path.join(ROOT, "tests")
STAGE = os.path.join(TESTS, ".promote_stage")
# Measuring 395 programs against two binaries takes about 150 seconds, longer
# than one command window, so the measurement is cached: a program already
# measured against these exact binaries is not measured again on the next pass.
# The key carries the binary bytes, so a rebuild invalidates it by itself, and
# the program's own bytes, so an edit does too.
#
# The dangerous case is not the stale answer that is wrong. A stale answer that
# is wrong gets caught: the gate fails and someone looks. The dangerous one is
# the stale answer that is still correct for the new program - it goes through
# silently and records a measurement of a file that no longer exists. That is
# why the program's bytes are in the key rather than only its name, and why an
# entry that cannot be matched is dropped instead of reused.
CACHE = "/tmp/alif_promote_cache.json"
# Every path this run has written a program to, recorded as it is written: a
# pass that is killed before it saves the cache still leaves those files on
# disk, and the next pass must know they are its own and not main's tests.
INFLIGHT = "/tmp/alif_promote_inflight.txt"

def cache_key():
    h = hashlib.sha1()
    for path in (REF, CAND):
        with open(path, "rb") as f:
            while True:
                chunk = f.read(1 << 20)
                if not chunk:
                    break
                h.update(chunk)
    return h.hexdigest()


KEY = cache_key()
cache = {}
if os.path.exists(CACHE):
    try:
        with open(CACHE, encoding="utf-8") as f:
            stored = json.load(f)
        if stored.get("key") == KEY:
            cache = stored.get("programs", {})
    except (ValueError, OSError):
        cache = {}

def save_cache():
    try:
        with open(CACHE, "w", encoding="utf-8") as f:
            json.dump({"key": KEY, "programs": cache}, f)
    except OSError:
        pass

# What this script generated last time comes from a committed manifest, never
# from the file name: the repository also carries hand-written confNN tests from
# main, and inferring ownership from names is how they were overwritten before.
# A v1 manifest is one path per line; a v2 manifest is path<TAB>corpus name.
entries = []
if os.path.exists(MANIFEST):
    for line in io.open(MANIFEST, encoding="utf-8"):
        line = line.rstrip("\n")
        if not line.strip():
            continue
        if "\t" in line:
            path, name = line.split("\t", 1)
        else:
            path, name = line.strip(), None
        entries.append((path.strip(), name.strip() if name else None))
previous_paths = set(path for path, _ in entries)

names = sorted(f[:-5] for f in os.listdir(CORPUS) if f.endswith(".alif"))

# A number already used by a file this script did not write belongs to main.
# A file left behind by an interrupted run of this script is not main's: the
# measurement cache knows every path the last pass wrote, and a number that is
# only held by one of those is still ours to reuse. Without this the leftovers
# of an interrupted pass shift every later allocation on the next one, and the
# expected text of a program ends up naming a different file.
left_by_us = set(cache.keys())
if os.path.exists(INFLIGHT):
    with io.open(INFLIGHT, encoding="utf-8") as f:
        left_by_us.update(line.strip() for line in f if line.strip())
reserved = set()
for f in os.listdir(TESTS):
    if f.startswith("conf") and f.endswith(".alif"):
        rel = os.path.join("tests", f)
        if rel in previous_paths or rel in left_by_us:
            continue
        reserved.add(f.split("_", 1)[0])

# The ownership map: corpus program -> the path it already owns.
own = {}
for path, name in entries:
    if name:
        own[name] = path
# A program measured by an interrupted pass keeps the path that pass gave it:
# the cache records the corpus name beside the path it was written at.
for path, entry in cache.items():
    if len(entry) > 2 and entry[2] and entry[2] not in own:
        own[entry[2]] = path

# Migration from a v1 manifest, which recorded only the path: reproduce the
# positional mapping that produced those paths, and freeze it as the starting
# map. Nothing is renamed on the day the schema changes.
if any(name is None for _, name in entries):
    # Identity, not position: a promoted .alif is a byte copy of its corpus
    # program, so the bytes say which program a path belongs to. Only a program
    # whose corpus copy was edited since it was promoted falls back to the name
    # suffix, and only a program that is both edited and ambiguous gets a fresh
    # number.
    by_bytes = {}
    for name in names:
        with open(os.path.join(CORPUS, name + ".alif"), "rb") as f:
            by_bytes.setdefault(f.read(), []).append(name)
    for path, name in entries:
        if name:
            continue
        abs_path = os.path.join(ROOT, path)
        found = None
        if os.path.exists(abs_path):
            with open(abs_path, "rb") as f:
                same = by_bytes.get(f.read(), [])
            if len(same) == 1:
                found = same[0]
        if found is None:
            rest = os.path.basename(path)[:-5].split("_", 1)[-1]
            same_rest = [n for n in names if n.split("_", 1)[1] == rest]
            if len(same_rest) == 1:
                found = same_rest[0]
        if found is not None and found not in own:
            own[found] = path

used_numbers = set()
for path in own.values():
    m = re.search(r"conf(\d+)_", os.path.basename(path))
    if m:
        used_numbers.add(int(m.group(1)))

next_free = 1


def allocate():
    """The next number no other program and no hand-written test holds."""
    global next_free
    while True:
        num = next_free
        next_free += 1
        if "conf%02d" % num in reserved or num in used_numbers:
            continue
        used_numbers.add(num)
        return "conf%02d" % num


plan = []
for name in names:
    if name in SKIP:
        continue
    dst = own.get(name)
    if dst is None:
        # برنامج بلا شرطة سفلية في اسمه (alias) كان يُسقط المروّج بـIndexError:
        # split("_", 1)[1] على قائمة من عنصر واحد. الاسم كله يُستعمل حين لا شرطة.
        suffix = name.split("_", 1)[1] if "_" in name else name
        dst = "tests/%s_%s.alif" % (allocate(), suffix)
    plan.append((name, dst))

if "--plan" in sys.argv:
    moved = [(n, d) for n, d in plan if d not in previous_paths]
    print("plan: %d programs to measure, %d at a name they do not have yet"
          % (len(plan), len(moved)))
    for name, dst in moved:
        print("  %s -> %s" % (name, dst))
    sys.exit(0)

shutil.rmtree(STAGE, ignore_errors=True)
os.makedirs(STAGE)

promoted = 0
measured = 0
port_holes = []
new_crashes = []
generated = []          # (path, corpus name) of everything that is promoted
staged = []             # (expected path, text) waiting for the commit phase
written = set()         # every .alif this run put at a final path

for name, dst in plan:
    src = os.path.join(CORPUS, name + ".alif")
    dst_abs = os.path.join(ROOT, dst)
    # The program's own bytes are part of the key. Without them an edit to a
    # program serves the verdict measured before the edit, and the promotion
    # then reports a measurement of something that no longer exists.
    with open(src, "rb") as f:
        srcSha = hashlib.sha1(f.read()).hexdigest()
    key = name + ":" + srcSha
    cached = cache.get(key)
    if cached is not None:
        kind = cached[0]
        if kind == "promote":
            shutil.copyfile(src, dst_abs)
            written.add(dst)
            with open(os.path.join(STAGE, os.path.basename(dst)[:-5] + ".expected"),
                      "w", encoding="utf-8") as f:
                f.write(cached[1])
            staged.append((dst[:-5] + ".expected",
                           os.path.join(STAGE, os.path.basename(dst)[:-5] + ".expected")))
            generated.append((dst, name))
            promoted += 1
            continue
        if kind == "skip":
            print("skip (cached): %s" % name)
            continue
    measured += 1
    if measured % 25 == 0:
        # Dumping the whole cache after every program costs more than measuring
        # one, once the expected texts get big.
        save_cache()
    shutil.copyfile(src, dst_abs)
    written.add(dst)
    with io.open(INFLIGHT, "a", encoding="utf-8") as f:
        f.write(dst + "\n")
    # stdin comes from /dev/null, the way scripts/run-tests.sh does it: a
    # program that reads input must see end-of-file, not block the whole run.
    run = subprocess.run([REF, dst_abs], cwd=ROOT, stdin=subprocess.DEVNULL,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    # Only a program the two builds agree on belongs in the series: a program
    # that is a finding has to keep showing up as a diff, not as a test that
    # fails on the shipped build forever.
    other = subprocess.run([CAND, dst_abs], cwd=ROOT, stdin=subprocess.DEVNULL,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if other.stdout != run.stdout or other.returncode != run.returncode:
        # An address that moves between runs is not a divergence: compare the
        # two outputs with addresses masked before calling it one.
        if (ADDRESS.sub("0xADDR", run.stdout.decode("utf-8", "replace"))
                != ADDRESS.sub("0xADDR", other.stdout.decode("utf-8", "replace"))
                or other.returncode != run.returncode):
            os.remove(dst_abs)
            written.discard(dst)
            cache[key] = ["skip"]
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
        os.remove(dst_abs)
        written.discard(dst)
        cache[key] = ["skip"]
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
        os.remove(dst_abs)
        written.discard(dst)
        cache[key] = ["skip"]
        print("skip (address in output): %s" % name)
        continue
    stage_path = os.path.join(STAGE, os.path.basename(dst)[:-5] + ".expected")
    with open(stage_path, "w", encoding="utf-8") as f:
        f.write(text)
    staged.append((dst[:-5] + ".expected", stage_path))
    generated.append((dst, name))
    cache[key] = ["promote", text]
    promoted += 1

save_cache()

# Commit phase: everything above measured clean, so now the series may change.
for final, stage_path in staged:
    shutil.move(stage_path, os.path.join(ROOT, final))
shutil.rmtree(STAGE, ignore_errors=True)
if os.path.exists(INFLIGHT):
    os.remove(INFLIGHT)

keep = set(p for p, _ in generated)
# لا يُحذف تثبيت انحدر تلقائيًا. الحذف هو كيف يصير اختلاف معروف غير مرئي: برنامج
# كان أخضر ثم صار مختلفًا يعني إمّا عيبًا جديدًا وإمّا اختلافًا مقصودًا يُبقى أحمر
# دليلًا (conf328/conf430 كذلك). المروّج يبلّغ ويترك القرار لإنسان: يُحذف التثبيت،
# أو يُعاد تثبيته، أو يبقى أحمر. الحذف يدويّ دائمًا.
stalePins = [p for p in sorted(previous_paths - keep)
             if os.path.exists(os.path.join(ROOT, p))]
if stalePins:
    print("PINS KEPT, NOT DELETED - these stopped being promoted and a human decides:")
    for p in stalePins:
        print("  %s" % p)
    print("  (delete the .alif and .expected by hand, re-pin, or keep it red on purpose)")
# الترويج إلى tests/confNN_*.alif أُوقف: السلسلة الوحيدة هي التثبيت في المكان،
# .expected بجانب برنامجه في tests/conformance/. المخطّط كان يكتب هذا الملف
# ويولّد السلسلة الثانية، فتسجيل البوابة كان يعدّ البرامج مرتين. إعادة الترويج
# ليكتب في المكان مهمة مالك الأداة، لا هذا الحارس.
print("promoted %d programs (manifest retired: pin in place under tests/conformance/)" % promoted)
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

#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Pin the conformance corpus in place: measure each program against the two
builds and write the .expected BESIDE the program, the way scripts/run-tests.sh
compares (stdout and stderr merged, one file per program).

This replaces the conf01_ series. The series is retired: one program, one
.expected, one owner, no manifest, no second copy of the same program under a
number. Nothing here creates a program file - it only ever writes the .expected
that belongs to a program already in tests/conformance/.

What it will not do, and why:

1. It does not overwrite an .expected that disagrees with the measurement. It
   prints STALE PIN and leaves the file. Re-pinning from a build you have not
   identified is how a bug gets written into the baseline permanently; a human
   decides, the same way PINS KEPT worked in the series version.
2. It does not pin a program the two builds disagree on. A disagreement is a
   finding, not a test that fails on the shipped build forever.
3. It does not pin a crash, and it does not pin output that carries a memory
   address: an address that moves between runs cannot be a baseline.
4. It does not pin a program listed in SKIP (non-hermetic: appends to a file in
   the repository root, so the second run differs and the gate walks downhill).

--plan prints what it would write and writes nothing.
"""
import hashlib
import io
import json
import os
import re
import subprocess
import sys


# رسائل هذا السكربت قد تكون عربية، وطرفية ويندوز الافتراضية cp1252 فتُسقطه
# بـ UnicodeEncodeError عند أول رسالة - أي عند الفشل، وهو أسوأ موضع للسقوط.
# الإخراج UTF-8 مع بديل، مرة واحدة هنا لا عند كل طباعة.
try:
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')
except Exception:
    pass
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


def names_from(path):
    out = set()
    if os.path.exists(path):
        for line in io.open(path, encoding="utf-8"):
            line = line.split("#", 1)[0].strip()
            if line:
                out.add(line)
    return out


KNOWN_DIFFS = names_from(KNOWN_DIFFS_FILE)
KNOWN_CRASHES = names_from(KNOWN_CRASHES_FILE)

SKIP = {"02_float", "04_bitwise", "37_file_io",
        # برامج الإلحاق غير معزولة: تُلحق بملف يبقى في جذر المستودع، فالدورة
        # الثانية تعطي خرجًا مختلفًا، والبوابة تنحدر من نفسها.
        "file02_append", "io03_append",
        "90_file_no_close", "91_file_two_handles", "92_file_read_after_close",
        "93_file_missing", "94_file_append", "95_file_binary"}

if not os.path.exists(REF):
    sys.exit("no reference binary at %s" % REF)
if not os.path.exists(CAND):
    sys.exit("no shipped build at %s" % CAND)

PLAN = "--plan" in sys.argv
# Measuring the whole corpus against two binaries takes longer than one command
# window, so a measurement is cached. The key carries both binaries' bytes and
# the program's own bytes: a rebuild invalidates it, and so does an edit. An
# entry that cannot be matched is dropped rather than reused - the dangerous
# stale answer is the one that is still correct for a different program.
CACHE = "/tmp/alif_pin_cache.json"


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
    if PLAN:
        return
    try:
        with open(CACHE, "w", encoding="utf-8") as f:
            json.dump({"key": KEY, "programs": cache}, f)
    except OSError:
        pass


def run(binary, program):
    p = subprocess.run([binary, program], cwd=ROOT, stdin=subprocess.DEVNULL,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    return p.returncode, p.stdout.decode("utf-8", "replace").replace(ROOT, "<repo>")


def normalise(text):
    """The same normalisation scripts/run-tests.sh applies before it compares:
    every address becomes <addr>. The .expected files hold <addr>, so a pin
    recorded here reads the same way the gate reads it. A build that prints a
    different NUMBER of addresses still differs - the text around them moves."""
    return ADDRESS.sub("<addr>", text)


programs = sorted(f for f in os.listdir(CORPUS) if f.endswith(".alif"))
written = 0
already = 0
stale = []
skipped = []
findings = []
crashes = []
port_holes = []
measured = 0
staged = []          # (expected path, text) applied only after the whole pass

for f in programs:
    name = f[:-5]
    if name in SKIP:
        skipped.append((name, "SKIP (not hermetic)"))
        continue
    src = os.path.join(CORPUS, f)
    exp = os.path.join(CORPUS, name + ".expected")
    with open(src, "rb") as fh:
        sha = hashlib.sha1(fh.read()).hexdigest()
    key = name + ":" + sha

    cached = cache.get(key)
    if cached is not None:
        kind = cached[0]
        if kind == "pin":
            text = cached[1]
        elif kind == "finding":
            findings.append((name, cached[1] if len(cached) > 1 else "the two builds differ"))
            continue
        elif kind == "crash":
            # the cache path must classify the same way a fresh measurement does,
            # or a documented difference is reported as an undocumented crash
            if name in KNOWN_DIFFS:
                findings.append((name, "the two builds differ (see scripts/conformance_known_diffs.txt)"))
            else:
                crashes.append(name if name in KNOWN_CRASHES
                               else name + " (NOT in scripts/conformance_known_crashes.txt)")
            continue
        elif kind == "skip":
            skipped.append((name, cached[1] if len(cached) > 1 else "skip"))
            continue
        else:
            cached = None
    if cached is None:
        measured += 1
        if measured % 25 == 0:
            save_cache()
        ref_rc, ref_out = run(REF, src)
        cand_rc, cand_out = run(CAND, src)
        if ref_rc < 0 or cand_rc < 0:
            cache[key] = ["crash"]
            if name in KNOWN_DIFFS:
                # a documented difference that happens to crash: the diff file
                # owns the record, and it stays a diff in the gate
                findings.append((name, "the two builds differ (see scripts/conformance_known_diffs.txt)"))
            elif name in KNOWN_CRASHES:
                crashes.append(name)
            else:
                crashes.append(name + " (NOT in scripts/conformance_known_crashes.txt)")
            continue
        if ref_out != cand_out or ref_rc != cand_rc:
            if normalise(ref_out) == normalise(cand_out) and ref_rc == cand_rc:
                # addresses only: pin the normalised text, it is the stable part
                text = normalise(ref_out)
            else:
                cache[key] = ["finding"]
                findings.append((name, "the two builds differ (see scripts/conformance_known_diffs.txt)"))
                if ref_rc == 0 and cand_rc != 0:
                    port_holes.append(name)
                continue
        else:
            text = ref_out
        text = normalise(text)
        if ADDRESS.search(text):
            cache[key] = ["skip", "address in output"]
            skipped.append((name, "address in output"))
            continue
        cache[key] = ["pin", text]
    else:
        text = cached[1]

    if os.path.exists(exp):
        with io.open(exp, encoding="utf-8") as fh:
            have = fh.read()
        if have == text:
            already += 1
        else:
            stale.append(name)
        continue
    staged.append((exp, text))
    written += 1
    if PLAN:
        print("would pin %s" % os.path.relpath(exp, ROOT))

save_cache()

if not PLAN:
    for exp, text in staged:
        with io.open(exp, "w", encoding="utf-8") as fh:
            fh.write(text)

print("pinned in place: %d new, %d already correct, %d measured this pass"
      % (written, already, measured))
if stale:
    print("STALE PIN, NOT OVERWRITTEN - a human decides (re-pin by hand, or the "
          "difference is the finding):")
    for name in stale:
        print("  tests/conformance/%s.expected" % name)
if findings:
    print("findings (not pinned): %d" % len(findings))
    for name, why in findings:
        print("  %s: %s" % (name, why))
if crashes:
    print("crashes (not pinned): %d" % len(crashes))
    for name in crashes:
        print("  %s" % name)
if skipped:
    print("skipped: %d" % len(skipped))
    for name, why in skipped:
        print("  %s: %s" % (name, why))

new_crashes = [c for c in crashes if "NOT in" in c]
if port_holes or new_crashes:
    # documents/port-gaps.md owns the record; this is the gate that enforces it.
    print("port holes: %d (documents/port-gaps.md)" % len(port_holes))
    for name in port_holes:
        print("  %s" % name)
    sys.exit(1)

#!/bin/bash
# Measures the built binary against the C++ reference kept beside it and prints the
# table the release body quotes. Ten rounds, alternating inside every round: the
# first binary in a round pays the cache warm-up, so block-by-block order gives the
# first one an optimistic number.
#
#   bash scripts/bench-release.sh [rounds]
#
# Paths are from the repository root; the workflow's jobs default to linuxBuild.
set -uo pipefail
ROUNDS=${1:-10}
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
cd "$ROOT" || exit 2
# Optional paths: the release job measures the artifact it is about to publish
# against a reference built on the same runner, not the tree build.
NEW=${2:-linuxBuild/build/alif}
REF=${3:-linuxBuild/build/alif_cpp}
for f in "$NEW" "$REF"; do
    [ -x "$f" ] || { echo "bench: missing $f" >&2; exit 2; }
done
python3 - "$NEW" "$REF" "$ROUNDS" <<'PY'
import subprocess, sys, time, statistics
new, ref, rounds = sys.argv[1], sys.argv[2], int(sys.argv[3])
progs = ['b1_nested','b2_sort','b3_queens','b4_graph','b5_hash','b6_matmul','b11_attr']
def run(binary, prog):
    t = time.perf_counter()
    subprocess.run([binary, prog], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return time.perf_counter() - t
total_new = total_ref = 0.0
print("program      new(ms)  ref(ms)  ratio")
for name in progs:
    prog = f'benchmarks/{name}.alif'
    a, b = [], []
    for i in range(rounds):
        if i % 2 == 0:
            a.append(run(new, prog)); b.append(run(ref, prog))
        else:
            b.append(run(ref, prog)); a.append(run(new, prog))
    ma, mb = statistics.median(a), statistics.median(b)
    total_new += ma; total_ref += mb
    print(f"{name:<12} {ma*1000:8.0f} {mb*1000:8.0f}  {ma/mb:.3f}")
print(f"{'TOTAL':<12} {total_new*1000:8.0f} {total_ref*1000:8.0f}  {total_new/total_ref:.3f}")
PY

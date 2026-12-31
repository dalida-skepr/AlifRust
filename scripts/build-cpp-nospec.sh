#!/bin/sh
# Build an unspecialised C++ reference: the same tree with the adaptive counter
# forced off, so the loop never rewrites an instruction. This is the control for
# every "what would the C++ cost without specialisation" question - notably the
# b4 and b5 handler work, where comparing against the specialising build hides the
# fact that the two loops are running different instructions.
#
# Builds in a throwaway worktree so the working tree, its objects and its flags are
# untouched. Output: <repo>/linuxBuild/build/alif_cpp_nospec
#
# Usage: scripts/build-cpp-nospec.sh
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
wt="$tmp/tree"
cleanup() {
    git -C "$root" worktree remove --force "$wt" 2>/dev/null || true
    rm -rf "$tmp"
}
trap cleanup EXIT INT TERM

git -C "$root" worktree add --detach --quiet "$wt" HEAD
python3 - "$wt" <<'PY'
import sys
p = sys.argv[1] + '/source/AlifCore/Include/Main/AlifEvalMacros.h'
s = open(p).read()
old = """#define ADAPTIVE_COUNTER_TRIGGERS(_counter) \\
    backoff_counterTriggers(forge_backoffCounter((_counter))) // 301"""
new = """#define ADAPTIVE_COUNTER_TRIGGERS(_counter) (0) /* measurement build: no specialisation */"""
if old not in s:
    sys.exit('ADAPTIVE_COUNTER_TRIGGERS not found - the macro moved, fix this script')
open(p, 'w').write(s.replace(old, new, 1))
PY
jobs=$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 2)
( cd "$wt/linuxBuild" && make release -j"$jobs" >/dev/null < /dev/null )
cp "$wt/linuxBuild/build/alif" "$root/linuxBuild/build/alif_cpp_nospec"
echo "built $root/linuxBuild/build/alif_cpp_nospec (no specialisation)"

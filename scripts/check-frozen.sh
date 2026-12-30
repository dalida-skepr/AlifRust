#!/bin/bash
# The frozen modules are generated into tracked headers by the build, so a build
# leaves the tree dirty whenever the generated form has moved ahead of what is
# committed. That is a trap: the gate commits paths, and a dirty tree makes every
# later diff a lie about what changed.
#
# This regenerates the three headers and compares them with the copies COMMITTED
# in HEAD - not with the files on disk. After a build the working tree already
# holds the generated form, so comparing against the disk reports ok in exactly
# the case this exists to catch: a committed copy that has drifted from its
# source. The question is "is what we committed what the build generates", never
# "does the build agree with itself". Deterministic as of 2026-12-28: the same source and the same
# freezemodule give the same bytes, across a full rebuild of freezemodule too.
#
#   bash scripts/check-frozen.sh            # check, exit 1 on drift
#   WRITE=1 bash scripts/check-frozen.sh    # regenerate the committed copies
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
cd "$ROOT" || exit 2
FM=linuxBuild/build/freezemodule
[ -x "$FM" ] || { echo "check-frozen: no freezemodule at $FM (build first)" >&2; exit 2; }
DIR=source/AlifCore/Include/Main/FrozenModules
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
set -- "GetPath:source/Modules/تحديد_المسارات.alif:GetPath.h" \
       "Importlib._bootstrap:library/مكتبة_الاستيراد/برنامج_الاقلاع.alif:Importlib._bootstrap.h" \
       "Importlib._bootstrap_external:library/مكتبة_الاستيراد/برنامج_الاقلاع_الخارجي.alif:Importlib._bootstrap_external.h"
bad=0
for spec in "$@"; do
    name=${spec%%:*}; rest=${spec#*:}; src=${rest%%:*}; out=${rest##*:}
    if ! "$FM" "$name" "$src" "$TMP/$out" >/dev/null 2>&1; then
        echo "check-frozen: freezemodule failed for $name" >&2; exit 2
    fi
    if ! git show "HEAD:$DIR/$out" > "$TMP/committed_$out" 2>/dev/null; then
        # .gitignore keeps the Importlib headers out of the tree on purpose: they
        # are regenerated on every build and a tracked copy would churn. A header
        # that is ignored by design cannot drift from a committed copy, so the
        # check says what it covers instead of calling it drift - and a header
        # that is NOT ignored and not committed is still drift.
        if git check-ignore -q "$DIR/$out"; then
            echo "frozen generated, not tracked: $out (ignored by .gitignore, nothing to compare)"
        else
            echo "frozen DRIFT: $out (not committed at all)"
            bad=$((bad + 1))
        fi
        continue
    fi
    if cmp -s "$TMP/$out" "$TMP/committed_$out"; then
        echo "frozen ok: $out"
    else
        bad=$((bad + 1))
        echo "frozen DRIFT: $out (committed copy differs from what the build generates)"
        if [ "${WRITE:-0}" = "1" ]; then cp "$TMP/$out" "$DIR/$out"; echo "  written to the working tree; commit it"; fi
    fi
done
[ "$bad" -eq 0 ] || { echo "check-frozen: $bad of 3 headers differ from their sources"; exit 1; }
exit 0

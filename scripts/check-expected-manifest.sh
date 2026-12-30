#!/bin/bash
# فحص رخيص: هل تغيّر أي .expected من غير أن يُعاد اشتقاقه؟
# scripts/check-expected-source.sh هو الفحص الكامل (يعيد تشغيل المرجع على ٩٠٠ برنامج)،
# وهذا السكربت يثبت أن الفحص الكامل جرى بعد آخر تعديل: بيقارن بصمات كل ملفات .expected
# بملف البصمات المسجَّل. أي اختلاف معناه أن .expected تعدّل ولم يُعَد اشتقاقه.
set -u
ROOT="$(pwd)"
MANIFEST="scripts/expected-manifest.sha256"
if [ "${1:-}" = "--record" ]; then
	find tests examples -name '*.expected' -type f | LC_ALL=C sort | xargs sha256sum > "$MANIFEST"
	echo "recorded $(grep -c '' "$MANIFEST") expectations in $MANIFEST"
	exit 0
fi
if [ ! -f "$MANIFEST" ]; then
	echo "no manifest at $MANIFEST - run: bash scripts/check-expected-manifest.sh --record" >&2
	exit 2
fi
current=$(mktemp)
find tests examples -name '*.expected' -type f | LC_ALL=C sort | xargs sha256sum > "$current"
if diff -q "$MANIFEST" "$current" > /dev/null; then
	echo "expected manifest matches: $(grep -c '' "$MANIFEST") files"
	rm -f "$current"
	exit 0
fi
echo "MISMATCH: an .expected changed without re-deriving it from the reference" >&2
diff "$MANIFEST" "$current" | sed -n '1,20p' >&2
echo "run scripts/check-expected-source.sh, then record with --record in the same commit" >&2
rm -f "$current"
exit 1

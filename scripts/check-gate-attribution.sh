#!/bin/sh
# رقم البوابة يُنسب لالتزام يُبنى.
#
# الحالة التي أنشأت هذا الفحص: قياس جرى على شجرة عمل فيها نصف دالة منقول، والالتزام المدفوع
# كان ناقصها، فسقط البناء بـundefined reference عند أول من حاول يقيس. الرقم كان صحيحًا على
# شجرة لم توجد في أي التزام.
#
#   bash scripts/check-gate-attribution.sh <gated-commit> [binary]
#
# يطبع الالتزام الحالي وبصمة الثنائي، ويفشل إذا كانت الشجرة غير نظيفة أو تغيّر أي ملف شيفرة
# منذ الالتزام المقيس - لأن البصمة حينها لا تخص الالتزام الحالي.
set -eu
gated=${1:?usage: check-gate-attribution.sh <gated-commit> [binary]}
# مسار الثنائي وسيط لا ثابت: البوابة تقيس ثنائيًا تمرّره، والحارس كان بيفحص
# linuxBuild/build/alif وحده فيمرّ فاضي على أي بوابة ثنائيها في مسار تاني.
bin=${2:-linuxBuild/build/alif}
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

dirty=$(git status --porcelain)
if [ -n "$dirty" ]; then
	echo "GATE-ATTRIBUTION: working tree is not clean; a number measured here belongs to no commit" >&2
	printf '%s\n' "$dirty" >&2
	exit 1
fi

echo "gated at:  $(git rev-parse --short "$gated")"
echo "HEAD:      $(git rev-parse --short HEAD)"
# كان: `[ -f binary ] && md5sum || echo MISSING` تحت `set -eu`. تعبير `A && B || C`
# ينجح دائمًا لأن C ينجح، فالغائب يُطبع MISSING ويخرج السكربت **ناجحًا** - رقم
# بوابة بلا ثنائي. الغائب فشل صريح.
if [ ! -f "$bin" ]; then
	echo "GATE-ATTRIBUTION: لا ثنائي في $bin - لا شيء يُنسب، ولا رقم يُقال" >&2
	exit 1
fi
# الهوية = مدخلات المصدر، البصمة = sha256 للثنائي. md5 يُطبع للتوافق مع السجلات القديمة.
echo "binary: md5 $(md5sum "$bin" | cut -d' ' -f1) · sha256 $(sha256sum "$bin" | cut -d' ' -f1)"

changed=$(git diff --name-only "$gated"..HEAD -- '*.cpp' '*.h' '*.hpp' '*.rs' || true)
if [ -n "$changed" ]; then
	echo "GATE-ATTRIBUTION: source changed since the gated commit; the binary is stale, rebuild and re-gate" >&2
	printf '%s\n' "$changed" >&2
	exit 1
fi
echo "no source changed since the gated commit: the measured binary still belongs to HEAD"

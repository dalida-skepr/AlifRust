#!/bin/bash
# الدفع إلى main، مع حارس على الفرع.
#
# بقينا ندفع HEAD:main من فرع اسمه locale/gate لأن مجلد العمل بقي على فرع آخر
# بعد شغل سابق، ولم يظهر ذلك إلا عند أول rebase. التسمية الخاطئة على محتوى صحيح
# لا تؤذي حتى تؤذي فجأة. هذا السكربت يرفض الدفع إن لم يكن HEAD على main، ويرفض
# إن لم يكن origin/main سلفًا لـHEAD (أي إن هناك ما يحتاج دمجًا لا دفعًا)، ويرفض
# شجرة عمل غير نظيفة، ويشغّل فحص ويندوز قبل الدفع.
#
#   bash scripts/push-main.sh            # يدفع HEAD إلى origin/main
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2

br=$(git rev-parse --abbrev-ref HEAD)
if [ "$br" != "main" ]; then
	echo "push-main: HEAD على '$br' لا main — لا دفع" >&2
	exit 1
fi

if [ -n "$(git status --porcelain)" ]; then
	echo "push-main: شجرة العمل غير نظيفة — لا دفع" >&2
	git status --short | head -5 >&2
	exit 1
fi

git fetch -q origin main || { echo "push-main: فشل الجلب" >&2; exit 1; }
if ! git merge-base --is-ancestor origin/main HEAD; then
	echo "push-main: origin/main ليس سلفًا لـHEAD — دمج أو rebase أولًا، ولا force" >&2
	exit 1
fi

bash scripts/check-windows-lint.sh origin/main || { echo "push-main: الفحص لم يمر" >&2; exit 1; }

# علامة تعارض في أي موضع من السطر، لا في أوله وحده: ذيلٌ التصق بآخر سطر مرّ
# مرتين لأن الفحص كان مثبتًا على بداية السطر، والملف بقي Markdown صالحًا.
tails=$(grep -rn '>>>>>>> \|<<<<<<< \|^=======$' --include='*.md' --include='*.sh' --include='*.py' --include='*.txt' . 2>/dev/null | grep -v '^./.git/' | grep -v '^./scripts/push-main.sh:' | head -5)
if [ -n "$tails" ]; then
	echo "push-main: علامة تعارض في الشجرة — لا دفع" >&2
	echo "$tails" >&2
	exit 1
fi

if [ "$#" -gt 0 ]; then
	exec git push "$@"
fi
exec git push origin HEAD:main

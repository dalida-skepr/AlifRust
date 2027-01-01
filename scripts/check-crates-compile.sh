#!/bin/bash
# فحص تصريف كرْتات رست: `cargo build --release --offline` لكل كرْت فيه Cargo.toml.
#
# السبب: `check-link-symbols` يمسك رمزًا مطلوبًا وغير معرَّف، لكنه لا يرى خطأ تصريف
# (E0428 تعريف مزدوج، E0425 اسم غير موجود). كوميت فيه خطأ تصريف دخل `main` مرة،
# فبني عليه مسار آخر وسقط عنده — والبناء الكامل كان سيمسكه، لكن الدفع كان قبله.
# هذا الفحص ٧–١٥ ثانية للكرْت، فيصلح كبوابة قبل الدفع لا بعده.
#
# الاستخدام: scripts/check-crates-compile.sh [crate ...]   (بلا وسائط = كل الكرْتات)
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" || exit 2
export PATH="${PATH}:/workspace/toolchain/cargo/bin"
export CARGO_HOME="${CARGO_HOME:-/workspace/toolchain/cargo}"
if [ "$#" -gt 0 ]; then
	crates="$*"
else
	crates=$(find rust-port -maxdepth 2 -name Cargo.toml -printf '%h\n' 2>/dev/null | sort)
fi
# حارس يقول «تمام» بلا رقم بيخبّي إنه صرّف صفرًا. العدد والزمن يُطبعان دائمًا:
# العدد لأن «كل الكرْتات» بلا عدد لا يُراجع، والزمن لأن حارسًا بطيئًا يُلَفّ حواليه
# (‏`--stage=3` و`check-bridge-duplicates` و`check-crates-compile` نفسها).
now_ms() { date +%s%N 2>/dev/null || echo 0; }
fail=0
n=0
t_all0=$(now_ms)
for c in $crates; do
	[ -f "$c/Cargo.toml" ] || { echo "check-crates-compile: لا Cargo.toml في $c" >&2; fail=1; continue; }
	n=$((n+1))
	t0=$(now_ms)
	if ( cd "$c" && cargo build --release --offline >/tmp/crate-$(basename "$c").log 2>&1 ); then
		echo "check-crates-compile: OK $c ($(awk -v a="$t0" -v b="$(now_ms)" 'BEGIN{printf "%.1fs", (b-a)/1000000000}'))"
	else
		echo "check-crates-compile: FAIL $c — آخر ١٢ سطرًا:" >&2
		tail -12 "/tmp/crate-$(basename "$c").log" >&2
		fail=1
	fi
done
if [ "$n" -eq 0 ]; then
	echo "check-crates-compile: صفر كرْتة فُحصت - صفر مقيس ليس نجاحًا" >&2
	exit 2
fi
[ "$fail" -eq 0 ] || { echo "check-crates-compile: فشل تصريف — لا تدفع" >&2; exit 1; }
echo "check-crates-compile: كل الكرْتات تُصرَّف - $n كرْتة في $(awk -v a="$t_all0" -v b="$(now_ms)" 'BEGIN{printf "%.1fs", (b-a)/1000000000}')"

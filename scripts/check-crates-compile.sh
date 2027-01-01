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
fail=0
for c in $crates; do
	[ -f "$c/Cargo.toml" ] || { echo "check-crates-compile: لا Cargo.toml في $c" >&2; fail=1; continue; }
	if ( cd "$c" && cargo build --release --offline >/tmp/crate-$(basename "$c").log 2>&1 ); then
		echo "check-crates-compile: OK $c"
	else
		echo "check-crates-compile: FAIL $c — آخر ١٢ سطرًا:" >&2
		tail -12 "/tmp/crate-$(basename "$c").log" >&2
		fail=1
	fi
done
[ "$fail" -eq 0 ] || { echo "check-crates-compile: فشل تصريف — لا تدفع" >&2; exit 1; }
echo "check-crates-compile: كل الكرْتات تُصرَّف"

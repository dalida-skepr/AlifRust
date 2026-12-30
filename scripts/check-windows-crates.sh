#!/usr/bin/env bash
# فحص رخيص لأخطاء تصريف ويندوز من لينكس: cargo check لهدف MSVC، بلا Windows
# وبلا Wine وبلا ربط.
#
# سبب وجوده: ٣٠ ديسمبر، كرت `objects` لم يُصرَّف على MSVC ولا مرة، فسطران فيه
# (`const … : c_ulong = 1u64 << 63`) عاشا من زمان وهما مكسوران هناك:
# `c_ulong` عرضه ٣٢ على MSVC و٦٤ على LP64، فمرّا على لينكس بالحظ. سقوط تصريفه
# أسقط `alif_all.lib` فسقط `LNK1181` فسقطت أربع خطوات تشخيص كلها برسالة
# «مفيش ثنائي» - والسبب الحقيقي سطران في كرت واحد.
#
# هذا الفحص يمسك صنف «يُصرَّف على لينكس ويسقط على MSVC» في ثوانٍ، قبل أي بناء
# ويندوز كامل وقبل أي قياس. لا يمسك أخطاء الربط ولا ABI - الربط يبقى لويندوز.
#
# الاستعمال: scripts/check-windows-crates.sh [--target TARGET]
# الخروج: 0 كل الكرات تُصرَّف، 1 كرت سقط (ويُسمّى)، 2 الهدف غير مثبّت ولا يمكن
#         تثبيته (وهذا ليس نجاحًا).
set -u
target=x86_64-pc-windows-msvc
while [ $# -gt 0 ]; do
	case "$1" in
		--target) target="${2:-}"; shift 2 ;;
		*) echo "unknown argument: $1" >&2; exit 64 ;;
	esac
done

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root" || exit 2

export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
toolchain="${RUSTUP_TOOLCHAIN:-}"
if ! rustup target list --installed ${toolchain:+--toolchain "$toolchain"} 2>/dev/null | grep -qx "$target"; then
	echo "== installing rust-std for $target"
	if ! rustup target add ${toolchain:+--toolchain "$toolchain"} "$target" >/dev/null 2>&1; then
		echo "INCOMPLETE: تعذّر تثبيت $target - لا يُقرأ هذا على أنه نجاح" >&2
		exit 2
	fi
fi

fail=0; checked=0
for manifest in rust-port/*/Cargo.toml; do
	[ -f "$manifest" ] || continue
	crate=$(basename "$(dirname "$manifest")")
	out=$(cargo check --quiet --target "$target" --manifest-path "$manifest" 2>&1)
	rc=$?
	checked=$((checked+1))
	if [ $rc -ne 0 ]; then
		# السطر الأول من كل خطأ يكفي للتسمية؛ الباقي في الملف الكامل.
		echo "FAIL: $crate لا يُصرَّف لـ$target" >&2
		printf '%s\n' "$out" | grep -E '^(error|  -->)' | head -6 | sed 's/^/  /' >&2
		fail=1
	fi
done

if [ $checked -eq 0 ]; then
	echo "INCOMPLETE: لم أجد كرتًا واحدًا تحت rust-port/" >&2
	exit 2
fi
if [ $fail -ne 0 ]; then exit 1; fi
echo "PASS: كل كرات رست ($checked) تُصرَّف لـ$target من لينكس"

#!/bin/bash
# بناء تتبّع: نفس شيفرة الإصدار (نفس أعلام رست)، لكن بلا تحسين، برموز كاملة،
# ومعه معالج الانهيار في tools/crashtrace و-rdynamic. الناتج linuxBuild/build/alif
# ويطبع سلسلة إطارات C عند SIGSEGV/SIGBUS/SIGFPE/SIGILL/SIGABRT.
#
#   scripts/build-debug.sh          # بناء كامل بعد حذف الكائنات
#   ALIF_CRASH_TRACE=0 ./linuxBuild/build/alif prog.alif   # لإسكات المعالج
#
# لماذا حذف الكائنات: make لا يتتبّع تغيّر CPPFLAGS، فكائنات الإصدار تبقى في
# الشجرة وتُربط في بناء التتبّع (أو العكس) - وهو نفس الفخ المسجَّل في AGENTS.md
# عند تبديل أعلام رست. بعد هذا البناء أعد بناء الإصدار بـ scripts/build-release.sh
# قبل أي قياس.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
cd "$ROOT"

export PATH=/workspace/toolchain/cargo/bin:$PATH
export RUSTUP_HOME=/workspace/toolchain/rustup
export CARGO_HOME=/workspace/toolchain/cargo

bash rust-port/build.sh
find linuxBuild/build/obj -name '*.o' -delete 2>/dev/null || true
rm -f linuxBuild/build/alif linuxBuild/build/freezemodule linuxBuild/build/crashtrace.o
cd linuxBuild
make release USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1 \
             USE_RUST_CLI=1 USE_RUST_USTR=1 USE_RUST_TYPES=1 USE_RUST_MODULES=1 \
             debugbuild=1
echo "بناء التتبّع جاهز: linuxBuild/build/alif"

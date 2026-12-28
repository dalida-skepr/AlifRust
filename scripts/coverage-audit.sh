#!/bin/sh
# تدقيق التغطية: لكل دالة منقولة، عطّلها، ابنِ، شغّل، وسجّل هل سقط شيء.
#
# الاستعمال: scripts/coverage-audit.sh [اسم_الحالة ...]
#   بلا أسماء: كل الحالات في rust-port/coverage/.
#   REPORT=/tmp/x.md لتغيير ملف التقرير (الافتراضي /tmp/coverage-report.md).
#
# الحالات ملفات بايثون صغيرة تُطبّق تعطيلًا واحدًا على نسخة نظيفة من
# rust-port/runtime/src. كل تشغيل يبدأ من نسخة نظيفة وينتهي بها، فترتيب
# الحالات لا يؤثر، والحالة التي لم يعد مرساها موجودًا تفشل بصوت عالٍ.
#
# الحكم على الحالة:
#   BUILD FAILED  -> الكود محروس بالبناء نفسه (أقوى ما يكون)
#   TESTS FAILED  -> الاختبارات تسقط عند تعطيله
#   CHECK FAILED  -> مُقارن التكوين يسقط عند تعطيله
#   NOT COVERED   -> لا شيء يسقط: تُسجَّل صريحة في NOTES.md مع سبب
set -u
cd "$(dirname "$0")/.."
ROOT="$(pwd)"
REPORT="${REPORT:-/tmp/coverage-report.md}"
BACKUP=/tmp/coverage-src-backup

if [ -x "$HOME/.cargo/bin/cargo" ]; then
    export PATH="$HOME/.cargo/bin:$PATH"
fi
if [ -x /workspace/toolchain/cargo/bin/cargo ]; then
    export PATH=/workspace/toolchain/cargo/bin:$PATH
    export RUSTUP_HOME=/workspace/toolchain/rustup
    export CARGO_HOME=/workspace/toolchain/cargo
fi

restore_src() {
    rm -rf rust-port/runtime/src
    cp -r "$BACKUP" rust-port/runtime/src
}

rm -rf "$BACKUP"
cp -r rust-port/runtime/src "$BACKUP"

if [ "$#" -gt 0 ]; then
    cases="$*"
else
    cases=$(ls rust-port/coverage/*.py | sed 's|.*/||; s|\.py$||')
fi

echo "| الحالة | النتيجة |" >> "$REPORT"
echo "|---|---|" >> "$REPORT"

for name in $cases; do
    restore_src
    if ! python3 "rust-port/coverage/$name.py" > /tmp/cov-$name-apply.log 2>&1; then
        echo "| $name | الحالة لا تُطبَّق (مرساها تغيّر) |" >> "$REPORT"
        echo "$name: ANCHOR MISSING"
        continue
    fi

    # ادفع cargo إلى إعادة البناء: بصمة الطوابع الزمنية قد تعدّ الملف حديثًا
    # فيتخطى الترجمة، فتُقاس نسخة قديمة. اللمس يجعل المصدر أحدث من الناتج.
    find rust-port/runtime/src -name '*.rs' -exec touch {} +
    # وأزل البصمة والناتج معًا: cargo قد يكتفي بإعادة الربط فيتغيّر ملف .a
    # بينما الشيفرة القديمة هي التي دخلت، فيمرّ فحص الطابع الزمني كاذبًا.
    rm -rf rust-port/runtime/target/release/.fingerprint/alif-runtime-*
    rm -f rust-port/runtime/target/release/libalif_runtime.a
    # فخّ الطوابع الزمنية: التعديل في نفس الثانية التي كُتب فيها الملف السابق
    # يجعل cargo يعدّ الحزمة حديثة فيتخطى إعادة البناء، فتُقاس نسخة قديمة.
    sleep 1
    # تنظيف كامل للحزمة: كل محاولات إقناع cargo بالطوابع الزمنية فشلت مرة،
    # والتنظيف هو الطريقة الوحيدة التي لا تعتمد على تخمين.
    ( cd rust-port/runtime && cargo clean > /dev/null 2>&1 ) || true
    lib=rust-port/runtime/target/release/libalif_runtime.a
    before=$(stat -c %Y "$lib" 2>/dev/null || echo 0)
    if ! ./rust-port/build.sh > /tmp/cov-$name-crate.log 2>&1; then
        echo "| $name | BUILD FAILED (الحزمة) |" >> "$REPORT"
        echo "$name: BUILD FAILED (crate)"
        continue
    fi
    after=$(stat -c %Y "$lib" 2>/dev/null || echo 0)
    # الدليل القاطع: كل حالة تزرع رمزًا باسمها داخل الحزمة، ووجوده في الملف
    # المبني يعني أن الشيفرة المعطّلة هي التي دخلت. غيابه يعني أن كل نتيجة
    # تالية تقيس نسخة قديمة، فتُعلَن الحالة غير حاسمة بدل أن تُصدَّق.
    if ! nm "$lib" 2>/dev/null | grep -q "SABOTAGE_$name"; then
        echo "| $name | غير حاسم: العلامة ليست في الحزمة (قياس نسخة قديمة) |" >> "$REPORT"
        echo "$name: STALE ARTIFACT"
        continue
    fi

    if ! ( cd linuxBuild && rm -f build/alif && make release USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1 USE_RUST_CLI=1 USE_RUST_USTR=1 USE_RUST_RUNTIME=1 -j4 > /tmp/cov-$name-build.log 2>&1 ); then
        echo "| $name | BUILD FAILED (الرابط/التجميد) |" >> "$REPORT"
        echo "$name: BUILD FAILED (link/freeze)"
        continue
    fi

    tests=$(./scripts/run-tests.sh linuxBuild/build/alif "cov-$name" 2>&1 | tail -1)
    case "$tests" in
        *"passed: 0  failed: 0"*)
            echo "| $name | NOT COVERED (لا اختبار ولا مقارن) |" >> "$REPORT"
            echo "$name: NOT COVERED"
            ;;
        *"failed: 0 "*)  # الاختبارات مرّت كلها، فنجرّب المُقارن
            if ( cd linuxBuild && make USE_RUST_RUNTIME=1 configcheck -j4 > /tmp/cov-$name-cc.log 2>&1 ) \
               && ./linuxBuild/build/config_check > /tmp/cov-$name-check.log 2>&1; then
                echo "| $name | NOT COVERED (لا اختبار ولا مقارن) |" >> "$REPORT"
                echo "$name: NOT COVERED"
            else
                echo "| $name | CHECK FAILED (مُقارن التكوين) |" >> "$REPORT"
                echo "$name: CHECK FAILED"
            fi
            ;;
        *)
            echo "| $name | TESTS FAILED ($tests) |" >> "$REPORT"
            echo "$name: TESTS FAILED"
            ;;
    esac
done

restore_src
./rust-port/build.sh > /tmp/coverage-restore-crate.log 2>&1 || true
( cd linuxBuild && rm -f build/alif && make release USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1 USE_RUST_CLI=1 USE_RUST_USTR=1 USE_RUST_RUNTIME=1 -j4 > /tmp/coverage-restore-build.log 2>&1 ) || true
echo "التقرير: $REPORT"

#!/bin/sh
# مُقارن حقول التكوين بين مسار ++C ومسار رست.
#
# يبني `config_check` في الوضعين، ويشغّله من جذر المستودع ومن مجلد آخر بمسار
# نسبي (لأن مسار البرنامج ونوع القيمة قد يتغيّران مع مجلد العمل)، ثم يقارن
# المخرجات الأربعة. سطر نجاح واحد، وفشل بصوت عالٍ عند أول اختلاف.
set -e
cd "$(dirname "$0")/.."
ROOT="$(pwd)"

if [ -x /workspace/toolchain/cargo/bin/cargo ]; then
    export PATH=/workspace/toolchain/cargo/bin:$PATH
    export RUSTUP_HOME=/workspace/toolchain/rustup
    export CARGO_HOME=/workspace/toolchain/cargo
fi

# الحزمة تُبنى هنا أولًا: تشغيل المُقارن على حزمة قديمة يقارن مسارًا لم يُبنَ
# بعد، وهو نفس فخّ الكائنات القديمة في ثوب آخر.
if [ -x ./rust-port/build.sh ]; then
    if ! ./rust-port/build.sh > /tmp/alif-config-check-crates.log 2>&1; then
        echo "RUST CRATE BUILD FAILED - see /tmp/alif-config-check-crates.log"
        tail -10 /tmp/alif-config-check-crates.log
        exit 1
    fi
fi

run_dir=/tmp/alif-config-check
rm -rf "$run_dir"
mkdir -p "$run_dir/work"

build_one() { # $1 = label, rest = make variables
    label="$1"; shift
    if ! ( cd linuxBuild && make "$@" configcheck -j4 > "$run_dir/build-$label.log" 2>&1 < /dev/null ); then
        echo "BUILD FAILED ($label) - see $run_dir/build-$label.log"
        tail -10 "$run_dir/build-$label.log"
        exit 1
    fi
    cp linuxBuild/build/config_check "$run_dir/$label"
}

run_one() { # $1 = label
    label="$1"
    cp "$run_dir/$label" "$run_dir/work/$label"
    # من جذر المستودع، بمسار مطلق
    "$run_dir/$label" > "$run_dir/$label-root.txt" 2>&1 || {
        echo "FAILED ($label, repo root):"
        cat "$run_dir/$label-root.txt"
        exit 1
    }
    # من مجلد ليس جذر المستودع، وبمسار نسبي
    ( cd "$run_dir/work" && ./"$label" > "$run_dir/$label-rel.txt" 2>&1 ) || {
        echo "FAILED ($label, other directory, relative path):"
        cat "$run_dir/$label-rel.txt"
        exit 1
    }
    if ! cmp -s "$run_dir/$label-root.txt" "$run_dir/$label-rel.txt"; then
        echo "FAILED ($label): the result depends on the working directory"
        echo "  from $ROOT:"; sed 's/^/    /' "$run_dir/$label-root.txt"
        echo "  from $run_dir/work:"; sed 's/^/    /' "$run_dir/$label-rel.txt"
        exit 1
    fi
}

build_one cpp
run_one cpp
build_one rust USE_RUST_MODULES=1 USE_RUST_RUNTIME=1
run_one rust

if ! cmp -s "$run_dir/cpp-root.txt" "$run_dir/rust-root.txt"; then
    echo "FAILED: the two paths disagree"
    echo "  C++:"; sed 's/^/    /' "$run_dir/cpp-root.txt"
    echo "  rust:"; sed 's/^/    /' "$run_dir/rust-root.txt"
    exit 1
fi

# لا يُقبل النجاح من بناء لم تُربط فيه رست فعلًا.
if ! nm "$run_dir/rust" | grep -q ' alifRustStatus_ok$'; then
    echo "FAILED: the rust build has no alifRustStatus_ok - the label lied"
    exit 1
fi

echo "config: OK (both paths, repo root and another directory, relative path)"
cat "$run_dir/cpp-root.txt"

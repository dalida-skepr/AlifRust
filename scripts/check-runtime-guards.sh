#!/bin/sh
# كل ملف فيه تعريف محاط بـ`#ifndef ALIF_RUST_RUNTIME` يجب أن يُعاد بناؤه قسرًا،
# وإلا بقي كائن قديم يمرّر المسار الآخر بصمت. القائمة في Makefile.in مشتقّة من
# المصادر، وهذا السكربت يتحقق أن الاشتقاق يغطي كل المصادر لا مجلدًا واحدًا.
set -u
cd "$(dirname "$0")/.."

missing=0
for src in $(grep -rl 'ifndef ALIF_RUST_RUNTIME' source --include=*.cpp 2>/dev/null); do
    obj="build/obj/${src#source/}"
    obj="${obj%.cpp}.o"
    if ! grep -q "$obj" linuxBuild/Makefile.in; then
        # ليس مطلوبًا أن يُذكر بالاسم: الاشتقاق يغطيه إن كان الـgrep في Makefile
        # يرى نفس الملف. نتحقق من ذلك عمليًا أدناه.
        :
    fi
done

derived=$(cd linuxBuild && make -p release USE_RUST_RUNTIME=1 2>/dev/null | grep '^RUNTIME_GUARDED_OBJS' | head -1 | sed 's/^[^:]*:= //')
[ -n "$derived" ] || { echo "GUARD CHECK: RUNTIME_GUARDED_OBJS غير معرّفة"; exit 1; }

for src in $(grep -rl 'ifndef ALIF_RUST_RUNTIME' source --include=*.cpp 2>/dev/null); do
    obj="build/obj/${src#source/}"
    obj="${obj%.cpp}.o"
    case " $derived " in
        *" $obj "*) ;;
        *) echo "GUARD CHECK: $src فيه تعريف محاط وكائنه $obj ليس في إعادة البناء القسرية"; missing=$((missing+1)) ;;
    esac
done

if [ "$missing" -ne 0 ]; then
    echo "GUARD CHECK FAILED ($missing ملفًا)"
    exit 1
fi
echo "guard check: OK ($(echo "$derived" | wc -w) كائنًا)"

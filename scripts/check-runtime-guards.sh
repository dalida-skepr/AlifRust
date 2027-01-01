#!/bin/sh
# كل ملف فيه تعريف محاط بـ`#ifndef ALIF_RUST_RUNTIME` يجب أن يُعاد بناؤه قسرًا،
# وإلا بقي كائن قديم يمرّر المسار الآخر بصمت. القائمة في Makefile.in مشتقّة من
# المصادر، وهذا السكربت يتحقق أن الاشتقاق يغطي كل المصادر لا مجلدًا واحدًا.
set -u
cd "$(dirname "$0")/.."

# كاتج البناء بيتغيّر تحت إيد الحارس: `nm` على كائن نصف مكتوب بيرجّع صفرًا لرمز
# معرَّف في المصدر، فيُقرأ «مفيش دليل» كأنه حكم. يُرفض القياس وقت بناء شغّال (2 = لم يُقس).
sh "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)/build-in-progress.sh" || exit 2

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

# `make -p <هدف>` **بينفّذ الهدف** ثم يطبع قاعدة البيانات: الحارس اللي بيقرأ القائمة كان
# بيبني `release` كاملًا قبل ما يقرأها، فزمنه يعتمد على حالة البناء - وده ظرف ثابت في
# حارس. `-n` بيسيب الطباعة ويوقف التنفيذ، والقيمة لا تتغيّر لأن الاشتقاق في وقت قراءة
# الميك فايل ($(shell ...)) لا في التنفيذ.
# مقيس على شجرة بلا بناء: `make -p release` عدّى ٦٠ ثانية بلا نتيجة، و`make -p -n release`
# طبع RUNTIME_GUARDED_OBJS في ٣٤٣ مللي ثانية.
derived=$(cd linuxBuild && make -p -n release USE_RUST_RUNTIME=1 < /dev/null 2>/dev/null | grep '^RUNTIME_GUARDED_OBJS' | head -1 | sed 's/^[^:]*:= //')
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

# القائمة تقول ما يُعاد بناؤه؛ هذا الفحص يقرأ **أمر الترجمة الفعلي** لكل مصدر
# محاط في كل هدف (freeze و alif) ويفشل إن غاب التعريف عن الأمر. الاعتماد على
# القائمة وحدها لم يمنع الخطأ لأن القائمة تصف النية لا ما ينفّذه البناء.
for tgt in freeze_release alif_release; do
    plan=$(cd linuxBuild && make -n -B "$tgt" USE_RUST_RUNTIME=1 2>&1)
    if [ -z "$plan" ]; then
        echo "GUARD CHECK: لا مخرجات من make -n -B $tgt"; exit 1
    fi
    for src in $(grep -rl 'ifndef ALIF_RUST_RUNTIME' source --include=*.cpp 2>/dev/null); do
        obj="build/obj/${src#source/}"
        obj="${obj%.cpp}.o"
        line=$(printf '%s\n' "$plan" | grep -F -- "-c ../$src" | grep -F -- "-o $obj" | head -1)
        if [ -z "$line" ]; then
            echo "GUARD CHECK FAILED ($tgt): لا أمر ترجمة لـ$src"; missing=$((missing+1)); continue
        fi
        case "$line" in
            *-DALIF_RUST_RUNTIME*) ;;
            *) echo "GUARD CHECK FAILED ($tgt): أمر ترجمة $src بلا -DALIF_RUST_RUNTIME"; missing=$((missing+1)) ;;
        esac
    done
done

if [ "$missing" -ne 0 ]; then
    echo "GUARD CHECK FAILED ($missing موضعًا)"
    exit 1
fi
echo "guard check: OK ($(echo "$derived" | wc -w) كائنًا، أمر الترجمة مُتحقَّق في freeze و alif)"

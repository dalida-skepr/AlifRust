#!/bin/sh
# فحص ساكن: كل نوع `AlifTypeObject _alif…Type_` معرّف في المصدر لازم يكون
# **مسجّل** (مذكور بـ`&` خارج سطر تعريفه) عشان `alifType_ready` يشتغل عليه.
# السبب: نوع معرّف وغير مسجّل يفضل `tp_dealloc = NULL`، و`alif_dealloc` بينده
# من غير فحص NULL ⇒ سيغفولت عند أول ما عدّاده يوصل صفر، يعني بعد ساعة تشغيل
# مش عند أول سطر. العيب ده مش بيبان في بوابة، الحارس ده هو اللي بيمنعه.
# الاستخدام: scripts/check-type-registry.sh [جذر الشجرة]
# الخروج: 0 كل الأنواع مسجّلة · 1 فيه نوع معرّف وغير مسجّل.
set -u
root="${1:-.}"
cd "$root" || exit 2
defs=$(grep -rhoE '^AlifTypeObject (_alif[A-Za-z0-9_]*Type_) = \{' source/ 2>/dev/null \
	| awk '{print $2}' | sort -u)
[ -n "$defs" ] || { echo "check-type-registry: unmeasured (مفيش تعريفات أنواع — المسار غلط؟)" >&2; exit 2; }
# القايمة المعروفة جزء من الحارس: من غيرها ما نقدرش نميّز «دَين مكتوب» من
# «نوع جديد»، فالنتيجة غير مقيسة مش فاشلة — حارس بيفشل لأن مرجعه غايب بيعلّم
# الناس إزاي يعطّلوه.
[ -f scripts/type-registry-baseline.txt ] || { echo "check-type-registry: unmeasured (scripts/type-registry-baseline.txt غايبة)" >&2; exit 2; }
total=0
bad=0
known=0
for d in $defs; do
	total=$((total + 1))
	# التسجيل = ذكر النوع بـ`&` في لستة الأنواع الساكنة في AlifObject.cpp،
	# مش أي استخدام للنوع في مكان تاني (استخدام مش تسجيل).
	refs=$(grep -n "&${d}\b" source/AlifCore/Objects/AlifObject.cpp 2>/dev/null \
		| grep -vE "^[0-9]+:[[:space:]]*//" \
		| grep -vE "^[0-9]+:[[:space:]]*/\*" \
		| wc -l)
	if [ "$refs" -eq 0 ]; then
		# القايمة المعروفة: أنواع متعلّقة في اللستة في المرجع نفسه (مش مبنية
		# أو مش مستخدمة). أي نوع **برّا** القايمة دي بيفشّل البوابة، عشان
		# الفئة دي ما ترجعش. لو نوع في القايمة اتسجّل، احذف سطره منها.
		if grep -qxF "$d" scripts/type-registry-baseline.txt 2>/dev/null; then
			known=$((known + 1))
		else
			echo "UNREGISTERED-TYPE  $d  (tp_dealloc would stay NULL)" >&2
			bad=$((bad + 1))
		fi
	fi
done
if [ "$bad" -ne 0 ]; then
	echo "check-type-registry: $bad من $total نوع معرّف وغير مسجّل" >&2
	exit 1
fi
echo "type-registry: $total نوع · مسجّل $((total - known - bad)) · قايمة $known · جديد $bad"
exit 0

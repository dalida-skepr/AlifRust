// عدّاد التوزيع: سلوك لا يراه أي برنامج في اللغة.
//
// alifMem_objAlloc يزيد objNums وalifMem_objFree ينقصه، أما dataAlloc وdataFree فلا يمسّانه.
// لا دالة مدمجة تُظهر العدّاد ولا مخرج يتغيّر، فالبوابة صامتة عنه وهذا المُنادي هو ما يراه.
// الوصفة وموضع الهدف في benchmarks/eval/alifmemory-mirror.md (هدف alloccheck في Makefile.in،
// وهو ملف حارة البناء).
#include "alif.h"

#include "AlifCore_Memory.h"
#include "AlifMemory.h"

#include <cstdio>

int main() {
	if (alif_mainMemoryInit() < 0) {
		printf("ALLOC: FAILED - memory init\n");
		return 1;
	}

	AlifSizeT before = (AlifSizeT)_alifMem_.objNums;

	void* p = alifMem_objAlloc(64);
	AlifSizeT objUp = (AlifSizeT)_alifMem_.objNums - before;

	alifMem_objFree(p);
	AlifSizeT objDown = (AlifSizeT)_alifMem_.objNums - before;

	void* q = alifMem_dataAlloc(64);
	AlifSizeT dataUp = (AlifSizeT)_alifMem_.objNums - before;

	alifMem_dataFree(q);
	AlifSizeT dataDown = (AlifSizeT)_alifMem_.objNums - before;

	printf("ALLOC: objAlloc %+lld objFree %+lld dataAlloc %+lld dataFree %+lld\n",
		(long long)objUp, (long long)objDown, (long long)dataUp, (long long)dataDown);

	if (objUp == 1 and objDown == 0 and dataUp == 0 and dataDown == 0) {
		printf("ALLOC: OK\n");
		return 0;
	}
	printf("ALLOC: FAILED - the counter split is not the reference's\n");
	return 1;
}

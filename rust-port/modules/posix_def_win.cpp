// تعريف وحدة نظام_التشغيل: الجزء الذي يحتاج Win32 وحده.
//
// كل اسم هنا له نظير في posix_def_posix.cpp، والنظير مأخوذ من فروع _WINDOWS في
// source/Modules/PosixModule.cpp (49 فرعًا) لا من اختراع: ويندوز يفعل ما يفعله
// ثنائي ويندوز اليوم، بعيوبه، حتى تبقى المقارنة ممكنة.
//
// لم يُكتب بعد. وهذا الملف يُصرَّف فارغًا خارج ويندوز، والفحص
// (scripts/check-posix-entrypoints.py) هو الذي سيقول أي اسم بقي ناقصًا عند أول
// بناء ويندوز.

#if defined(_WINDOWS)

#include "alif.h"

extern "C" {

/* الأسماء المطلوبة هنا، من posix_def_posix.cpp:
   alifRustC_sysconfCpuCount، alifRustC_getcwd، alifRustC_freeCwd،
   alifRustC_mkdir، alifRustC_statCall، alifRustC_opendir، alifRustC_readdir،
   alifRustC_closedir، alifRustC_defaultDirFd، alifRustC_dirFdConverter،
   alifRustC_pathToNarrow، alifRustC_posixModuleAddConstants. */

}

#endif /* _WINDOWS */

# PORTED.md - which family is actually ported, and how that was measured

**A family is ported only if its C++ object is filtered out of the link, and the filter list is the only place that fact lives.**

"Not contributing" and "replaced" are different things. The census counted C++ objects still contributing to the binary; that is the right way to size the work, but it cannot tell you a port is live. On 2026-12-30 the posix module showed why: `alifRustPosix_stat` existed, was registered in the Rust module table, and never ran, because `PosixModule.o` was still linked and `-Wl,--allow-multiple-definition` gives the name to the first definition in link order. The Rust twin sat dead inside the same binary that shipped the C++ body.

## Method

1. The link recipe takes every object under `build/obj` and subtracts eight variables: `RUSTLEX_FILTER`, `RUSTC_FILTER`, `RUSTE_FILTER`, `TYPES_FILTER`, `USTR_FILTER`, `OBJECTS_FILTER`, `MODULES_FILTER`, `DTOA_FILTER` (plus `Alif/alif.o` and `Frozen.o`). So the linked set is computable, not guessable.
2. Apply them to the shipped profile: `scripts/build-release.sh` passes `USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1 USE_RUST_CLI=1 USE_RUST_USTR=1 USE_RUST_TYPES=1 USE_RUST_MODULES=1`; the Makefile defaults add `USE_RUST_OBJECTS ?= 1` and `USE_RUST_RUNTIME ?= 1`, and leave `USE_RUST_DICT ?= 0`.
3. Measure ownership instead of trusting the filters: `nm --defined-only -g` over the surviving C++ objects and over every Rust bridge object and static library, then intersect.

Result on head `f61c8238`: 136 objects in `build/obj`, 121 survive the filters, and **zero symbols are defined by both a linked C++ object and any Rust object or library**. No family is left where link order decides between a C++ body and a Rust body.

## The table

| family | C++ object | in the link? | serves | implements or drives? | how it is known |
|---|---|---|---|---|---|
| lexer | `AlifLexer.o` | filtered (`RUSTLEX_FILTER`) | Rust | filter + zero symbol overlap | implements (0 calls back into C++) |
| parser | `AlifParser.o`, `AlifParserEngine.o`, `ParserEngineAPI.o` | **still linked** | Rust rules, C++ engine drives them | zero overlap: the Rust parser library defines no symbol these objects also define, so this is delegation, not a collision | implements (0 calls back) |
| compiler | `AlifCompile.o` | filtered (`RUSTC_FILTER`) | Rust | filter | **drives C++** (1,370 lines, 384 calls to 140 distinct C++ helpers) |
| eval | `AlifEval.o` | filtered (`RUSTE_FILTER`) | Rust | filter, and the Makefile refuses to build without the Rust loop | mixed (4,891 lines, 455 calls) |
| types | `TypeObject.o` | filtered (`TYPES_FILTER`) | Rust | filter | implements (537 lines, 0 calls) |
| ustr | `UStrObject.o` | filtered (`USTR_FILTER`) | Rust | filter | mixed (4,388 lines, 289 calls) |
| objects/slice | `SliceObject.o` | filtered (`OBJECTS_FILTER`) | Rust | filter | mixed (2,353 lines, 479 calls) |
| modules | `MathModule`, `_CodecsModule`, `_RandomModule`, `TimeModule`, `SignalModule`, `PosixModule` | filtered (`MODULES_FILTER`; posix added 2026-12-30) | Rust | filter | mostly drives C++ (2,813 lines, 808 calls) |
| dtoa | `dtoa/DoubleToASCII.o` | filtered (`DTOA_FILTER`) | Rust | filter | implements (2,288 lines, 0 calls) |
| dict | `DictObject.o` | **not filtered, and its switch is inert** | C++ | `USE_RUST_DICT ?= 0`, but flipping it changes nothing: `ALIF_RUST_DICT` is defined in the Makefile and read by no translation unit, and a rebuild with it on is byte-identical | - |
| runtime | no C++ object filtered | linked, `_alifRuntime_` stays C++ | Rust init behind four bridge names | zero overlap | mixed (5,496 lines, 639 calls) |
| cli | `Alif/alif.o` | filtered | Rust | filter | drives C++ (593 lines, 136 calls) |

## Two corrections this produced

- **Dict is not behind a flag; it is behind a flag wired to nothing.** `USE_RUST_DICT=1` defines `ALIF_RUST_DICT` and adds `libalif_objects.a`, but no translation unit tests that macro - the only dict macro in the source is `ALIF_RUST_DICT_ALONGSIDE`, a comparison harness. A rebuild with the flag on is byte-identical to one with it off, so the switch cannot be flipped into a milestone. Turning dict on means filtering `DictObject.o` out of the link and giving the Rust bodies the real names, after checking which entry points the crate actually covers.
- **The parser is the one family where a C++ object stays in the link beside a Rust port.** That is safe today because the symbol sets are disjoint, but it is also the family where the posix failure mode could appear next: nothing today stops a future Rust parser symbol from colliding with a symbol a linked C++ parser object defines.

## What would prevent a repeat of posix

Two routes, and the reasoning matters more than the choice:

- **Filter the C++ parser objects** once the Rust parser no longer needs them to drive it. This is the same move that fixed posix, and it makes the fact visible in the filter list, which is where the answer already lives. It is the honest end state, but it cannot be done while the C++ engine is still the driver.
- **A symbol check at link time**: after linking, assert that no symbol is defined by both a Rust object and a linked C++ object. This catches the case early and cheaply, and it would have caught posix the day the Rust stat landed. It is a guard, not a fix: it tells you a port is contested without telling you which body should win.

Do both, in that order of intent: the check is what keeps the tree honest while the parser is still shared, and the filter is what retires the C++ object when the port no longer needs it. The check belongs in the build, not in a script someone remembers to run.

## Implements or drives

A filtered C++ object says the Rust side owns the names. It does not say the Rust side owns the behaviour. Two measurements exist and they are not interchangeable:

- **this table** counts call sites from each crate's sources into C++ helpers (`alifRustC_*`), which measures how much a crate leans on its bridges;
- **the authoritative one for "is this family a shell"** counts distinct undefined symbols each crate resolves against `build/obj`, which measures how many core C++ functions it actually reaches. That count is far smaller (compiler: 4 symbols there, 384 call sites here).

Both agree on the conclusion - compiler and cli are shells - but quote the number with its method, or a reader will take the two as contradicting. The build lane owns the consolidated document on main; this file is the branch copy and should be deleted at the next merge rather than left to drift.

Call sites, on this tree:

| crate | lines | calls into C++ | reading |
|---|---|---|---|
| parser | 17,273 | 0 | implements |
| runtime | 5,496 | 639 | mixed |
| eval | 4,891 | 455 | mixed |
| ustr | 4,388 | 289 | mixed |
| modules | 2,813 | 808 | mostly drives C++ |
| objects | 2,353 | 479 | mixed |
| dtoa | 2,288 | 0 | implements |
| compiler | 1,370 | 384 (140 distinct) | **drives C++**: symtable, codegen, AST, CFG, assembly |
| lexer | 694 | 0 | implements |
| cli | 593 | 136 | drives C++ |
| types | 537 | 0 | implements |

The compiler is the clear shell: a filtered object over a C++ engine, so "compiler ported" means the driver is Rust, not the compilation. Lexer, dtoa, types and parser implement their behaviour outright. The rest are mixed, and a mixed crate is not a shell, but the number says how much of its work is still C++.

## ويندوز: ما صار رست هناك، وما بقي ++C بالتفويض (2026-12-30)

لينكس يربط كل عائلات رست. ويندوز لم يكن يربط حزمة الموديولات إطلاقًا حتى 2026-12-30، فكان يبني الوحدات من كائنات ++C. الآن يربطها، ووحدة `نظام_التشغيل` صارت رست هناك أيضًا.

| الوحدة | من يخدمها على ويندوز | لماذا |
|---|---|---|
| `نظام_التشغيل` (posix) | رست، مربوطة | جسور `posix_def_win.cpp` كُتبت فوق Win32: `statCall` يفوض إلى `_alifFStat_noraise` عبر مقبض من `CreateFileW`، و`opendir`/`readdir`/`closedir` فوق `FindFirstFileW`، و`mkdir` فوق `CreateDirectoryW` مع SDDL |
| `واجهة_نظام_ويندوز` (nt) | ++C: `PosixModule.cpp` | يعرّف على ويندوز `alifInit_nt` لا `alifInit_posix`، فيخدم وحدة NT ويعرّف `_alifOS_getFullPathName` التي تناديها `FileUtils.cpp` - تفويض لا تصادم |
| الإشارة | ++C: `SignalModule.cpp` | يعرّف `_alifOS_sigintEvent` التي تناديها `ParkingLot.cpp` و`AlifReadline.cpp`، ويعرّف `alifInit_signal` - فأُخرجت `signal_def.cpp` من جسور ويندوز |
| الوقت | ++C: `TimeModule.cpp` | `time_def.cpp` مستبعد: سبعة تراكيب POSIX (`clock_nanosleep`، `CLOCK_MONOTONIC`، `TIMER_ABSTIME`، `timegm`، `tm_zone`، `tm_gmtoff`، `_alifTime_asTimeSpec`). بنية ويندوز المرجعية موجودة في `TimeModule.cpp` (مؤقت قابل للانتظار) وتُنقل لاحقًا |

**غير مثبت سلوكيًا**: `statCall` و`pathToNarrow` لم يمرّ بهما أي برنامج على ويندوز بعد. البناء يقول إنهما يُصرَّفان ويُربطان، لا أكثر. أول برنامج على قائمة النجاح يلمس `حالة` أو مسارًا هو الإثبات.

### عيوب الـharness على ويندوز، لا في النقل

ثلاثة عيوب متتالية كانت تُخفي بعضها، وكلها في harness ويندوز لأنه لم يكن يفعل ما تفعله بوابة لينكس:

1. **`<repo>` و`<addr>`**: الملفات المتوقعة تحمل `<repo>`، ومسار ويندوز الحقيقي لا يطابقه. تطبيع `scripts/run-tests.sh:86` لم يكن مطبقًا (أُصلح في `5d5f90bc`).
2. **ترتيب stdout/stderr**: لينكس يدمج على مستوى نظام التشغيل (`> "$outFile" 2>&1`، `run-tests.sh:152`)؛ PowerShell يعيد ترتيب سجلات stderr. صار الدمج بـ`cmd /c` (أُصلح في `7ee1a37a`).
3. **فاصل المسار**: بعد `<repo>` بقي `\` مقابل `/` (أُصلح في `5d751e62`، على الطرفين معًا).

الدرس: **حين تختلف منصتان على اختبار، السؤال الأول أيّهما كان ينسخ الآخر.** الثلاثة معًا كانت تكفي لتقرير أن النقل متأخر ٩٩ برنامجًا، والحقيقة أن الـharness كان يقارن مسارات.

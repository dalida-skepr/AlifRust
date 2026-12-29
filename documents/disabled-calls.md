# Two classes of disabled code in the C++ reference

This is the single list. Two defects live here, and they are different defects with different fixes:

- **Class A - a commented-out CALL that removes a behaviour.** The callee does not exist anywhere in
  the tree, so the surface it served is gone. 148 commented-out statements, 116 distinct missing
  callees, 36 files; sixteen of them are reachable today. Enumerated below.
- **Class B - a commented-out ERROR MESSAGE that turns a value error into a bare SystemError.** The
  code still runs; the raise that should have produced خطأ_قيمة was commented out, so the call site
  returns with no error set and the user sees خطأ_نظام "قام بالإرجاع بدون ضبط خطأ". 547 commented-out
  error raises in live code across 67 files, measured 2026-12-29 by scanning every `alifErr_*` /
  `ALIFERR*` line that is commented out, excluding the generated AST and parser layer
  (AlifAST.cpp, AlifParser.cpp and the obj2ast_*/ast2obj_* bodies, dropped wholesale as its own
  finding) and excluding anything inside a region the Rust build disables
  (`#ifndef ALIF_RUST_RUNTIME`, `#if 0`), because those are the deleted C++ halves of a switched
  path, not defects. The instances measured from the language so far are listed under Class B.

**The family clusters by area, it is not a language-wide property.** The module path keeps its error
handling: a missing module raises خطأ_مكتبة_غير_موجودة naming the module (objmod05_surface). The
format-spec and file-mode paths raise bare SystemErrors, and the whole float arithmetic path segfaults
(objnum13-18). So 547 is not "the language is uniformly broken" - it is a handful of files where the
raise was commented out and never replaced, and a reader looking for the cause should start there.

Two things about that number, said plainly so nobody quotes it wrongly.

**547 is an upper bound, not a count of defects.** A Class B site is a defect only if its call site can
return to the user without an error set. Many of the 547 sit in functions that cannot be reached from
the language, or that set an error another way before returning, and those are harmless. The number is
how many commented-out raises exist under the stated rule; how many are defects is what the measurement
table below accumulates, one program at a time.

**The number is enumeration, the table is measurement.** The count is produced by the scan rule and
does not move when a lane measures another instance - the row goes in the table and the number stays.
That way the two can never disagree about what they mean.

Method: every `.cpp` under `source/` was scanned for a commented-out line that is a complete
statement calling a function that does not exist anywhere in `source/**` in live code - not in a
definition, a declaration, a table or a macro. The callee being absent is the point: a call that is
commented out while its target still exists elsewhere is usually dead code, but a call commented out
to a function that is not in the tree at all is a surface that was removed or never brought over, and
nothing in the tree can exercise it.

Excluded as noise: error-raising helpers (`alifErr_*`, `ALIFERR*`), refcount macros, assert/printf,
libc (`memcpy`, `memset`, `strlen`), the generated AST-object layer (`obj2ast_*`, `ast2obj_*`,
`_PyAST_*`) which was dropped wholesale and is a separate finding, and anything under six characters.

Result: 148 commented-out statements, 116 distinct missing callees, across 36 files.

A missing callee does not mean the feature is absent. It means that path is absent, and something
else may be doing the work. Two lanes have already been misled by reading a feature off this list:
`اقرا_سطر` works on a text handle and returns the line with its newline
(tests/conformance/objio14_readline_then_count), and `موضع` and `ابحث` are both خطأ_صفة on a text
handle and do not move the position (objio17_no_seek) - so the readline callee below is not a
readline blocker, and the seek callee below is not contradicted by a working seek. Read every row
here as "this code path is gone", then measure whether the surface survived by another route.

## Class B: commented-out error messages, and the instances measured from the language

547 commented-out error raises sit in live code. Six have been reached from the language and pinned;
each one turns a value error into a bare خطأ_نظام with no text:

| instance | site | what the user gets | program |
|---|---|---|---|
| comma together with underscore in a format spec | FormatterUStr.cpp:149 | خطأ_نظام, no message | objfmt07_spec_errors |
| comma with the `n` code | FormatterUStr.cpp:230 | same | objfmt07_spec_errors |
| comma with the `s` code | FormatterUStr.cpp:230 | same | objfmt07_spec_errors |
| a type position holding more than one character (`{45:ff}`, `{45:هه}`, `{45:.2ff}`, `{45:سx}`) | the format-spec dispatch | same | objfmt12_multichar_spec_type |
| `هـ` (exponent) on an integer | the format-spec dispatch | same | objfmt11_arabic_spec_letters |
| a file mode with no action letter (`"ث"`, `"+"`, `""`) | FileIO.cpp:276 | same | objio21_mode_grammar |

### Two more instances of the family, both in text the user reads

- **A heap address.** `نص()` of a builtin, and the repr of a تعداد object, print a process pointer
  (`<كائن دالة_او_صفة_مضمنة في 0x...>`). No malformed input is needed - a call to نص on a function is
  enough. Measured in objbuiltin01_surface, where the address had to be kept out of the expectation.
- **An internal C type name.** `صحيح("١٢٣")` raises خطأ_قيمة whose text is "قيمة غير صحيحة لـ
  AlifIntT() للأساس 10" - the C type and the internal word for the base, in a message a user sees.
  This is the member of the family met in the most ordinary situation: someone typing a number.
  objnum20_int_boundaries.

### One finding, six pins: the whole float arithmetic path has no error handling

This is not six oversights, it is one missing guard, and the count is the point:

| operation | integer path | float path |
|---|---|---|
| true division by zero | خطأ_حسابي "القسمة على صفر" | segfault (objnum13_float_div_zero) |
| modulo by zero | خطأ_حسابي "القسمة على صفر" | segfault (objnum14_float_mod_zero) |
| floor division by zero | خطأ_حسابي "القسمة على صفر" | segfault (objnum15_float_floordiv_zero) |
| pow with a negative exponent | - | segfault (objnum16_float_pow_negative) |
| pow overflow | - | segfault (objnum17_float_pow_overflow) |

The integer control is objnum18_int_zero_division and it raises on all three forms. Every float error
path segfaults, including the ERANGE overflow branch of pow, which is not a division at all. One
missing error call in the float arithmetic file explains all six, and the honest reading is that the
guard was never copied to the float path rather than removed from it.

### The shortlist rows measured so far

Six of the twenty have been probed from the language (objerr01_classb_shortlist). Four raise
properly and are not defects: عشري("abc") and عشري("1.2.3") raise خطأ_قيمة with a message, طول() and
طول(1, 2) raise خطأ_نوع naming the count, and a missing dict key raises خطأ_مفتاح. One is a defect:
افتح(5, "ق") raises خطأ_نظام with no message at all. One is not this class at all: د | {...} raises
خطأ_نوع "عملية غير مدعومة" because dict merge does not exist, so there is no missing message there.

That is the upper bound working as intended - four of six "likely reachable" sites raise correctly,
which is what an upper bound is supposed to look like.

### Where the shortlist stands after measurement

Ten of the twenty rows have been probed. The result is worth stating plainly, because it is what the
upper bound predicted:

- **One defect:** `افتح(5, "ق")` raises خطأ_نظام with no message.
- **Four are fine:** float-from-string (both forms), the argument-count errors, and a missing dict key
  all raise the right class with a message.
- **Five are behind APIs that do not exist:** نظام_التشغيل has no حجم or موجود, a dict has no فرقع or
  ازل, and dict merge is not supported at all, so the sites behind them cannot be reached from the
  language (objerr02_shortlist_unreachable).
- **One turned up a crash instead:** calling اكتب on a text read handle segfaults in both builds
  (objio29_attr_write_on_reader, a known crash). Attribute access alone is harmless; the call is what
  crashes, and the binary read handle answers خطأ_صفة for the same name.

The remaining rows are the file read and write failure paths, which reach the user only through the
errno tuple already recorded under `posix_error` (objio19_bad_path) - the same finding, not new ones.
So the shortlist is measured as far as this language can take it: 547 enumerated, 10 probed, 1 defect,
1 crash, 5 unreachable, and the rest belonging to other findings.

The multi-character case is the general one, and it is the one that matters in practice: any typo in a
format spec that leaves two characters in the type position lands there, in either alphabet, with or
without precision, on an integer or a float. The single-character control in the same program shows
`{45:ف}`, `{45:س}` and `{45:.2ف}` all formatting normally, so the trigger is the length of the type
position and nothing else.

### The twenty most likely to be reachable from user code

A ranked shortlist, so 547 reads as a distribution rather than a wall. The rank is a judgement from the
enclosing function and the path, not a measurement; the right column says why it is on the list.

| # | site | function | why it is likely reachable |
|---|---|---|---|
| 1 | FloatObject.cpp:405 | float_div | true division by zero on floats is a line any user writes, and the ZeroDivisionError message is gone |
| 2 | FloatObject.cpp:419 | float_rem | modulo by zero, same path |
| 3 | FloatObject.cpp:478 | float_floorDiv | floor division by zero, same path |
| 4 | FloatObject.cpp:465 | float_divmod | divmod by zero, same path |
| 5 | FloatObject.cpp:530 | float_pow | 0.0 to a negative power |
| 6 | FloatObject.cpp:557 | float_pow | overflow in pow, the ERANGE branch |
| 7 | FloatObject.cpp:115 | alifFloat_fromString | float() of a non-string argument |
| 8 | FloatObject.cpp:55 | float_fromStringInner | float("1.2.3"), a malformed literal a user types |
| 9 | FloatObject.cpp:164 | alifFloat_asDouble | a non-number where a float is required |
| 10 | GetArgs.cpp:1685 | vGetArgsKeywordsFast_impl | a builtin called with a required argument missing |
| 11 | GetArgs.cpp:1598 | vGetArgsKeywordsFast_impl | too many arguments to a builtin |
| 12 | GetArgs.cpp:1610 | vGetArgsKeywordsFast_impl | an argument of the wrong type |
| 13 | GetArgs.cpp:647 | convert_simple | an embedded null byte in a string argument |
| 14 | FileUtils.cpp:946 | _alif_fOpenObj | افتح() with something that is not a path |
| 15 | FileUtils.cpp:1038 | _alif_read | a read that fails at the descriptor level |
| 16 | FileUtils.cpp:1126 | _alif_writeImpl | a write that fails - the binary-write path already goes quiet here |
| 17 | FileUtils.cpp:684 | _alif_fStat | stat on a file that does not exist |
| 18 | DictObject.cpp:1606 | delItem_knownHashLockHeld | deleting a key that is not there |
| 19 | DictObject.cpp:1793 | _alifDict_pop | popping from an empty dict |
| 20 | DictObject.cpp:2084 | dict_dictMerge | merging dicts with a key in both |

Rows 1-6 are the strongest: the zero-division branch is reached by the corpus today through the float
crash, so the missing message sits on a path already known to run.

The eval lane keeps a commented-out-errors record of its own; when it lands, this section is its
target and the other documents point here instead of keeping their own counts.

Reachability is a judgement from the code, not a measurement: the parent asked for the list before
any program is written for it. Where a surface has already been measured by another lane, that is said.

## Cross-references: records that live elsewhere

- **The uppercase format-spec path.** `//case 'X':` is commented out in the C++ format-spec dispatch
  itself (`source/AlifCore/Objects/FormatterUStr.cpp:223` and `:1357`; the live `case 'X':` at `:811`
  is the one the port took), which is why the uppercase path is unreachable from the language - the
  Arabic letters all map to lowercase and the float map has no uppercase either. Found by the
  formatter lane; its record is in `documents/port-gaps.md` under the Latin-format-names section.
  Not copied here: one record, one pointer. Measured from the language side by
  `tests/conformance/objfmt11_arabic_spec_letters`, where the lowercase Arabic letters all work.

## The ones that matter: reachable today

| call | site | enclosing function | surface it disables | reachability |
|---|---|---|---|---|
| `_bufferedReader_readGeneric` | source/Modules/_io/BufferedIO.cpp:434 | ? | binary read(N) on a buffered stream returns عدم with no error | MEASURED, REACHABLE: a binary handle opens with mode "قث" and every اقرا(N) on a file that the text path reads as "abcde" returns عدم with no error, the first read included; اقرا_سطر on it raises خطأ_نظام_تشغيل. Pinned as tests/conformance/objio18_binary_handle |
| `_buffered_rawSeek` | source/Modules/_io/BufferedIO.cpp:385 | ? | seeking a buffered stream | REACHABLE - seek() on a buffered handle |
| `alifBytes_join` | source/Modules/_io/BufferedIO.cpp:644 | ? | joining a sequence of bytes inside BufferedIO | NOT a readline blocker: `اقرا_سطر` works on a text handle and returns the line with its newline (tests/conformance/objio14_readline_then_count). Whatever this dead callee fed, readline has another path today |
| `ioBase_unsupported` | source/Modules/_io/IOBase.cpp:139 | _io_IOBase_closeImpl | the "unsupported operation" error for IOBase methods | MEASURED, NOT REACHABLE: the methods it would guard are absent from the handle type, so a call is خطأ_صفة before an unsupported-operation error can be raised. Eleven names probed on a text handle and on a binary handle - اقرا_كل, اقرا_سطور, اكتب_سطور, فلاش, موضع, ابحث, ابحث_نسبي, موضع_نسبي, اقرا_الى, قراءة_عشوائية, قابل_للبحث - all خطأ_صفة. Pinned as tests/conformance/objio22_absent_methods |
| `iobase_unsupported` | source/Modules/_io/IOBase.cpp:167 | _io_IOBase_closeImpl | same, second spelling | MEASURED, NOT REACHABLE, same reason as the row above |
| `invalid_commaAndUnderscore` | source/AlifCore/Objects/FormatterUStr.cpp:149 | ? | the format-spec error for a comma combined with an underscore | MEASURED, REACHABLE: `م"{1234567:,_}"` raises خطأ_نظام "قام بالإرجاع بدون ضبط خطأ" - the callee returned without setting an error, so the caller sees a bare SystemError instead of خطأ_قيمة. Same for `:,n` and `:,s`. Pinned as tests/conformance/objfmt07_spec_errors |
| `invalid_thousandsSeparatorType` | source/AlifCore/Objects/FormatterUStr.cpp:230 | ? | the format-spec error for a non-string thousands separator | MEASURED with the row above: `:,n` and `:,s` both end in the same bare خطأ_نظام. `:,` alone formats correctly (1,234,567) |
| `posix_error` | source/Modules/PosixModule.cpp:1631 | path_objectError | building the OS error for a bad path | MEASURED, REACHABLE, and the message changes: a bad path raises خطأ_نظام_تشغيل whose text is the bare errno tuple `(2, 'No such file or directory')`, with no "[Errno 2] ...: '<path>'" and no filename. Opening a directory gives `(21, 'Is a directory')`. Pinned as tests/conformance/objio19_bad_path |
| `alifModule_setDocString` | source/AlifCore/Objects/ModuleObject.cpp:371 | ? | module docstrings | REACHABLE - a module docstring cannot be set |
| `alifObject_ascii` | source/AlifCore/Objects/UStrObject.cpp:1969 | make_bloomMask | the ascii() conversion | CLOSED: not reachable. No declaration in any header under source/ and no name registration anywhere - the only two references in the tree are the commented-out calls (UStrObject.cpp:1969, BufferedIO.cpp:90). ascii() was never brought over |
| `run_alifcFile` | source/AlifCore/Objects/AlifRun.cpp:139 | ? | running a precompiled .alifc file | REACHABLE from the CLI path if .alifc is accepted; not measured |
| `maybe_alifcFile` | source/AlifCore/Objects/AlifRun.cpp:116 | ? | deciding whether a path is precompiled bytecode | REACHABLE with run_alifcFile |
| `safe_lshift` | source/AlifCore/Objects/ASTOpt.cpp:452 | ? | overflow-checked left shift in the AST optimiser | CLOSED: not reachable through a literal shift. Integers are arbitrary precision, so 1 << 200 evaluates to the full bignum and nothing overflows |
| `_set_BlockingIOError` | source/Modules/_io/BufferedIO.cpp:778 | ? | the non-blocking / EAGAIN error path on a buffered read | REACHABLE only when a handle is non-blocking; unreachable in ordinary file use |
| `set_frozenError` | source/AlifCore/Objects/Import.cpp:1320 | _alifImport_getDLOpenFlags | the frozen-module error on import | REACHABLE only for a broken frozen module; not reachable from user code today |
| `flush_std_files` | source/AlifCore/Objects/AlifLifeCycle.cpp:1115 | _coerce_defaultLocaleSettings | flushing stdio at exit | REACHABLE at exit only |

## The ones that cannot be reached today

| call | site | enclosing function | surface | why not reachable |
|---|---|---|---|---|
| `add_mainModule` | source/AlifCore/Objects/AlifLifeCycle.cpp:707 | _coerce_defaultLocaleSettings | registering __main__ | NOT REACHABLE - replaced by the current startup path |
| `alifMain_importReadline` | source/Alif/alif.cpp:335 | alifMain_setInspect | line editing in the REPL | NOT REACHABLE in batch use |
| `alifMain_repl` | source/Alif/alif.cpp:389 | alifMain_setInspect | the interactive REPL | NOT REACHABLE in batch use |
| `dict_eventName` | source/AlifCore/Objects/DictObject.cpp:3589 | dict_richCompare | sys.monitoring event names for dicts | NOT REACHABLE - no monitoring surface |
| `errorUnexpected_keywordArg` | source/AlifCore/Objects/GetArgs.cpp:1898 | ? | the keyword-argument error message | NOT REACHABLE - keyword arguments do not parse at all |
| `error_unexpectedKeywordArg` | source/AlifCore/Objects/GetArgs.cpp:1725 | ? | same, second spelling | NOT REACHABLE - same |
| `free_interpreter` | source/AlifCore/Objects/AlifState.cpp:285 | ? | interpreter teardown | NOT REACHABLE - process exit |
| `func_eventName` | source/AlifCore/Objects/FuncObject.cpp:21 | ? | sys.monitoring event names for functions | NOT REACHABLE - same |

## Everything else, by area

These are calls to functions that are not in the tree, in areas where the surrounding code still
runs. None of them was measured. They are listed so the count is honest rather than the shortlist
being mistaken for the whole set.

### Interpreter lifecycle, init and teardown (36)

- `_alifBRC_removeThread` - source/AlifCore/Objects/AlifState.cpp:611 in `?`
- `_alifFatalError_dumpTracebacks` - source/AlifCore/Objects/AlifLifeCycle.cpp:1103 in `_coerce_defaultLocaleSettings`
- `_alifFaultHandler_Fini` - source/AlifCore/Objects/AlifLifeCycle.cpp:1112 in `_coerce_defaultLocaleSettings`
- `_alifImport_fini2` - source/Alif/alif.cpp:422 in `alifMain_free`
- `_alifMem_abandonDelayed` - source/AlifCore/Objects/AlifState.cpp:615 in `?`
- `_alifMem_virtualMemFree` - source/AlifCore/Objects/AlifState.cpp:494 in `?`
- `_alifObject_clearFreeLists` - source/AlifCore/Objects/AlifState.cpp:607 in `?`
- `_alifObject_finalizePerThreadRefCounts` - source/AlifCore/Objects/AlifState.cpp:609 in `?`
- `_alifObject_initState` - source/AlifCore/Objects/AlifLifeCycle.cpp:343 in `_coerce_defaultLocaleSettings`
- `_alifPathConfig_clearGlobal` - source/Alif/alif.cpp:423 in `alifMain_free`
- `_alifSys_readPreinitWarnOptions` - source/AlifCore/Objects/InitConfig.cpp:1855 in `config_sysFlagLong`
- `_alifSys_readPreinitXOptions` - source/AlifCore/Objects/InitConfig.cpp:1912 in `config_sysFlagLong`
- `_alif_dumpExtensionModules` - source/AlifCore/Objects/AlifLifeCycle.cpp:1110 in `_coerce_defaultLocaleSettings`
- `add_mainModule` - source/AlifCore/Objects/AlifLifeCycle.cpp:707 in `_coerce_defaultLocaleSettings`
- `alifAtExit_init` - source/AlifCore/Objects/AlifLifeCycle.cpp:508 in `_coerce_defaultLocaleSettings`
- `alifContext_init` - source/AlifCore/Objects/AlifLifeCycle.cpp:430 in `_coerce_defaultLocaleSettings`
- `alifExc_initGlobalObjects` - source/AlifCore/Objects/AlifLifeCycle.cpp:415 in `_coerce_defaultLocaleSettings`
- `alifExc_initState` - source/AlifCore/Objects/AlifLifeCycle.cpp:420 in `_coerce_defaultLocaleSettings`
- `alifFloat_initState` - source/AlifCore/Objects/AlifLifeCycle.cpp:371 in `_coerce_defaultLocaleSettings`
- `alifGC_init` - source/AlifCore/Objects/AlifLifeCycle.cpp:502 in `_coerce_defaultLocaleSettings`
- `alifInit_coreReconfig` - source/AlifCore/Objects/AlifLifeCycle.cpp:653 in `_coerce_defaultLocaleSettings`
- `alifLong_initTypes` - source/AlifCore/Objects/AlifLifeCycle.cpp:396 in `_coerce_defaultLocaleSettings`
- `alifMain_importReadline` - source/Alif/alif.cpp:335 in `alifMain_setInspect`
- `alifMain_repl` - source/Alif/alif.cpp:389 in `alifMain_setInspect`
- `alifSys_writeStderr` - source/Alif/alif.cpp:147 in `alifMain_init`
- `alifUStr_initState` - source/AlifCore/Objects/AlifLifeCycle.cpp:378 in `_coerce_defaultLocaleSettings`
- `alifUstr_InitTypes` - source/AlifCore/Objects/AlifLifeCycle.cpp:401 in `_coerce_defaultLocaleSettings`
- `alifXI_initTypes` - source/AlifCore/Objects/AlifLifeCycle.cpp:435 in `_coerce_defaultLocaleSettings`
- `config_initTlbc` - source/AlifCore/Objects/InitConfig.cpp:1134 in `config_sysFlagLong`
- `config_readEnvVars` - source/AlifCore/Objects/InitConfig.cpp:1380 in `config_sysFlagLong`
- `decrement_stopTheWorldCountdown` - source/AlifCore/Objects/AlifState.cpp:526 in `?`
- `exit_sigint` - source/Alif/alif.cpp:413 in `alifMain_setInspect`
- `fatalError_dumpRuntime` - source/AlifCore/Objects/AlifLifeCycle.cpp:1088 in `_coerce_defaultLocaleSettings`
- `free_interpreter` - source/AlifCore/Objects/AlifState.cpp:285 in `?`
- `preConfig_initAllocator` - source/AlifCore/Objects/PreConfig.cpp:849 in `_alif_strToInt`
- `unbind_gilStateThread` - source/AlifCore/Objects/AlifState.cpp:542 in `?`

### Import and frozen modules (6)

- `_alifArg_badArgument` - source/AlifCore/Objects/Import.cpp:2241 in `_alifImport_getDLOpenFlags`
- `_alifEval_enableGILTransient` - source/AlifCore/Objects/Import.cpp:1081 in `_alifImport_getDLOpenFlags`
- `_alifExtModule_loaderResultApplyError` - source/AlifCore/Objects/Import.cpp:798 in `_alifImport_getDLOpenFlags`
- `_alif_checkAlif` - source/AlifCore/Objects/DynLoadWin.cpp:167 in `?`
- `alifExtModule_loaderResultApplyError` - source/AlifCore/Objects/Import.cpp:937 in `_alifImport_getDLOpenFlags`
- `alifSys_formatStderr` - source/AlifCore/Objects/Import.cpp:1468 in `_alifImport_getDLOpenFlags`

### Types, attributes and weak references (11)

- `_alifWeakRef_clearWeakRefsNoCallbacks` - source/AlifCore/Objects/TypeObject.cpp:912 in `_alifType_lookupRef_port`
- `_alifWeakref_clearWeakRefsNoCallbacks` - source/AlifCore/Objects/WeakRefObject.cpp:377 in `?`
- `alifObject_clearManagedDict` - source/AlifCore/Objects/TypeObject.cpp:924 in `_alifType_lookupRef_port`
- `alifSeqLock_abandonWrite` - source/AlifCore/Objects/TypeObject.cpp:2992 in `_alifType_lookupRef_port`
- `alifSeqLock_lockWrite` - source/AlifCore/Objects/TypeObject.cpp:2987 in `_alifType_lookupRef_port`
- `alifSeqLock_unlockWrite` - source/AlifCore/Objects/TypeObject.cpp:2998 in `_alifType_lookupRef_port`
- `alifStaticType_clearWeakRefs` - source/AlifCore/Objects/TypeObject.cpp:4209 in `inherit_special_port`
- `clear_tpSubclasses` - source/AlifCore/Objects/TypeObject.cpp:3166 in `lookupRef_slow`
- `managedStatic_typeStateClear` - source/AlifCore/Objects/TypeObject.cpp:4210 in `inherit_special_port`
- `setMro_error` - source/AlifCore/Objects/TypeObject.cpp:1215 in `_alifType_lookupRef_port`
- `type_deallocCommon` - source/AlifCore/Objects/TypeObject.cpp:3157 in `lookupRef_slow`

### Strings and formatting (6)

- `_alifType_getFullyQualifiedName` - source/AlifCore/Objects/UStrObject.cpp:1987 in `make_bloomMask`
- `_alifUStr_getNameCAPI` - source/AlifCore/Objects/UStrObject.cpp:4306 in `alifUStr_asUTF8String`
- `alifType_getFullyQualifiedName` - source/AlifCore/Objects/UStrObject.cpp:1990 in `make_bloomMask`
- `alifUStrDecodeError_getObject` - source/AlifCore/Objects/UStrObject.cpp:2857 in `make_bloomMask`
- `unicode_kindName` - source/AlifCore/Objects/UStrObject.cpp:1014 in `make_bloomMask`
- `wrong_exceptionType` - source/AlifCore/Objects/Codecs.cpp:375 in `alifCodec_ignoreErrors`

### _io streams (4)

- `_alifCodecInfo_getIncrementalDecoder` - source/Modules/_io/TextIO.cpp:468 in `?`
- `_alif_isInterpreterFinalizing` - source/Modules/_io/BufferedIO.cpp:81 in `?`
- `_unsupported` - source/Modules/_io/TextIO.cpp:1014 in `?`
- `alifThread_acquireLockTimed` - source/Modules/_io/BufferedIO.cpp:86 in `?`

### Parser, lexer and codegen (11)

- `_alifCompile_cleanDoc` - source/AlifCore/Objects/Codegen.cpp:1249 in `codegen_typeParams`
- `_alifParserEngine_raiseTokenizerInitError` - source/AlifCore/Objects/AlifParserEngine.cpp:703 in `?`
- `alifASDL_typeIgnoreSeqNew` - source/AlifCore/Objects/ActionHelpers.cpp:615 in `setContext_attribute`
- `alifParserEngine_raiseDecodeError` - source/AlifCore/Objects/ActionHelpers.cpp:908 in `setContext_attribute`
- `alifParserEngine_raiseTokenizerInitError` - source/AlifCore/Objects/AlifParserEngine.cpp:652 in `?`
- `alifTokenizer_errorRet` - source/AlifCore/Objects/FileTokenizer.cpp:71 in `?`
- `alifType_name` - source/AlifCore/Objects/AlifParserEngine.cpp:363 in `?`
- `compiler_exitScope` - source/AlifCore/Objects/Codegen.cpp:1251 in `codegen_typeParams`
- `free_fstringExpressions` - source/AlifCore/Objects/AlifTokenState.cpp:79 in `?`
- `growableComment_arrayDeallocate` - source/AlifCore/Objects/AlifParserEngine.cpp:602 in `?`
- `raiseUnclosedParentheses_error` - source/AlifCore/Objects/AlifParserEngineErrors.cpp:38 in `?`

### Run, AST and marshal (11)

- `_alifObject_dump` - source/AlifCore/Objects/AlifRun.cpp:773 in `?`
- `alifComplex_fromCComplex` - source/AlifCore/Objects/Marshal.cpp:1001 in `?`
- `alifNew_ComprehensionSeq` - source/AlifCore/Objects/AlifAST.cpp:8384 in `alifAST_getDocString`
- `alifNew_aliasSeq` - source/AlifCore/Objects/AlifAST.cpp:7483 in `alifAST_getDocString`
- `alifNew_excepthandlerSeq` - source/AlifCore/Objects/AlifAST.cpp:7140 in `alifAST_getDocString`
- `alifNew_matchCaseSeq` - source/AlifCore/Objects/AlifAST.cpp:7000 in `alifAST_getDocString`
- `alifNew_typeIgnoreSeq` - source/AlifCore/Objects/AlifAST.cpp:4937 in `alifAST_getDocString`
- `alifNew_typeParamSeq` - source/AlifCore/Objects/AlifAST.cpp:5374 in `alifAST_getDocString`
- `alifNew_withItemSeq` - source/AlifCore/Objects/AlifAST.cpp:6768 in `alifAST_getDocString`
- `alifRun_interactiveLoopObject` - source/AlifCore/Objects/AlifRun.cpp:48 in `?`
- `remove_columnInfo` - source/AlifCore/Objects/CodeObject.cpp:441 in `?`

### Containers, args and errors (13)

- `_alifGC_visitObjectsWorldStopped` - source/AlifCore/Objects/GCFreeThreading.cpp:208 in `?`
- `_alifModuleSpec_isUninitializedSubModule` - source/AlifCore/Objects/ModuleObject.cpp:832 in `module_repr`
- `_alif_createMonitoringObject` - source/AlifCore/Objects/SysModule.cpp:476 in `?`
- `_alif_getStdLibDir` - source/AlifCore/Objects/SysModule.cpp:364 in `?`
- `alfiErr_clear` - source/AlifCore/Objects/DictObject.cpp:540 in `?`
- `alifMem_free` - source/AlifCore/Objects/FileUtils.cpp:992 in `?`
- `alifUnstableModule_setGIL` - source/AlifCore/Objects/SysModule.cpp:445 in `?`
- `dict_eventName` - source/AlifCore/Objects/DictObject.cpp:3589 in `dict_richCompare`
- `errorUnexpected_keywordArg` - source/AlifCore/Objects/GetArgs.cpp:1898 in `?`
- `error_unexpectedKeywordArg` - source/AlifCore/Objects/GetArgs.cpp:1725 in `?`
- `func_eventName` - source/AlifCore/Objects/FuncObject.cpp:21 in `?`
- `gc_visitHeaps` - source/AlifCore/Objects/GCFreeThreading.cpp:201 in `?`
- `set_error` - source/AlifCore/Objects/GetArgs.cpp:1189 in `?`

### Other (2)

- `_alif_findSourceFile` - source/AlifCore/Objects/Traceback.cpp:170 in `?`
- `_alif_resurrectReference` - source/AlifCore/Objects/AlifObject.cpp:145 in `?`

## What this means for the port

A commented-out call to a function that is not in the tree is a surface that cannot be measured
from the corpus at all: there is no reference behaviour to pin and no port behaviour to compare.
Two of those already cost the project time - the buffered binary read returning عدم, and the
opcode-52 path behind the exception-group crash. The list above is the rest of that set.

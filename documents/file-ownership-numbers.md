# أرقام ملكية ملفات `source/**/*.cpp` — مُشتقّة بالماسح المصلَّح

**هذا الملف قياس لا قرار.** الملكية تبقى قرار main في `documents/file-ownership-map.md`؛ هذا الملف يعطي الأرقام الصحيحة التي يُبنى عليها القرار. لم يُعدَّل ملف الملكية نفسه.

**الشجرة**: `51139385`. **المجموعة**: كل `source/**/*.cpp` (‏138 ملفًا). **الماسح**: `vascan.py` (يحل التوقيعات المتعددة الأسطر؛ تحقّق مقابل ماسح مسلك الفورميتر على `GetArgs.cpp`: ٣٤٢ = ٣٤٢ نقطة).

**الإجمالي**: 14210 نقطة قرار، منها **522 محبوسة في `va_list`**، و**2069 في كائنات مستبعدة من الربط وغير مُناداة**، ⇒ **11619 نقطة قابلة للنقل فعلًا**.

**الأعمدة**: `قابل` = نقاط − محبوس − ميت-بالربط. `ميت-بالربط` = نقاط في كائن يستبعده البناء من الربط ولا ينادي عليه أحد (طبقة `objcopy`/`switch_prep`/`MODULES_FILTER`). `مترجم` = النقاط التي تُصرَّف فعلًا (`ALIF_RUST_RUNTIME` مفعّل، و`#if 0` مطويّ).

## المجموع حسب المسلك (كما في خريطة الملكية)

| المسلك | ملفات | قابل للنقل | إجمالي | محبوس | ميت-بالربط |
|---|---|---|---|---|---|
| parser | 8 | 3712 | 3947 | 21 | 214 |
| formatter+UStr | 7 | 524 | 1549 | 381 | 644 |
| codegen/eval | 9 | 1396 | 1598 | 22 | 180 |
| objects second | 18 | 1272 | 1912 | 0 | 640 |
| cli+build | 17 | 1404 | 1406 | 2 | 0 |
| containers | 10 | 883 | 887 | 4 | 0 |
| modules | 6 | 760 | 841 | 81 | 0 |
| errors | 3 | 237 | 238 | 1 | 0 |
| errors (Pachat) | 5 | 193 | 193 | 0 | 0 |
| objects(المدمج) | 1 | 408 | 408 | 0 | 0 |
| بدون مالك | 37 | 211 | 221 | 10 | 0 |
| **المجموع الموزَّع** | 121 | 11000 | 13200 | 522 | 1678 |

## كل الملفات، مرتَّبة بالقابل للنقل

| قابل | إجمالي | محبوس | ميت-بالربط | مترجم | أجسام | أجسام ≥10 | المسلك | استبعاد الربط | ملف |
|---|---|---|---|---|---|---|---|---|---|
| 2058 | 2058 | 0 | 0 | 2058 | 278 | 54 | parser | — | `source/AlifCore/Objects/AlifParser.cpp` |
| 1008 | 1008 | 0 | 0 | 1008 | 95 | 15 | parser | — | `source/AlifCore/Objects/AlifAST.cpp` |
| 513 | 513 | 0 | 0 | 513 | 161 | 16 | codegen/eval | — | `source/AlifCore/Objects/Codegen.cpp` |
| 427 | 427 | 0 | 0 | 294 | 204 | 16 | codegen/eval | — | `source/AlifCore/Objects/FlowGraph.cpp` |
| 408 | 408 | 0 | 0 | 380 | 148 | 12 | objects(المدمج) | — | `source/AlifCore/Objects/DictObject.cpp` |
| 329 | 329 | 0 | 0 | 162 | 143 | 7 | containers | — | `source/AlifCore/Objects/ListObject.cpp` |
| 289 | 289 | 0 | 0 | 277 | 144 | 6 | containers | — | `source/AlifCore/Objects/LongObject.cpp` |
| 273 | 273 | 0 | 0 | 273 | 39 | 10 | modules | — | `source/AlifCore/Objects/BltinModule.cpp` |
| 269 | 269 | 0 | 0 | 252 | 109 | 7 | modules | — | `source/AlifCore/Objects/Import.cpp` |
| 265 | 265 | 0 | 0 | 265 | 89 | 9 | parser | — | `source/AlifCore/Objects/SymTable.cpp` |
| 237 | 237 | 0 | 0 | 237 | 32 | 5 | objects second | — | `source/AlifCore/Objects/Marshal.cpp` |
| 232 | 232 | 0 | 0 | 127 | 50 | 8 | cli+build | — | `source/AlifCore/Objects/FileUtils.cpp` |
| 232 | 232 | 0 | 0 | 208 | 81 | 6 | cli+build | — | `source/AlifCore/Objects/InitConfig.cpp` |
| 200 | 200 | 0 | 0 | 200 | 44 | 7 | —غير موزَّع— | — | `source/Modules/_io/TextIO.cpp` |
| 187 | 187 | 0 | 0 | 42 | 76 | 8 | formatter+UStr | — | `source/AlifCore/Objects/FormatterUStr.cpp` |
| 186 | 930 | 100 | 644 | 878 | 215 | 21 | formatter+UStr | USTR_FILTER (switch_prep) | `source/AlifCore/Objects/UStrObject.cpp` |
| 183 | 183 | 0 | 0 | 47 | 132 | 6 | parser | — | `source/AlifCore/Objects/ASTOpt.cpp` |
| 150 | 150 | 0 | 0 | 150 | 57 | 2 | objects second | — | `source/AlifCore/Objects/ActionHelpers.cpp` |
| 142 | 144 | 2 | 0 | 125 | 36 | 3 | cli+build | — | `source/AlifCore/Objects/AlifLifeCycle.cpp` |
| 130 | 130 | 0 | 0 | 130 | 69 | 2 | objects second | — | `source/AlifCore/Objects/Abstract.cpp` |
| 128 | 128 | 0 | 0 | 91 | 52 | 3 | modules | — | `source/AlifCore/Objects/ModuleObject.cpp` |
| 121 | 121 | 0 | 0 | 27 | 112 | 1 | cli+build | — | `source/AlifCore/Objects/AlifRun.cpp` |
| 116 | 116 | 0 | 0 | 63 | 51 | 3 | cli+build | — | `source/AlifCore/Objects/GetPath.cpp` |
| 107 | 217 | 0 | 110 | 216 | 46 | 5 | codegen/eval | RUSTE_FILTER (switch_prep) | `source/AlifCore/Objects/AlifEval.cpp` |
| 107 | 107 | 0 | 0 | 69 | 71 | 3 | cli+build | — | `source/AlifCore/Objects/PreConfig.cpp` |
| 103 | 103 | 0 | 0 | 100 | 68 | 3 | —غير موزَّع— | — | `source/Modules/_io/BufferedIO.cpp` |
| 103 | 103 | 0 | 0 | 95 | 6 | 1 | —غير موزَّع— | — | `source/Modules/_io/FileIO.cpp` |
| 96 | 96 | 0 | 0 | 91 | 45 | 1 | errors | — | `source/AlifCore/Objects/Exceptions.cpp` |
| 85 | 156 | 1 | 70 | 156 | 45 | 6 | codegen/eval | RUSTC_FILTER (switch_prep) | `source/AlifCore/Objects/AlifCompile.cpp` |
| 85 | 85 | 0 | 0 | 54 | 47 | 2 | cli+build | — | `source/AlifCore/Objects/AlifTime.cpp` |
| 83 | 83 | 0 | 0 | 83 | 31 | 0 | parser | — | `source/AlifCore/Objects/AlifParserEngine.cpp` |
| 82 | 83 | 1 | 0 | 71 | 50 | 4 | errors | — | `source/AlifCore/Objects/Errors.cpp` |
| 79 | 79 | 0 | 0 | 79 | 54 | 0 | objects second | — | `source/AlifCore/Objects/AlifMemory.cpp` |
| 77 | 77 | 0 | 0 | 77 | 3 | 2 | objects second | — | `source/AlifCore/Objects/StructMember.cpp` |
| 74 | 74 | 0 | 0 | 73 | 54 | 0 | objects second | — | `source/AlifCore/Objects/AlifObject.cpp` |
| 74 | 74 | 0 | 0 | 36 | 10 | 3 | codegen/eval | — | `source/AlifCore/Objects/Specialize.cpp` |
| 74 | 74 | 0 | 0 | 0 | 16 | 3 | cli+build | — | `source/AlifCore/Objects/WinConsoleIO.cpp` |
| 72 | 72 | 0 | 0 | 72 | 29 | 1 | codegen/eval | — | `source/AlifCore/Objects/AlifAssemble.cpp` |
| 72 | 72 | 0 | 0 | 67 | 70 | 0 | objects second | — | `source/AlifCore/Objects/AlifState.cpp` |
| 72 | 72 | 0 | 0 | 72 | 36 | 2 | containers | — | `source/AlifCore/Objects/FloatObject.cpp` |
| 70 | 70 | 0 | 0 | 70 | 3 | 3 | parser | — | `source/AlifCore/Objects/AlifToken.cpp` |
| 65 | 65 | 0 | 0 | 65 | 30 | 0 | objects second | — | `source/AlifCore/Objects/DescrObject.cpp` |
| 62 | 62 | 0 | 0 | 62 | 19 | 1 | cli+build | — | `source/AlifCore/Objects/Lock.cpp` |
| 61 | 342 | 281 | 0 | 342 | 29 | 8 | formatter+UStr | — | `source/AlifCore/Objects/GetArgs.cpp` |
| 59 | 59 | 0 | 0 | 59 | 40 | 0 | objects second | — | `source/AlifCore/Objects/CodeObject.cpp` |
| 59 | 59 | 0 | 0 | 52 | 16 | 2 | errors | — | `source/AlifCore/Objects/Traceback.cpp` |
| 55 | 55 | 0 | 0 | 54 | 5 | 1 | —غير موزَّع— | — | `source/Modules/_io/_IOModule.cpp` |
| 54 | 54 | 0 | 0 | 54 | 2 | 1 | errors (Pachat) | — | `source/AlifCore/Objects/AlifStrToULong.cpp` |
| 53 | 53 | 0 | 0 | 53 | 12 | 3 | containers | — | `source/AlifCore/Objects/RangeObject.cpp` |
| 52 | 52 | 0 | 0 | 47 | 78 | 0 | codegen/eval | — | `source/AlifCore/Objects/AlifEvalGIL.cpp` |
| 47 | 47 | 0 | 0 | 25 | 17 | 2 | cli+build | — | `source/AlifCore/Objects/PathConfig.cpp` |
| 46 | 46 | 0 | 0 | 16 | 4 | 3 | cli+build | — | `source/AlifCore/Objects/AlifReadline.cpp` |
| 46 | 46 | 0 | 0 | 46 | 23 | 1 | objects second | — | `source/AlifCore/Objects/Codecs.cpp` |
| 44 | 44 | 0 | 0 | 44 | 9 | 0 | errors (Pachat) | — | `source/AlifCore/Objects/FileObject.cpp` |
| 44 | 52 | 8 | 0 | 52 | 11 | 1 | بدون مالك | — | `source/AlifCore/Objects/Helpers.cpp` |
| 43 | 43 | 0 | 0 | 43 | 6 | 1 | errors (Pachat) | — | `source/AlifCore/Objects/AlifStrToDouble.cpp` |
| 43 | 43 | 0 | 0 | 43 | 19 | 1 | objects second | — | `source/AlifCore/Objects/WeakRefObject.cpp` |
| 42 | 42 | 0 | 0 | 42 | 40 | 1 | containers | — | `source/AlifCore/Objects/SetObject.cpp` |
| 41 | 62 | 21 | 0 | 62 | 30 | 0 | codegen/eval | — | `source/AlifCore/Objects/Call.cpp` |
| 41 | 41 | 0 | 0 | 41 | 10 | 1 | objects second | — | `source/AlifCore/Objects/EnumObject.cpp` |
| 41 | 41 | 0 | 0 | 41 | 10 | 1 | objects second | — | `source/AlifCore/Objects/FrameObject.cpp` |
| 40 | 40 | 0 | 0 | 40 | 21 | 1 | —غير موزَّع— | — | `source/Alif/alif.cpp` |
| 40 | 40 | 0 | 0 | 40 | 23 | 1 | —غير موزَّع— | — | `source/Modules/_io/IOBase.cpp` |
| 37 | 37 | 0 | 0 | 37 | 18 | 0 | objects second | — | `source/AlifCore/Objects/FuncObject.cpp` |
| 37 | 677 | 0 | 640 | 677 | 185 | 14 | objects second | TYPES_FILTER (switch_prep) | `source/AlifCore/Objects/TypeObject.cpp` |
| 36 | 36 | 0 | 0 | 24 | 13 | 1 | cli+build | — | `source/AlifCore/Objects/ParkingLot.cpp` |
| 35 | 236 | 0 | 201 | 118 | 46 | 7 | —غير موزَّع— | MODULES_FILTER (إسقاط) | `source/Modules/PosixModule.cpp` |
| 34 | 34 | 0 | 0 | 34 | 17 | 0 | modules | — | `source/AlifCore/Objects/SysModule.cpp` |
| 33 | 54 | 21 | 0 | 54 | 8 | 2 | parser | — | `source/AlifCore/Objects/AlifParserEngineErrors.cpp` |
| 33 | 33 | 0 | 0 | 33 | 8 | 1 | objects second | — | `source/AlifCore/Objects/GenObject.cpp` |
| 30 | 30 | 0 | 0 | 30 | 13 | 0 | objects second | — | `source/AlifCore/Objects/StructSeq.cpp` |
| 29 | 29 | 0 | 0 | 22 | 10 | 0 | —غير موزَّع— | — | `source/FreezeModule/FreezeModule.cpp` |
| 28 | 28 | 0 | 0 | 23 | 8 | 0 | modules | — | `source/AlifCore/Objects/ImportDL.cpp` |
| 28 | 109 | 81 | 0 | 109 | 16 | 2 | modules | — | `source/AlifCore/Objects/ModSupport.cpp` |
| 28 | 28 | 0 | 0 | 28 | 5 | 2 | formatter+UStr | — | `source/AlifCore/Objects/StringParser.cpp` |
| 27 | 27 | 0 | 0 | 27 | 6 | 1 | errors (Pachat) | — | `source/AlifCore/Objects/AlifHash.cpp` |
| 25 | 25 | 0 | 0 | 14 | 13 | 0 | cli+build | — | `source/AlifCore/Objects/AlifMimalloc.cpp` |
| 25 | 25 | 0 | 0 | 25 | 37 | 0 | containers | — | `source/AlifCore/Objects/BytesObject.cpp` |
| 25 | 25 | 0 | 0 | 25 | 5 | 0 | formatter+UStr | — | `source/AlifCore/Objects/FileTokenizer.cpp` |
| 25 | 25 | 0 | 0 | 25 | 5 | 1 | codegen/eval | — | `source/AlifCore/Objects/Intrinsics.cpp` |
| 25 | 25 | 0 | 0 | 25 | 3 | 1 | errors (Pachat) | — | `source/AlifCore/Objects/Suggestions.cpp` |
| 24 | 24 | 0 | 0 | 21 | 4 | 1 | cli+build | — | `source/AlifCore/Objects/BootstrapHash.cpp` |
| 24 | 24 | 0 | 0 | 0 | 20 | 0 | containers | — | `source/AlifCore/Objects/HashTable.cpp` |
| 22 | 22 | 0 | 0 | 22 | 5 | 0 | containers | OBJECTS_FILTER (switch_prep) | `source/AlifCore/Objects/SliceObject.cpp` |
| 21 | 21 | 0 | 0 | 19 | 1 | 1 | بدون مالك | — | `source/AlifCore/Objects/DynLoadWin.cpp` |
| 21 | 21 | 0 | 0 | 21 | 3 | 1 | cli+build | — | `source/AlifCore/Objects/Future.cpp` |
| 21 | 21 | 0 | 0 | 21 | 10 | 0 | objects second | — | `source/AlifCore/Objects/MethodObject.cpp` |
| 20 | 20 | 0 | 0 | 20 | 13 | 0 | containers | — | `source/AlifCore/Objects/IndexPool.cpp` |
| 19 | 19 | 0 | 0 | 19 | 14 | 0 | cli+build | — | `source/AlifCore/Objects/GCFreeThreading.cpp` |
| 19 | 19 | 0 | 0 | 19 | 6 | 1 | formatter+UStr | — | `source/AlifCore/Objects/StringTokenizer.cpp` |
| 18 | 18 | 0 | 0 | 17 | 2 | 1 | formatter+UStr | — | `source/AlifCore/Objects/GetOption.cpp` |
| 15 | 15 | 0 | 0 | 15 | 12 | 0 | cli+build | — | `source/AlifCore/Objects/QuiescentStatesBiaseRef.cpp` |
| 15 | 15 | 0 | 0 | 15 | 7 | 0 | بدون مالك | — | `source/AlifCore/Objects/UniqueID.cpp` |
| 13 | 13 | 0 | 0 | 13 | 11 | 0 | بدون مالك | — | `source/AlifCore/Objects/InstructionSequence.cpp` |
| 12 | 226 | 0 | 214 | 226 | 13 | 4 | parser | RUSTLEX_FILTER (objcopy) | `source/AlifCore/Objects/AlifLexer.cpp` |
| 9 | 9 | 0 | 0 | 9 | 7 | 0 | بدون مالك | — | `source/AlifCore/Objects/CriticalSection.cpp` |
| 9 | 9 | 0 | 0 | 9 | 4 | 0 | بدون مالك | — | `source/AlifCore/Objects/Instrumentation.cpp` |
| 8 | 8 | 0 | 0 | 8 | 5 | 0 | بدون مالك | — | `source/AlifCore/Objects/AlifCapsule.cpp` |
| 8 | 8 | 0 | 0 | 8 | 6 | 0 | بدون مالك | — | `source/AlifCore/Objects/BiaseRefCount.cpp` |
| 8 | 8 | 0 | 0 | 8 | 12 | 0 | بدون مالك | — | `source/AlifCore/Objects/ByteArrayObject.cpp` |
| 8 | 8 | 0 | 0 | 8 | 1 | 0 | بدون مالك | — | `source/AlifCore/Objects/DynLoadShlib.cpp` |
| 8 | 8 | 0 | 0 | 8 | 5 | 0 | بدون مالك | — | `source/AlifCore/Objects/Frame.cpp` |
| 8 | 8 | 0 | 0 | 8 | 4 | 0 | بدون مالك | — | `source/AlifCore/Objects/GenericAliasObject.cpp` |
| 7 | 7 | 0 | 0 | 7 | 4 | 0 | بدون مالك | — | `source/AlifCore/Objects/AlifTokenState.cpp` |
| 7 | 7 | 0 | 0 | 7 | 2 | 0 | بدون مالك | — | `source/AlifCore/Objects/ClassObject.cpp` |
| 7 | 11 | 4 | 0 | 11 | 21 | 0 | containers | — | `source/AlifCore/Objects/TupleObject.cpp` |
| 7 | 7 | 0 | 0 | 7 | 14 | 0 | بدون مالك | — | `source/AlifCore/Objects/UStrCppType.cpp` |
| 6 | 6 | 0 | 0 | 6 | 2 | 0 | بدون مالك | — | `source/AlifCore/Objects/UTF8Tokenizer.cpp` |
| 6 | 6 | 0 | 0 | 5 | 4 | 0 | —غير موزَّع— | MODULES_FILTER (إسقاط) | `source/Modules/SignalModule.cpp` |
| 5 | 5 | 0 | 0 | 5 | 3 | 0 | بدون مالك | — | `source/AlifCore/Objects/NamespaceObject.cpp` |
| 4 | 4 | 0 | 0 | 4 | 2 | 0 | بدون مالك | — | `source/AlifCore/Objects/BoolObject.cpp` |
| 4 | 4 | 0 | 0 | 4 | 3 | 0 | بدون مالك | — | `source/AlifCore/Objects/Buffer.cpp` |
| 3 | 3 | 0 | 0 | 3 | 2 | 0 | بدون مالك | — | `source/AlifCore/Objects/ComplexObject.cpp` |
| 3 | 3 | 0 | 0 | 3 | 3 | 0 | بدون مالك | — | `source/AlifCore/Objects/ObjectStack.cpp` |
| 3 | 38 | 0 | 35 | 37 | 13 | 1 | —غير موزَّع— | MODULES_FILTER (إسقاط) | `source/Modules/_RandomModule.cpp` |
| 3 | 3 | 0 | 0 | 0 | 1 | 0 | —غير موزَّع— | — | `source/Windows/dl_nt.cpp` |
| 2 | 2 | 0 | 0 | 2 | 2 | 0 | بدون مالك | — | `source/AlifCore/Objects/AlifArray.cpp` |
| 2 | 2 | 0 | 0 | 2 | 2 | 0 | بدون مالك | — | `source/AlifCore/Objects/BytesMethods.cpp` |
| 2 | 2 | 0 | 0 | 2 | 3 | 0 | بدون مالك | — | `source/AlifCore/Objects/CellObject.cpp` |
| 2 | 64 | 0 | 62 | 46 | 17 | 3 | —غير موزَّع— | MODULES_FILTER (إسقاط) | `source/Modules/TimeModule.cpp` |
| 0 | 2 | 2 | 0 | 2 | 2 | 0 | بدون مالك | — | `source/AlifCore/Objects/MySnprintf.cpp` |
| 0 | 92 | 0 | 92 | 92 | 23 | 1 | —غير موزَّع— | MODULES_FILTER (إسقاط) | `source/Modules/MathModule.cpp` |
| 0 | 1 | 0 | 1 | 1 | 2 | 0 | —غير موزَّع— | MODULES_FILTER (إسقاط) | `source/Modules/_CodecsModule.cpp` |

## ملفات فيها نقاط قرار وليست في خريطة الملكية

| قابل | إجمالي | محبوس | ملف |
|---|---|---|---|
| 200 | 200 | 0 | `source/Modules/_io/TextIO.cpp` |
| 103 | 103 | 0 | `source/Modules/_io/BufferedIO.cpp` |
| 103 | 103 | 0 | `source/Modules/_io/FileIO.cpp` |
| 55 | 55 | 0 | `source/Modules/_io/_IOModule.cpp` |
| 40 | 40 | 0 | `source/Alif/alif.cpp` |
| 40 | 40 | 0 | `source/Modules/_io/IOBase.cpp` |
| 35 | 236 | 0 | `source/Modules/PosixModule.cpp` |
| 29 | 29 | 0 | `source/FreezeModule/FreezeModule.cpp` |
| 6 | 6 | 0 | `source/Modules/SignalModule.cpp` |
| 3 | 38 | 0 | `source/Modules/_RandomModule.cpp` |
| 3 | 3 | 0 | `source/Windows/dl_nt.cpp` |
| 2 | 64 | 0 | `source/Modules/TimeModule.cpp` |
| 0 | 92 | 0 | `source/Modules/MathModule.cpp` |
| 0 | 1 | 0 | `source/Modules/_CodecsModule.cpp` |

مجموعها **619 نقطة قابلة للنقل** في 14 ملفًا.

## تحذير على القرار

خريطة الملكية القديمة تقول ١٢٣٨٠ نقطة في ١٢١ ملفًا. القياس هنا **١٤٢١٠ في ١٣٨** (منها ١٢٣ فيها نقاط). الفرق ليس خطأً في أحدهما: القديمة اقتصرت على الملفات الموزَّعة، **وماسحها كان لا يحل التوقيعات المتعددة الأسطر** (‏`GetArgs.cpp` عندها ١١٠ مقابل ٣٤٢). ⇒ **أي قرار توزيع بُني على أرقامها يجب أن يُراجع بهذا الجدول**، لا أن يُعاد توزيعه من الصفر.

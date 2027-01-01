# خريطة ملكية ملفات `source/AlifCore/**/*.cpp`

**المقياس (مصحَّح بعد اعتراض main):** نقاط القرار = `if/for/while/switch(` + `case` **داخل أجسام دوال ++C موجودة فقط**، بعد حذف التعليقات والسلاسل وكتل `#if 0`، وبعد استثناء أجسام التفويض (جسم <= 3 عبارات بينادي `alifRust*`). النسخة الأولى من الخريطة كانت بتعدّ كلمات تحكّم خارج الأجسام وبتحسب أجسام التفويض، فبالغت.

**تصحيح حاسم:** `UStrObject.cpp` كان 947 في النسخة الأولى و**654** بالمقياس المصحَّح — لكن **فيه 16 جسمًا بـ10 قرارات أو أكثر**، أكبرها `uStr_asKind` 36 و`alif_decodeUTF8Ex` 34 و`_alif_encodeUTF8Ex` 33. **الحارة مش مستهلكة كما قال مسلك الفورماتر.**

الملكية **مُستنتَجة** من تاريخ الكوميتات وقائمة المسالك؛ **مافيش سجل توزيع ملكية في المستودع** — أي صف مكتوب «غير موزَّع» محتاج قرار من main.

إجمالي الملفات 121، منها **77** فيها قرار (>=20). مجموع نقاط القرار 12380.

## parser — 8 ملفًا، 3645 قرارًا

| قرار | أجسام ≥10 | ملف |
|---|---|---|
| 1965 | 52 | `source/AlifCore/Objects/AlifParser.cpp` |
| 1008 | 15 | `source/AlifCore/Objects/AlifAST.cpp` |
| 235 | 8 | `source/AlifCore/Objects/SymTable.cpp` |
| 183 | 6 | `source/AlifCore/Objects/ASTOpt.cpp` |
| 70 | 3 | `source/AlifCore/Objects/AlifToken.cpp` |
| 67 | 3 | `source/AlifCore/Objects/AlifLexer.cpp` |
| 63 | 0 | `source/AlifCore/Objects/AlifParserEngine.cpp` |
| 54 | 2 | `source/AlifCore/Objects/AlifParserEngineErrors.cpp` |

## formatter+UStr — 4 ملفًا، 849 قرارًا

| قرار | أجسام ≥10 | ملف |
|---|---|---|
| 654 | 16 | `source/AlifCore/Objects/UStrObject.cpp` |
| 164 | 7 | `source/AlifCore/Objects/FormatterUStr.cpp` |
| 26 | 0 | `source/AlifCore/Objects/FileTokenizer.cpp` |
| 5 | 0 | `source/AlifCore/Objects/StringParser.cpp` |

## codegen/eval — 9 ملفًا، 1889 قرارًا

| قرار | أجسام ≥10 | ملف |
|---|---|---|
| 896 | 16 | `source/AlifCore/Objects/Codegen.cpp` |
| 349 | 13 | `source/AlifCore/Objects/FlowGraph.cpp` |
| 209 | 5 | `source/AlifCore/Objects/AlifEval.cpp` |
| 152 | 6 | `source/AlifCore/Objects/AlifCompile.cpp` |
| 74 | 3 | `source/AlifCore/Objects/Specialize.cpp` |
| 70 | 0 | `source/AlifCore/Objects/AlifAssemble.cpp` |
| 62 | 0 | `source/AlifCore/Objects/Call.cpp` |
| 52 | 0 | `source/AlifCore/Objects/AlifEvalGIL.cpp` |
| 25 | 1 | `source/AlifCore/Objects/Intrinsics.cpp` |

## objects second — 16 ملفًا، 1461 قرارًا

| قرار | أجسام ≥10 | ملف |
|---|---|---|
| 628 | 14 | `source/AlifCore/Objects/TypeObject.cpp` |
| 161 | 2 | `source/AlifCore/Objects/ActionHelpers.cpp` |
| 116 | 3 | `source/AlifCore/Objects/Abstract.cpp` |
| 79 | 0 | `source/AlifCore/Objects/AlifMemory.cpp` |
| 67 | 0 | `source/AlifCore/Objects/AlifObject.cpp` |
| 64 | 1 | `source/AlifCore/Objects/CodeObject.cpp` |
| 48 | 0 | `source/AlifCore/Objects/AlifState.cpp` |
| 46 | 0 | `source/AlifCore/Objects/DescrObject.cpp` |
| 43 | 1 | `source/AlifCore/Objects/WeakRefObject.cpp` |
| 41 | 1 | `source/AlifCore/Objects/EnumObject.cpp` |
| 41 | 1 | `source/AlifCore/Objects/FrameObject.cpp` |
| 33 | 1 | `source/AlifCore/Objects/GenObject.cpp` |
| 32 | 0 | `source/AlifCore/Objects/MethodObject.cpp` |
| 31 | 0 | `source/AlifCore/Objects/FuncObject.cpp` |
| 30 | 0 | `source/AlifCore/Objects/StructSeq.cpp` |
| 1 | 0 | `source/AlifCore/Objects/StructMember.cpp` |

## cli+build — 9 ملفًا، 1057 قرارًا

| قرار | أجسام ≥10 | ملف |
|---|---|---|
| 243 | 8 | `source/AlifCore/Objects/FileUtils.cpp` |
| 197 | 6 | `source/AlifCore/Objects/InitConfig.cpp` |
| 121 | 1 | `source/AlifCore/Objects/AlifRun.cpp` |
| 120 | 2 | `source/AlifCore/Objects/AlifLifeCycle.cpp` |
| 116 | 3 | `source/AlifCore/Objects/GetPath.cpp` |
| 107 | 3 | `source/AlifCore/Objects/PreConfig.cpp` |
| 74 | 3 | `source/AlifCore/Objects/WinConsoleIO.cpp` |
| 46 | 3 | `source/AlifCore/Objects/AlifReadline.cpp` |
| 33 | 1 | `source/AlifCore/Objects/PathConfig.cpp` |

## containers — 10 ملفًا، 988 قرارًا

| قرار | أجسام ≥10 | ملف |
|---|---|---|
| 480 | 5 | `source/AlifCore/Objects/ListObject.cpp` |
| 257 | 6 | `source/AlifCore/Objects/LongObject.cpp` |
| 69 | 2 | `source/AlifCore/Objects/FloatObject.cpp` |
| 48 | 2 | `source/AlifCore/Objects/RangeObject.cpp` |
| 30 | 0 | `source/AlifCore/Objects/SetObject.cpp` |
| 26 | 0 | `source/AlifCore/Objects/BytesObject.cpp` |
| 24 | 0 | `source/AlifCore/Objects/HashTable.cpp` |
| 22 | 0 | `source/AlifCore/Objects/SliceObject.cpp` |
| 21 | 0 | `source/AlifCore/Objects/IndexPool.cpp` |
| 11 | 0 | `source/AlifCore/Objects/TupleObject.cpp` |

## modules — 6 ملفًا، 747 قرارًا

| قرار | أجسام ≥10 | ملف |
|---|---|---|
| 272 | 10 | `source/AlifCore/Objects/BltinModule.cpp` |
| 217 | 7 | `source/AlifCore/Objects/Import.cpp` |
| 109 | 2 | `source/AlifCore/Objects/ModSupport.cpp` |
| 103 | 2 | `source/AlifCore/Objects/ModuleObject.cpp` |
| 27 | 0 | `source/AlifCore/Objects/ImportDL.cpp` |
| 19 | 0 | `source/AlifCore/Objects/SysModule.cpp` |

## errors — 3 ملفًا، 238 قرارًا

| قرار | أجسام ≥10 | ملف |
|---|---|---|
| 96 | 1 | `source/AlifCore/Objects/Exceptions.cpp` |
| 83 | 4 | `source/AlifCore/Objects/Errors.cpp` |
| 59 | 2 | `source/AlifCore/Objects/Traceback.cpp` |

## objects(المدمج) — 1 ملفًا، 414 قرارًا

| قرار | أجسام ≥10 | ملف |
|---|---|---|
| 414 | 11 | `source/AlifCore/Objects/DictObject.cpp` |

## غير موزَّع — 55 ملفًا، 1092 قرارًا

| قرار | أجسام ≥10 | ملف |
|---|---|---|
| 237 | 5 | `source/AlifCore/Objects/Marshal.cpp` |
| 110 | 3 | `source/AlifCore/Objects/GetArgs.cpp` |
| 85 | 2 | `source/AlifCore/Objects/AlifTime.cpp` |
| 62 | 1 | `source/AlifCore/Objects/Lock.cpp` |
| 54 | 1 | `source/AlifCore/Objects/AlifStrToULong.cpp` |
| 52 | 1 | `source/AlifCore/Objects/Helpers.cpp` |
| 44 | 0 | `source/AlifCore/Objects/FileObject.cpp` |
| 38 | 1 | `source/AlifCore/Objects/ParkingLot.cpp` |
| 28 | 0 | `source/AlifCore/Objects/Codecs.cpp` |
| 27 | 1 | `source/AlifCore/Objects/AlifHash.cpp` |
| 27 | 0 | `source/AlifCore/Objects/AlifMimalloc.cpp` |
| 26 | 1 | `source/AlifCore/Objects/BootstrapHash.cpp` |
| 25 | 1 | `source/AlifCore/Objects/Suggestions.cpp` |
| 23 | 1 | `source/AlifCore/Objects/AlifStrToDouble.cpp` |
| 21 | 1 | `source/AlifCore/Objects/Future.cpp` |
| 19 | 0 | `source/AlifCore/Objects/GCFreeThreading.cpp` |
| 19 | 1 | `source/AlifCore/Objects/StringTokenizer.cpp` |
| 18 | 1 | `source/AlifCore/Objects/GetOption.cpp` |
| 15 | 0 | `source/AlifCore/Objects/QuiescentStatesBiaseRef.cpp` |
| 15 | 0 | `source/AlifCore/Objects/UniqueID.cpp` |
| 13 | 0 | `source/AlifCore/Objects/InstructionSequence.cpp` |
| 9 | 0 | `source/AlifCore/Objects/BiaseRefCount.cpp` |
| 9 | 0 | `source/AlifCore/Objects/CriticalSection.cpp` |
| 9 | 0 | `source/AlifCore/Objects/Instrumentation.cpp` |
| 8 | 0 | `source/AlifCore/Objects/AlifCapsule.cpp` |
| 8 | 0 | `source/AlifCore/Objects/ByteArrayObject.cpp` |
| 8 | 0 | `source/AlifCore/Objects/DynLoadShlib.cpp` |
| 8 | 0 | `source/AlifCore/Objects/Frame.cpp` |
| 8 | 0 | `source/AlifCore/Objects/GenericAliasObject.cpp` |
| 7 | 0 | `source/AlifCore/Objects/AlifTokenState.cpp` |
| 7 | 0 | `source/AlifCore/Objects/ClassObject.cpp` |
| 7 | 0 | `source/AlifCore/Objects/DynLoadWin.cpp` |
| 7 | 0 | `source/AlifCore/Objects/UStrCppType.cpp` |
| 6 | 0 | `source/AlifCore/Objects/BoolObject.cpp` |
| 6 | 0 | `source/AlifCore/Objects/UTF8Tokenizer.cpp` |
| 5 | 0 | `source/AlifCore/Objects/NamespaceObject.cpp` |
| 4 | 0 | `source/AlifCore/Objects/Buffer.cpp` |
| 4 | 0 | `source/AlifCore/Objects/IterObject.cpp` |
| 3 | 0 | `source/AlifCore/Objects/ComplexObject.cpp` |
| 3 | 0 | `source/AlifCore/Objects/ObjectStack.cpp` |
| 2 | 0 | `source/AlifCore/Objects/AlifArray.cpp` |
| 2 | 0 | `source/AlifCore/Objects/BytesMethods.cpp` |
| 2 | 0 | `source/AlifCore/Objects/CellObject.cpp` |
| 2 | 0 | `source/AlifCore/Objects/MySnprintf.cpp` |
| 0 | 0 | `source/AlifCore/Objects/ASDL.cpp` |
| 0 | 0 | `source/AlifCore/Objects/AlifCppType.cpp` |
| 0 | 0 | `source/AlifCore/Objects/AlifMath.cpp` |
| 0 | 0 | `source/AlifCore/Objects/AlifThread.cpp` |
| 0 | 0 | `source/AlifCore/Objects/Config.cpp` |
| 0 | 0 | `source/AlifCore/Objects/Frozen.cpp` |
| 0 | 0 | `source/AlifCore/Objects/GetPlatform.cpp` |
| 0 | 0 | `source/AlifCore/Objects/GetVersion.cpp` |
| 0 | 0 | `source/AlifCore/Objects/InvalidParameterHandler.cpp` |
| 0 | 0 | `source/AlifCore/Objects/ParserEngineAPI.cpp` |
| 0 | 0 | `source/AlifCore/Objects/UnionObject.cpp` |


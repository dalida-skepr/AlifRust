# خريطة ملكية ملفات `source/AlifCore/**/*.cpp`

مقياس القرار = عدد `if/for/while/switch(` + عدد `case` في الملف بعد حذف التعليقات (لا يشمل `#if`).
الملكية **مُستنتَجة** من تاريخ الكوميتات وقائمة المسالك؛ **مافيش سجل توزيع ملكية في المستودع** — أي صف مكتوب «غير موزَّع» محتاج قرار من main.

إجمالي الملفات 121، منها **81** فيها قرار (>=20). الباقي غلاف/جدول بلا قرار.

## parser — 8 ملفًا، 3972 قرارًا

| قرار | ملف |
|---|---|
| 2058 | `source/AlifCore/Objects/AlifParser.cpp` |
| 1008 | `source/AlifCore/Objects/AlifAST.cpp` |
| 283 | `source/AlifCore/Objects/SymTable.cpp` |
| 226 | `source/AlifCore/Objects/AlifLexer.cpp` |
| 190 | `source/AlifCore/Objects/ASTOpt.cpp` |
| 83 | `source/AlifCore/Objects/AlifParserEngine.cpp` |
| 70 | `source/AlifCore/Objects/AlifToken.cpp` |
| 54 | `source/AlifCore/Objects/AlifParserEngineErrors.cpp` |

## formatter+UStr — 4 ملفًا، 1189 قرارًا

| قرار | ملف |
|---|---|
| 947 | `source/AlifCore/Objects/UStrObject.cpp` |
| 188 | `source/AlifCore/Objects/FormatterUStr.cpp` |
| 28 | `source/AlifCore/Objects/StringParser.cpp` |
| 26 | `source/AlifCore/Objects/FileTokenizer.cpp` |

## codegen/eval — 9 ملفًا، 1654 قرارًا

| قرار | ملف |
|---|---|
| 537 | `source/AlifCore/Objects/Codegen.cpp` |
| 436 | `source/AlifCore/Objects/FlowGraph.cpp` |
| 227 | `source/AlifCore/Objects/AlifEval.cpp` |
| 158 | `source/AlifCore/Objects/AlifCompile.cpp` |
| 74 | `source/AlifCore/Objects/Specialize.cpp` |
| 73 | `source/AlifCore/Objects/AlifAssemble.cpp` |
| 62 | `source/AlifCore/Objects/AlifEvalGIL.cpp` |
| 62 | `source/AlifCore/Objects/Call.cpp` |
| 25 | `source/AlifCore/Objects/Intrinsics.cpp` |

## modules — 6 ملفًا، 844 قرارًا

| قرار | ملف |
|---|---|
| 273 | `source/AlifCore/Objects/BltinModule.cpp` |
| 269 | `source/AlifCore/Objects/Import.cpp` |
| 128 | `source/AlifCore/Objects/ModuleObject.cpp` |
| 109 | `source/AlifCore/Objects/ModSupport.cpp` |
| 37 | `source/AlifCore/Objects/SysModule.cpp` |
| 28 | `source/AlifCore/Objects/ImportDL.cpp` |

## cli+build — 9 ملفًا، 1120 قرارًا

| قرار | ملف |
|---|---|
| 232 | `source/AlifCore/Objects/FileUtils.cpp` |
| 232 | `source/AlifCore/Objects/InitConfig.cpp` |
| 144 | `source/AlifCore/Objects/AlifLifeCycle.cpp` |
| 121 | `source/AlifCore/Objects/AlifRun.cpp` |
| 117 | `source/AlifCore/Objects/GetPath.cpp` |
| 107 | `source/AlifCore/Objects/PreConfig.cpp` |
| 74 | `source/AlifCore/Objects/WinConsoleIO.cpp` |
| 47 | `source/AlifCore/Objects/PathConfig.cpp` |
| 46 | `source/AlifCore/Objects/AlifReadline.cpp` |

## errors — 3 ملفًا، 238 قرارًا

| قرار | ملف |
|---|---|
| 96 | `source/AlifCore/Objects/Exceptions.cpp` |
| 83 | `source/AlifCore/Objects/Errors.cpp` |
| 59 | `source/AlifCore/Objects/Traceback.cpp` |

## objects(المدمج) — 1 ملفًا، 410 قرارًا

| قرار | ملف |
|---|---|
| 410 | `source/AlifCore/Objects/DictObject.cpp` |

## objects second — 16 ملفًا، 1683 قرارًا

| قرار | ملف |
|---|---|
| 684 | `source/AlifCore/Objects/TypeObject.cpp` |
| 161 | `source/AlifCore/Objects/ActionHelpers.cpp` |
| 113 | `source/AlifCore/Objects/Abstract.cpp` |
| 82 | `source/AlifCore/Objects/DescrObject.cpp` |
| 81 | `source/AlifCore/Objects/CodeObject.cpp` |
| 79 | `source/AlifCore/Objects/AlifMemory.cpp` |
| 77 | `source/AlifCore/Objects/StructMember.cpp` |
| 75 | `source/AlifCore/Objects/AlifState.cpp` |
| 74 | `source/AlifCore/Objects/AlifObject.cpp` |
| 43 | `source/AlifCore/Objects/WeakRefObject.cpp` |
| 41 | `source/AlifCore/Objects/EnumObject.cpp` |
| 41 | `source/AlifCore/Objects/FrameObject.cpp` |
| 37 | `source/AlifCore/Objects/FuncObject.cpp` |
| 33 | `source/AlifCore/Objects/GenObject.cpp` |
| 32 | `source/AlifCore/Objects/MethodObject.cpp` |
| 30 | `source/AlifCore/Objects/StructSeq.cpp` |

## containers — 10 ملفًا، 903 قرارًا

| قرار | ملف |
|---|---|
| 337 | `source/AlifCore/Objects/ListObject.cpp` |
| 294 | `source/AlifCore/Objects/LongObject.cpp` |
| 74 | `source/AlifCore/Objects/FloatObject.cpp` |
| 53 | `source/AlifCore/Objects/RangeObject.cpp` |
| 42 | `source/AlifCore/Objects/SetObject.cpp` |
| 26 | `source/AlifCore/Objects/BytesObject.cpp` |
| 24 | `source/AlifCore/Objects/HashTable.cpp` |
| 22 | `source/AlifCore/Objects/SliceObject.cpp` |
| 20 | `source/AlifCore/Objects/IndexPool.cpp` |
| 11 | `source/AlifCore/Objects/TupleObject.cpp` |

## غير موزَّع — 55 ملفًا، 1380 قرارًا

| قرار | ملف |
|---|---|
| 342 | `source/AlifCore/Objects/GetArgs.cpp` |
| 242 | `source/AlifCore/Objects/Marshal.cpp` |
| 85 | `source/AlifCore/Objects/AlifTime.cpp` |
| 62 | `source/AlifCore/Objects/Lock.cpp` |
| 54 | `source/AlifCore/Objects/AlifStrToULong.cpp` |
| 52 | `source/AlifCore/Objects/Helpers.cpp` |
| 46 | `source/AlifCore/Objects/Codecs.cpp` |
| 44 | `source/AlifCore/Objects/FileObject.cpp` |
| 43 | `source/AlifCore/Objects/AlifStrToDouble.cpp` |
| 36 | `source/AlifCore/Objects/ParkingLot.cpp` |
| 27 | `source/AlifCore/Objects/AlifHash.cpp` |
| 25 | `source/AlifCore/Objects/AlifMimalloc.cpp` |
| 25 | `source/AlifCore/Objects/Suggestions.cpp` |
| 24 | `source/AlifCore/Objects/BootstrapHash.cpp` |
| 21 | `source/AlifCore/Objects/DynLoadWin.cpp` |
| 21 | `source/AlifCore/Objects/Future.cpp` |
| 19 | `source/AlifCore/Objects/GCFreeThreading.cpp` |
| 19 | `source/AlifCore/Objects/StringTokenizer.cpp` |
| 18 | `source/AlifCore/Objects/GetOption.cpp` |
| 15 | `source/AlifCore/Objects/QuiescentStatesBiaseRef.cpp` |
| 15 | `source/AlifCore/Objects/UniqueID.cpp` |
| 14 | `source/AlifCore/Objects/InstructionSequence.cpp` |
| 12 | `source/AlifCore/Objects/Instrumentation.cpp` |
| 10 | `source/AlifCore/Objects/DynLoadShlib.cpp` |
| 9 | `source/AlifCore/Objects/CriticalSection.cpp` |
| 8 | `source/AlifCore/Objects/AlifCapsule.cpp` |
| 8 | `source/AlifCore/Objects/BiaseRefCount.cpp` |
| 8 | `source/AlifCore/Objects/ByteArrayObject.cpp` |
| 8 | `source/AlifCore/Objects/Frame.cpp` |
| 8 | `source/AlifCore/Objects/GenericAliasObject.cpp` |
| 7 | `source/AlifCore/Objects/AlifTokenState.cpp` |
| 7 | `source/AlifCore/Objects/ClassObject.cpp` |
| 7 | `source/AlifCore/Objects/UStrCppType.cpp` |
| 6 | `source/AlifCore/Objects/BoolObject.cpp` |
| 6 | `source/AlifCore/Objects/UTF8Tokenizer.cpp` |
| 5 | `source/AlifCore/Objects/NamespaceObject.cpp` |
| 4 | `source/AlifCore/Objects/Buffer.cpp` |
| 4 | `source/AlifCore/Objects/IterObject.cpp` |
| 3 | `source/AlifCore/Objects/ComplexObject.cpp` |
| 3 | `source/AlifCore/Objects/ObjectStack.cpp` |
| 2 | `source/AlifCore/Objects/AlifArray.cpp` |
| 2 | `source/AlifCore/Objects/BytesMethods.cpp` |
| 2 | `source/AlifCore/Objects/CellObject.cpp` |
| 2 | `source/AlifCore/Objects/MySnprintf.cpp` |
| 0 | `source/AlifCore/Objects/ASDL.cpp` |
| 0 | `source/AlifCore/Objects/AlifCppType.cpp` |
| 0 | `source/AlifCore/Objects/AlifMath.cpp` |
| 0 | `source/AlifCore/Objects/AlifThread.cpp` |
| 0 | `source/AlifCore/Objects/Config.cpp` |
| 0 | `source/AlifCore/Objects/Frozen.cpp` |
| 0 | `source/AlifCore/Objects/GetPlatform.cpp` |
| 0 | `source/AlifCore/Objects/GetVersion.cpp` |
| 0 | `source/AlifCore/Objects/InvalidParameterHandler.cpp` |
| 0 | `source/AlifCore/Objects/ParserEngineAPI.cpp` |
| 0 | `source/AlifCore/Objects/UnionObject.cpp` |


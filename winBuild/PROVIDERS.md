# من يعرّف ماذا: قوائم الموفّرين على المنصتين

مولَّد آليًا من `linuxBuild/Makefile.in` (متغيّر SOURCES) ومن قوائم
`ClCompile` في ملفات `winBuild/*.vcxproj`. الغرض: أن يرى القارئ أي
ملفات يترجمها ويندوز دون فتح vcxproj، وأن يرى الفرق بنظرة.

**لماذا هذا الملف**: ستة رموز حُذفت من `rust-port/ustr/bridges.cpp`
لأن لينكس يجدها في `modules/bridges.cpp` و`UStrObject.cpp`. لينكس بقي
أخضر، وويندوز فقدها كلها: مشروع Visual Studio لا يترجم هذين الملفين.
فالملف يُسمّي موفّري كل منصة صراحة.

## ويندوز: ما يترجمه `FreezeModule.vcxproj` (17 ملفًا)

هذا أصغر ربط، وهو الذي انكسر.
- `rust-port/abiport/lexer_switch.cpp`
- `rust-port/abiport/shim.cpp`
- `rust-port/cli/bridges.cpp`
- `rust-port/compiler/bridges.cpp`
- `rust-port/compiler/bridges_extra.cpp`
- `rust-port/compiler/bridges_extra_gen.cpp`
- `rust-port/compiler/compiler_switch.cpp`
- `rust-port/eval/bridges.cpp`
- `rust-port/eval/eval_switch.cpp`
- `rust-port/objects/bridges.cpp`
- `rust-port/objects/switch.cpp`
- `rust-port/parser/bridges.cpp`
- `rust-port/runtime/bridges.cpp`
- `rust-port/types/bridges.cpp`
- `rust-port/types/types_switch.cpp`
- `rust-port/ustr/bridges.cpp`
- `rust-port/ustr/switch.cpp`

## ويندوز: كل ما تترجمه المشاريع الثلاثة (18 ملفًا)

- `source/Alif/alif.cpp`

## لينكس: أنماط SOURCES

- `source/Alif/`
- `source/AlifCore/Objects/GetPath`
- `source/AlifCore/Objects/Frozen`
- `source/AlifCore/Objects/DynLoadWin`
- `source/AlifCore/Objects/`
- `source/AlifCore/Objects/dtoa/`
- `source/Modules/`
- `source/Modules/_io/`
- `source/FreezeModule/`


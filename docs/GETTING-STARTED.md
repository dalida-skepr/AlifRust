# Getting started

## What you need

A Linux x86-64 machine. Nothing else: the `alif` binary is self-contained apart from
one directory that ships with it.

## 1. Unpack the release

Unpack the archive wherever you want. You get:

```
alif-<sha>/
├── bin/
│   ├── alif      the binary
│   └── library/  the standard library — required, must sit next to the binary
├── docs/         this guide, the syntax notes, and eight runnable examples
├── hello.alif
├── stdlib.alif
└── README
```

Check that it runs:

```sh
cd alif-<sha>
bin/alif -ن
```

```
alif 0.1.0 [GCC 11.4.0]
```

## 2. Run hello

Create `hello.alif` next to the binary (or use the one already in the archive):

```alif
اطبع("مرحبا بالعالم")
```

```sh
bin/alif hello.alif
```

```
مرحبا بالعالم
```

## 3. The `library/` directory

**`library/` must be a sibling of the `alif` binary.** This is the first thing that
catches people, so here is exactly what works and what does not:

| Layout | Works? |
|---|---|
| `alif` and `library/` in the same directory | yes |
| `bin/alif` and `bin/library/` | yes |
| `bin/alif` and `lib/library/` | **no** |
| `alif` with no `library/` anywhere near it | **no** |

If `library/` is missing or in the wrong place, **every program fails**, including one
that imports nothing:

```
لم يتم العثور على مكتبة المنصة المنفصلة <السابقة>
Fatal Alif error: فشل استيراد مكتبة الترميزات
```

That message is not about your program. It means the interpreter could not load its own
codec module. Move `library/` so it sits next to `alif` and try again.

## 4. Import from the standard library

Standard-library modules are imported with `استورد`. This program reads a file and
counts its non-empty lines:

```alif
استورد تبادل

م = تبادل.افتح("اسطر_المثال.txt", "ك")
م.اكتب("سطر أول\nسطر ثاني\nسطر ثالث\n")
م.اغلق()
م = تبادل.افتح("اسطر_المثال.txt", "ق")
محتوى = م.اقرا()
م.اغلق()

اسطر = محتوى.افصل("\n")
عدد = 0
لكل سطر في اسطر:
	إذا طول(سطر) > 0:
		عدد = عدد + 1
اطبع("عدد الأسطر = " + نص(عدد))
```

The mode string is Arabic: `"ق"` opens for reading, `"ك"` opens for writing (and
truncates). The full program is [examples/08_file.alif](examples/08_file.alif). It writes its own
data file first, so it runs from any working directory: the file it creates sits next to
wherever you ran it, not next to the script.

Run it from the `docs/examples/` directory so the relative path resolves:

```sh
cd docs/examples
../../bin/alif 08_file.alif
```

```
عدد الأسطر = 3
```

## 5. Run the examples

Every program in [examples/](examples/) runs against the current binary:

| Program | Shows |
|---|---|
| `01_hello.alif` | printing a string |
| `02_variables.alif` | variables, string concatenation, `نص()` |
| `03_loop.alif` | `لكل ... في مدى(...)` and an accumulator |
| `04_function.alif` | `دالة`, parameters, `ارجع` |
| `05_dict_count.alif` | a dictionary used as a counter |
| `06_arabic_text.alif` | splitting and searching Arabic text |
| `07_class.alif` | `صنف` with a method and `نفسي` |
| `08_file.alif` | reading a file through `تبادل` |

## If something goes wrong

Errors are reported in Arabic with a line number and a caret position:

```
  الملف "t.alif", السطر 0
خطأ_نسق: ('خطأ في النسق', ('t.alif', 1, 1, 'i = 5\n', 1, 2))
```

`خطأ_نسق` is a syntax error. The most common cause is an identifier written in Latin
letters — see [SYNTAX-NOTES.md](SYNTAX-NOTES.md).

Runtime errors print a traceback:

```
التتبع العكسي للخطأ (المعروض اولا مستدعى اخرا):
  الملف "t.alif", السطر 3, في <وحدة>
    اطبع(س["مفتاح"])
خطأ_مفتاح: مفتاح
```

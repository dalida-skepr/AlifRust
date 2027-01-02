# Syntax notes: the nine things that stop you in the first hour

Every item below was reproduced against the current binary. Each one is a real error
you will hit, with the exact message you get.

## 1. Identifiers are Arabic only

A Latin identifier anywhere in your program — variable, function, parameter, even an
attribute name after a dot — is a syntax error.

```alif
i = 5
```

```
  الملف "t.alif", السطر 0
خطأ_نسق: الملف "t.alif"، السطر 1، العمود 1: خطأ في النسق
    i = 5
    ^
```

Use `س`, `ع`, `عدد`, `مؤقت` — anything Arabic. The same applies to attribute access:
`م.read()` is a syntax error, while `م.اقرا()` is a call to the string wrapper's read
method.

## 2. `لكل`, not `ل`

Iteration is written with `لكل` followed by `في`:

```alif
لكل س في مدى(3):
	اطبع(س)
```

There is no short `ل` form.

## 3. `%` and `//` do not exist — the operations do

`%` and `//` are syntax errors. They are Latin spellings, and this language writes its
operators with Arabic-script punctuation. The operations themselves are there:

| Written | Meaning | Measured |
|---|---|---|
| `\` | division, always a float | `7 \ 2` → `3.5` · `-7 \ 2` → `-3.5` · `6 \ 3` → `2.0` |
| `\*` | floor division | `7 \* 2` → `3` · `-7 \* 2` → `-4` · `7 \* -2` → `-4` |
| `\\` | remainder, takes the sign of the divisor | `7 \\ 2` → `1` · `-7 \\ 3` → `2` · `7 \\ -3` → `-2` |

```alif
اطبع(7 \ 3)
```

```
2.3333333333333335
```

The remainder follows Python, not C: `-7 \\ 3` is `2`, not `-1`. And `\` stays a
float even when the division comes out whole, so `6 \ 3` prints `2.0`, not `2`.

Every line in the table above was run on the release binary
(md5 `6be0d54a9260c657f333498be7aa2e64`) and on the reference binary
(md5 `c6b7d52a6776c41ccaffe8c3f204af7a`). The output was identical on both.

An earlier version of this file said there was no remainder and told you to compute
`س - (س \ ع) * ع` by hand. That was wrong, and the workaround was worse than the
mistake: `\` is a float, so the hand-computed remainder comes back fractional. When a
Latin symbol fails here, the question is not which operation is missing; it is how the
operation is spelled.

## 4. `ك` is reserved

`ك` is a keyword, so it cannot be a variable name:

```alif
ك = 5
```

```
خطأ_نسق: الملف "t.alif"، السطر 1، العمود 1: اسم محجوز: 'ك' — مش ممكن يتستخدم كاسم متغير
    ك = 5
    ^
```

This one costs people time because `ك` is the natural Arabic abbreviation for "كمية"
or "كلمة". Use `قطع`, `عدد`, `كمية` instead.

## 5. Arabic diacritics break identifiers

A shadda or any other diacritic inside an identifier is not part of the name and the
tokenizer rejects it:

```alif
عدّ = {}
```

```
خطأ_نسق: الملف "t.alif"، السطر 1، العمود 3: خطأ في النسق
    عدّ = {}
      ^
```

`عد = {}` is fine. Write identifiers without harakat.

## 6. `ارجع`, not `عائد`

Returning a value from a function uses `ارجع`:

```alif
دالة جمع(أ, ب):
	ارجع أ + ب
```

Method definitions inside a class take `نفسي` as the first parameter:

```alif
صنف عداد:
	قيمة = 0

	دالة زد(نفسي, مقدار):
		نفسي.قيمة = نفسي.قيمة + مقدار
		ارجع نفسي.قيمة
```

Blank lines inside a class body are fine. Four layouts were tried against the current
binary and all ran: a blank line after the class header, between two class attributes,
inside a method body, and between the attribute and the method. If you were told that a
blank line inside a class body breaks the parse, that does not reproduce on `0.1.0` —
see the note at the end of this file.

## 7. `توقف` and `استمر`, not `اكسر` and `كمل`

`break` is `توقف`, `continue` is `استمر`:

```alif
لكل س في [0, 1, 2]:
	اذا س == 1:
		توقف
	اطبع(س)
```
```
0
```

```alif
لكل س في [0, 1, 2, 3, 4, 5]:
	اذا س == 2:
		استمر
	اطبع(س)
```
```
0 1 3 4 5
```

The literal translations do not exist, and the error does not hint that something else
does:

```
اكسر    ⇒  خطأ_اسم: الاسم 'اكسر' غير معرف
كمل      ⇒  خطأ_اسم: الاسم 'كمل' غير معرف
استمرار ⇒  خطأ_اسم: الاسم 'استمرار' غير معرف
```

**The general rule**: every built-in name in Alif is Arabic, and a literal translation
from English usually is not a name. The error you get is the generic `خطأ_اسم` — it
names what you wrote, not what exists. So when you need a built-in, ask or look it up
rather than guess: a wrong guess and a wrong name produce the same message.

## 8. `^` is power, not `**`

Exponentiation is `^`:

```alif
اطبع(2 ^ 10)
```
```
1024
```

`**` is not an operator, and there is no `قوة` function and no `اس` keyword:

```
اطبع(2 ** 10)     ⇒  خطأ_نسق: … العمود 8: خطأ في النسق
اطبع(قوة(2, 10))  ⇒  خطأ_اسم: الاسم 'قوة' غير معرف
اطبع(2 اس 10)     ⇒  خطأ_نسق: … العمود 8: خطأ في النسق
```

Two different failures for the same wrong guess: `**` is a syntax error, `قوة` is an
unknown name. Neither message mentions `^`.

## 9. `خلل الخطأ` catches everything — `خطأ_نظام` catches almost nothing

```alif
حاول:
	اطبع(غير_معرف)
خلل خطأ_نظام ك خ:
	اطبع("خطأ_نظام مسكه")
خلل الخطأ ك خ:
	اطبع("مسكه خلل الخطأ")
```
```
مسكه خلل الخطأ
```

The `خطأ_نظام` handler never runs. That is the whole trap: the name reads like "any
error from the system", so it looks like a safety net, and it is not one.

| raised | `خلل خطأ_نظام` catches it? | `خلل الخطأ` catches it? |
|---|---|---|
| `خطأ_اسم` (unknown name) | **no** | yes |
| `خطأ_اثناء_التشغيل` (dict changed during iteration) | **no** | yes |

`خطأ_اسم`, `خطأ_اثناء_التشغيل` and `خطأ_نظام` are **siblings under `الخطأ`**, not a
chain. `خطأ_نظام` is the narrow internal-error type (`SystemError`), not a parent.

**A handler that never fires is worse than a wrong message**: the program keeps running
with nothing caught, and fails later somewhere unrelated to the cause.

**What to write**: `خلل الخطأ` if you want to catch anything. If you want one kind,
name it: `خلل (خطأ_اسم, خطأ_اثناء_التشغيل) ك خ:`.

## Quick reference

| You want | Write |
|---|---|
| print | `اطبع(...)` |
| a block | indentation, tabs or spaces, consistent |
| loop over a range | `لكل س في مدى(1, 11):` |
| catch any error | `خلل الخطأ` — `خطأ_نظام` catches almost nothing |
| break out of a loop | `توقف` — not `اكسر` |
| skip to the next iteration | `استمر` — not `كمل` or `استمرار` |
| if / else | `إذا ...:` / `وإلا:` |
| function | `دالة اسم(بارام):` … `ارجع` |
| class | `صنف اسم:` … `دالة اسم(نفسي, ...):` |
| string split | `نص.افصل(" ")` |
| substring search | `نص.اوجد("كلمة")` — returns the position |
| count occurrences | `نص.كم("حرف")` |
| length | `طول(س)` |
| to string | `نص(عدد)` |
| dictionary literal | `{"مفتاح": 1}` — `{}` is an empty one |
| power | `^` — not `**`, not `قوة` |
| division | `\` (float result) |
| floor division | `\*` |
| remainder | `\\` (sign of the divisor) |
| open a file | `تبادل.افتح("ملف.txt", "ق")` then `.اقرا()` and `.اغلق()` |

## Verified against the current binary

Every error message above was produced by running the snippet on this binary. One
reported trap did **not** reproduce: blank lines inside a class body parse correctly in
all four positions tested. It is recorded here rather than silently dropped, because if
it comes back it should come back as a known defect, not as folklore.

The error messages in items 1, 4 and 5 were re-taken from the current binary: it now
prints the file, the line, the column, the source line and a caret under the position,
instead of the raw tuple older copies of this file showed.

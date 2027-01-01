# Syntax notes: the six things that stop you in the first hour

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
خطأ_نسق: ('خطأ في النسق', ('t.alif', 1, 1, 'i = 5\n', 1, 2))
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

## 3. `%` does not exist

`%` is a syntax error. Division is `\`, and it produces a float:

```alif
اطبع(7 \ 3)
```

```
2.3333333333333335
```

For a remainder you have to compute it: `س - (س \ ع) * ع`. There is no remainder
operator.

## 4. `ك` is reserved

`ك` is a keyword, so it cannot be a variable name:

```alif
ك = 5
```

```
خطأ_نسق: ('خطأ في النسق', ('t.alif', 1, 1, 'ك = 5\n', 1, 2))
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
خطأ_نسق: ('خطأ في النسق', ('t.alif', 1, 1, 'عدّ = {}\n', 1, 2))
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

## Quick reference

| You want | Write |
|---|---|
| print | `اطبع(...)` |
| a block | indentation, tabs or spaces, consistent |
| loop over a range | `لكل س في مدى(1, 11):` |
| if / else | `إذا ...:` / `وإلا:` |
| function | `دالة اسم(بارام):` … `ارجع` |
| class | `صنف اسم:` … `دالة اسم(نفسي, ...):` |
| string split | `نص.افصل(" ")` |
| substring search | `نص.اوجد("كلمة")` — returns the position |
| count occurrences | `نص.كم("حرف")` |
| length | `طول(س)` |
| to string | `نص(عدد)` |
| dictionary literal | `{"مفتاح": 1}` — `{}` is an empty one |
| division | `\` (float result) |
| open a file | `تبادل.افتح("ملف.txt", "ق")` then `.اقرا()` and `.اغلق()` |

## Verified against the current binary

Every error message above was produced by running the snippet. One reported trap did
**not** reproduce: blank lines inside a class body parse correctly in all four positions
tested. It is recorded here rather than silently dropped, because if it comes back it
should come back as a known defect, not as folklore.

# The mode string `افتح(path, mode)` accepts

Read from the parser in `source/Modules/_io/_IOModule.cpp` (the `switch` over the mode string, lines
60-115) and measured by `tests/conformance/objio21_mode_grammar.alif`, which runs every case below
against both builds and prints what each one does. Both builds agree on all of it.

## The letters

| Arabic | Latin | meaning |
|---|---|---|
| ض | a | append (إضافة) |
| ق | r | read (قراءة) |
| ك | w | write (كتابة) |
| ث | b | binary (ثنائي) |
| x | x | create, fail if it exists |
| + | + | update, both readable and writable |
| t | t | text |

The Arabic letters are the initials of the Arabic words: قراءة, كتابة, إضافة, ثنائي. ب is **not** a
letter - `افتح(path, "ب")` is خطأ_قيمة `مُدخل غير صحيح: 'ب'`. Binary is ث, so a binary read handle is
`"قث"` and a binary write handle is `"كث"`.

## The rules

- Exactly one of x / ق(r) / ك(w) / ض(a) is required. The parser builds the raw mode from the flags it
  saw, and if none was seen the raw mode is the empty string; the FileIO layer then takes its
  bad-mode branch, whose error message is commented out in the source, so the user gets خطأ_نظام
  "قام بالإرجاع بدون ضبط خطأ" instead of a value error. Measured: `"ث"` alone, `"+"` alone and `""`
  all take this path.
- Order does not matter: `"قث"` and `"ثق"` both open.
- A repeated letter is rejected: `"قق"` is خطأ_قيمة `مُدخل غير صحيح: 'قق'`.
- An unknown letter is rejected: `"قz"` is خطأ_قيمة `مُدخل غير صحيح: 'قz'`.
- Text and binary together is rejected: `"قثت"` is خطأ_قيمة `مُدخل غير صحيح: 'قثت'`.
- Latin mode strings are accepted as they are: `"rb"` and `"r+b"` open.

## What a binary handle does today

Pinned by `tests/conformance/objio18_binary_handle.alif` and `objio20_binary_write.alif`:

- Reading: every `اقرا(N)` on a binary handle returns عدم, the first read included, with no error,
  even though the same file read as text returns its content. `اقرا_سطر` on a binary handle raises
  خطأ_نظام_تشغيل ("اقرا() يجب أن تقوم بإرجاع كائن من نوع ثمانيات, وليس 'عدم'").
- Writing: **data loss.** `افتح(path, "كث")` creates or truncates the file to zero bytes, then `اكتب` of a bytes
  object returns without writing anything and without raising. A fresh file and a file that already
  held five bytes both end up empty. The truncation is the open, not the write. This is not an inert
  missing feature: a user who opens a file to write, writes, and closes has lost its contents and got
  no error at any point.
- The object opened with `"قث"` is a `تبادل.قارئ_مخزن` and has no `اكتب` attribute at all, so a
  write attempt on it is خطأ_صفة, not a read-only error.

# Reference defect: `د.اسحب(مفتاح)` with no default

A dict pop on a key that is not there should raise خطأ_مفتاح. In this language it raises خطأ_نظام
instead, and the message it prints is about an internal function object, not about the missing key.

## The program

```
د = {"ا": 1}
حاول:
	د.اسحب("غائب")
خلل خطأ_مفتاح ك خ:
	اطبع("خطأ_مفتاح")
خلل خطأ_نظام ك خ:
	اطبع("خطأ_نظام")
```

## Measured

Both builds print `خطأ_نظام`:

- reference binary, md5 164af019, built from d4d5688c
- shipped build, md5 57781a7c, tree 896e9028

So this is a defect of the language, not a divergence between the two builds. Uncaught, the same call
prints:

```
خطأ_نظام: <كائن معرف_وظيفة في 0x55b069b84508> قام بالإرجاع بدون ضبط خطأ
```

which is the caller reporting that a function returned failure without setting an exception, and
printing the function object on the way. The C++ `alifDict_pop` path leaves the error indicator empty,
so the user gets a runtime error naming an internal function and a heap address instead of a key error.

## Why there is no conformance program beside this

The uncaught message carries a heap address that changes every run, so a pinned `.expected` would be
flaky by construction, and the caught form would pin خطأ_نظام as if it were the contract. The test to
add is the one that only passes after a fix: pop on a missing key with no default raises خطأ_مفتاح, and
pop with a default returns the default.

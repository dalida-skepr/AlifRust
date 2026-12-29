# What the missing `__eq__` costs, measured

`dunder01_operators.alif` pins that the language never calls `__eq__`. The question is how far that
reaches, so each ordinary thing a user would write was run against the shipped build.

| case | program | result | what the user sees |
|---|---|---|---|
| `==` between two instances | `ا == ب` where both hold `ق = 1` and `__eq__` compares `ق` | `خطأ` | silently wrong: identity compared where value was meant |
| identity | `ا == ا` | `صح` | right, for the wrong reason |
| `in` on a list of instances | `ب في [ا]` | `خطأ` | silently wrong, same cause |
| dict with an instance as key | `{ا: 7}` | `خطأ_نوع: نوع غير قابل للترميز التجزيئي` | loud: user classes are unhashable |
| set with an instance as a member | `مميزة([ا])` | `خطأ_نوع: نوع غير قابل للترميز التجزيئي` | loud, same cause |
| remove-by-value | none | the language has no such method: lists expose `ادرج`, `اضف`, `اطل`, `اسحب`, `رتب` | nothing to break |

So the gap is two silent cases and two loud ones. The silent pair is the dangerous half: `==` and list
membership compare identity for user objects and say nothing, which is the shape where a user writes
a comparison, gets a plausible answer and never learns it was the wrong question.

The loud pair is the good news, and it is also why the set family is safer than its audit first
claimed: an instance cannot enter a set or a dict at all, so `set_lookKey`'s comparison path cannot
run user code, and the table-move re-check has no reachable trigger from a program. It is dead by the
language, like `alifTuple_getItem` is dead by the compiler.

Programs to pin, one per case, for the corpus lane: `==` between two equal-valued instances, `in` on a
list of instances, `!=` between them, and a dict or set built from an instance as a negative test
(the loud ones are worth pinning too, because a future hashable user type would change them from an
error into a silent difference).

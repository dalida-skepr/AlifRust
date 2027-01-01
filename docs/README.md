# Alif (ألف)

Alif is a programming language whose keywords and identifiers are written in Arabic.
The syntax is Python-like: indentation defines blocks, and the vocabulary is Arabic.

```alif
اطبع("مرحبا بالعالم")
```

## Who it is for

People who write Arabic and would rather read and write code in Arabic than in English.
The language is not a translation layer over another runtime that you have to install
separately: the `alif` binary runs your program directly.

## Run your first program in three steps

**1. Get the `alif` binary and its `library` directory.**

They must sit side by side. `library/` is not optional: without it the binary cannot
start at all, even for a program that imports nothing.

```
alif          <- the binary
library/      <- must be a sibling of the binary
```

**2. Write `hello.alif`.**

```alif
اطبع("مرحبا بالعالم")
```

**3. Run it.**

```sh
bin/alif hello.alif
```

```
مرحبا بالعالم
```

That is the whole setup. No environment variables, no path configuration.

## Where to go next

- **[GETTING-STARTED.md](GETTING-STARTED.md)** — unpacking a release, the `library/`
  requirement in detail, importing from the standard library, and what the error looks
  like when `library/` is in the wrong place.
- **[SYNTAX-NOTES.md](SYNTAX-NOTES.md)** — the six things that trip people up in the
  first hour. Read this before writing anything longer than a few lines.
- **[examples/](examples/)** — eight small programs, each one run and verified against
  the current binary.

## Command line

| Flag | Long form | Meaning |
|---|---|---|
| `-م` | `--مساعدة` | print help |
| `-ن` | `--نسخة` | print version |
| `-ك` | — | run a library |
| `-` | — | read the program from standard input |

A bare file name runs that file. Anything after it is passed to the program as
`النظام.مدخلات_التشغيل[1:]`.

## Status

Version `0.1.0`. The language is under active development, so expect gaps. Anything in
this documentation was verified by running it; where something does not work, it is
recorded as a defect rather than left out.

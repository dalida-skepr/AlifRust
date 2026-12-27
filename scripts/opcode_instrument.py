#!/usr/bin/env python3
"""Apply or revert the two env-gated measurement hooks the opcode map needs.

Both hooks are off unless their environment variable is set, so a build carrying
them behaves exactly like a clean one when neither variable is present:

  ALIF_OPCODE_DUMP=1   the code-object constructor prints every instruction of
                       every code object it builds, before quickening:
                       `ALIFDUMP <filename> <opcode> <index> <code name>`
  ALIF_OPCODE_COUNT=1  DISPATCH() counts opcodes and prints `OPTICK <id> <count>`
                       for each one at exit

Usage:
  python3 scripts/opcode_instrument.py --apply     # patch the two files
  python3 scripts/opcode_instrument.py --revert    # restore them from git
  python3 scripts/opcode_instrument.py --status

After --apply, build the reference binary and keep it apart from the shipped one:

  cd linuxBuild && rm -f build/obj/Alif/alif.o \\
      build/obj/AlifCore/Objects/AlifParser.o \\
      build/obj/AlifCore/Objects/AlifEval.o \\
      build/obj/AlifCore/Objects/CodeObject.o build/alif \\
      && make release -j2 && cp build/alif build/alif-cpp-count

Then run scripts/opcode_coverage.py against build/alif-cpp-count, and --revert
and rebuild before committing anything.
"""
import argparse
import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..'))
MACROS = 'source/AlifCore/Include/Main/AlifEvalMacros.h'
EVAL = 'source/AlifCore/Objects/AlifEval.cpp'
CODE = 'source/AlifCore/Objects/CodeObject.cpp'

MACROS_OLD = """ // 109
#define DISPATCH() \\
    { \\
        NEXTOPARG(); \\
        PRE_DISPATCH_GOTO(); \\
        DISPATCH_GOTO(); \\
    }"""

MACROS_NEW = """ // 109
void _alifOpcodeTick(uint8_t _op); /* conformance instrumentation */
#define DISPATCH() \\
    { \\
        NEXTOPARG(); \\
        _alifOpcodeTick(opcode); \\
        PRE_DISPATCH_GOTO(); \\
        DISPATCH_GOTO(); \\
    }"""

SAME_OLD = """        opcode = nextInstr->op.code; \\
        PRE_DISPATCH_GOTO(); \\"""

SAME_NEW = """        opcode = nextInstr->op.code; \\
        _alifOpcodeTick(opcode); \\
        PRE_DISPATCH_GOTO(); \\"""

EVAL_ANCHOR = "AlifObject* ALIF_HOT_FUNCTION alifEval_evalFrameDefault("

EVAL_DEFS = '''#include <cstdlib>
#include <cstdio>
static unsigned long _alifOpcodeTicks[256];
static int _alifOpcodeCountOn = -1;
static void _alifDumpOpcodeTicks(void) {
    for (int i = 0; i < 256; i++) {
        if (_alifOpcodeTicks[i]) {
            fprintf(stderr, "OPTICK %d %lu\\n", i, _alifOpcodeTicks[i]);
        }
    }
}
void _alifOpcodeTick(uint8_t _op) {
    if (_alifOpcodeCountOn < 0) {
        const char* e = getenv("ALIF_OPCODE_COUNT");
        _alifOpcodeCountOn = (e != nullptr && e[0] == '1') ? 1 : 0;
        if (_alifOpcodeCountOn) {
            atexit(_alifDumpOpcodeTicks);
        }
    }
    if (_alifOpcodeCountOn) {
        _alifOpcodeTicks[_op]++;
    }
}

'''

CODE_OLD = """	_co->firstTraceable = entryPoint;
	_alifCode_quicken(ALIFCODE_CODE(_co), ALIF_SIZE(_co), _co->consts,"""

CODE_NEW = """	_co->firstTraceable = entryPoint;
	if (getenv("ALIF_OPCODE_DUMP") != nullptr) { /* conformance instrumentation */
		const char* _fn = "?";
		const char* _nm = "?";
		if (_co->filename != nullptr) {
			const char* _s = alifUStr_asUTF8(_co->filename);
			if (_s != nullptr) {
				_fn = _s;
			}
		}
		if (_co->name != nullptr) {
			const char* _s2 = alifUStr_asUTF8(_co->name);
			if (_s2 != nullptr) {
				_nm = _s2;
			}
		}
		for (AlifIntT _i = 0; _i < ALIF_SIZE(_co); _i++) {
			fprintf(stderr, "ALIFDUMP\\t%s\\t%d\\t%d\\t%s\\n", _fn,
				(int)ALIFCODE_CODE(_co)[_i].op.code, (int)_i, _nm);
		}
	}
	_alifCode_quicken(ALIFCODE_CODE(_co), ALIF_SIZE(_co), _co->consts,"""


def path(rel):
    return os.path.join(ROOT, rel)


def applied():
    macros = open(path(MACROS), encoding='utf-8').read()
    code = open(path(CODE), encoding='utf-8').read()
    return '_alifOpcodeTick' in macros and 'ALIF_OPCODE_DUMP' in code


def apply():
    if applied():
        print('already applied')
        return 0
    for rel, old, new in ((MACROS, MACROS_OLD, MACROS_NEW), (MACROS, SAME_OLD, SAME_NEW),
                          (CODE, CODE_OLD, CODE_NEW)):
        text = open(path(rel), encoding='utf-8').read()
        if old not in text:
            print('anchor missing in %s' % rel)
            return 1
        open(path(rel), 'w', encoding='utf-8').write(text.replace(old, new, 1))
    text = open(path(EVAL), encoding='utf-8').read()
    if EVAL_ANCHOR not in text:
        print('anchor missing in %s' % EVAL)
        return 1
    open(path(EVAL), 'w', encoding='utf-8').write(
        text.replace(EVAL_ANCHOR, EVAL_DEFS + EVAL_ANCHOR, 1))
    print('applied')
    return 0


def revert():
    r = subprocess.run(['git', 'checkout', '--', MACROS, EVAL, CODE], cwd=ROOT)
    print('reverted' if r.returncode == 0 else 'revert failed')
    return r.returncode


def main():
    ap = argparse.ArgumentParser()
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument('--apply', action='store_true')
    g.add_argument('--revert', action='store_true')
    g.add_argument('--status', action='store_true')
    args = ap.parse_args()
    if args.apply:
        return apply()
    if args.revert:
        return revert()
    print('applied' if applied() else 'clean')
    return 0


if __name__ == '__main__':
    sys.exit(main())

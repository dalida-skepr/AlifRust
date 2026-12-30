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

CODE_OLD = """	void alifRustC_code_quicken(void* _co) {
		AlifCodeObject* co = (AlifCodeObject*)_co;
		AlifInterpreter* interp = _alifInterpreter_get();"""

CODE_NEW = """	void alifRustC_code_quicken(void* _co) {
		AlifCodeObject* co = (AlifCodeObject*)_co;
		if (getenv("ALIF_OPCODE_DUMP") != nullptr) { /* conformance instrumentation */
			const char* _fn = "?";
			const char* _nm = "?";
			if (co->filename != nullptr) {
				const char* _s = alifUStr_asUTF8(co->filename);
				if (_s != nullptr) {
					_fn = _s;
				}
			}
			if (co->name != nullptr) {
				const char* _s2 = alifUStr_asUTF8(co->name);
				if (_s2 != nullptr) {
					_nm = _s2;
				}
			}
			for (AlifIntT _i = 0; _i < ALIF_SIZE(co); _i++) {
				fprintf(stderr, "ALIFDUMP\\t%s\\t%d\\t%d\\t%s\\n", _fn,
					(int)ALIFCODE_CODE(co)[_i].op.code, (int)_i, _nm);
			}
		}
		AlifInterpreter* interp = _alifInterpreter_get();"""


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


def evalLoopGone():
    """True when the C++ frame-default loop is no longer in the tree.

    The loop was replaced by the Rust one; the file is still here, the function is
    not. The DISPATCH tick and the OPTICK histogram were hooks into that loop, so
    with no loop they measure nothing, and patching them fails on a missing anchor
    rather than on anything real."""
    text = open(path(EVAL), encoding='utf-8').read()
    return EVAL_ANCHOR not in text


def applied():
    code = open(path(CODE), encoding='utf-8').read()
    if 'ALIF_OPCODE_DUMP' not in code:
        return False
    if evalLoopGone():
        return True
    macros = open(path(MACROS), encoding='utf-8').read()
    return '_alifOpcodeTick' in macros


def apply():
    if applied():
        print('already applied')
        return 0
    if evalLoopGone():
        # Only the dump hook. The constructor itself is Rust now (alifRustCode_initCode),
        # so the dump lives in alifRustC_code_quicken, the C++ function that Rust calls
        # for every new code object at the same point the old hook ran: before quickening,
        # with the raw opcodes still in place. The count hook measured the C++ loop, which
        # is gone.
        text = open(path(CODE), encoding='utf-8').read()
        if CODE_OLD not in text:
            print('anchor missing in %s' % CODE)
            return 1
        open(path(CODE), 'w', encoding='utf-8').write(text.replace(CODE_OLD, CODE_NEW, 1))
        print('applied (dump only: the C++ eval loop is gone, so the count hook has '
              'nothing to count)')
        return 0
    for rel, old, new in ((MACROS, MACROS_OLD, MACROS_NEW), (MACROS, SAME_OLD, SAME_NEW),
                          (CODE, CODE_OLD, CODE_NEW)):
        text = open(path(rel), encoding='utf-8').read()
        if old not in text:
            print('anchor missing in %s' % rel)
            return 1
        open(path(rel), 'w', encoding='utf-8').write(text.replace(old, new, 1))
    # الخطاف في المترجم وحده: ALIF_OPCODE_DUMP في CodeObject.cpp. أما حقن عدّاد
    # داخل حلقة التقييم ++C فقد مات مع الحلقة نفسها (3e369395)، وطلبه كان يجعل
    # الفحص يفشل بـ«anchor missing» على ملف لم يبق فيه ما يُحقن. حلقة رست تُقارن
    # من المصدر (أذرع evalLoop.rs) لا تُحقن.
    if not evalLoopGone():
        text = open(path(EVAL), encoding='utf-8').read()
        if EVAL_ANCHOR not in text:
            print('anchor missing in %s' % EVAL)
            return 1
        open(path(EVAL), 'w', encoding='utf-8').write(
            text.replace(EVAL_ANCHOR, EVAL_DEFS + EVAL_ANCHOR, 1))
    print('applied (compiler dump hook only: the C++ eval loop is gone)' if evalLoopGone() else 'applied')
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
    state = 'applied' if applied() else 'clean'
    if evalLoopGone():
        state += ' (dump hook only: the C++ eval loop is gone)'
    print(state)
    return 0


if __name__ == '__main__':
    sys.exit(main())

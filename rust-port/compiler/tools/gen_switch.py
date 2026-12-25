#!/usr/bin/env python3
"""Emit compiler_switch.cpp: the 29 exported AlifCompile.cpp symbols, defined with
their original C++ signatures and forwarded to the Rust crate.

Usage: python3 tools/gen_switch.py
Writes ../compiler_switch.cpp (next to the crate).
"""
import os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = '/workspace/alif/source/AlifCore/Include'
OUT = os.path.join(HERE, '..', 'compiler_switch.cpp')

HDRS = ['Core/AlifCore_Compile.h', 'Core/AlifCore_SymTable.h', 'Main/AlifCompile.h']
# every symbol AlifCompile.o exports, taken from nm on the built object
WANT = ['_alifAST_compile', '_alifCompiler_error', '_alifCompile_scopeType',
        '_alifCompiler_addConst', '_alifCompiler_metadata', '_alifCompiler_qualname',
        '_alifCompiler_symTable', '_alifCompiler_exitScope', '_alifCompiler_lookupArg',
        '_alifCompiler_popFBlock', '_alifCompiler_topFBlock', '_alifCompile_astOptimize',
        '_alifCompiler_dictAddObj', '_alifCompiler_enterScope', '_alifCompiler_getRefType',
        '_alifCompiler_pushFBlock', '_alifCompiler_maybeMangle', '_alifCompiler_instrSequence',
        '_alifCompiler_lookupCellVar', '_alifCompiler_resolveNameOp', '_alifCompiler_symTableEntry',
        '_alifCompiler_isInInlinedComp', '_alifCompiler_optimizationLevel',
        '_alifCompiler_constCacheMergeOne', '_alifCompiler_optimizeAndAssemble',
        '_alifCompiler_staticAttributesTuple', '_alifCompiler_maybeAddStaticAttributeToClass',
        '_alifCompiler_tweakInlinedComprehensionScopes',
        '_alifCompiler_revertInlinedComprehensionScopes']


def split_params(args):
    out, depth, cur = [], 0, ''
    for ch in args:
        if ch == '(':
            depth += 1
        elif ch == ')':
            depth -= 1
        if ch == ',' and depth == 0:
            out.append(cur.strip()); cur = ''
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return out


def decls():
    found = {}
    for h in HDRS:
        path = os.path.join(SRC, h)
        if not os.path.exists(path):
            continue
        text = open(path, errors='ignore').read()
        text = re.sub(r'\(\s*\n\s*', '(', text)
        text = re.sub(r',\s*\n\s*', ', ', text)
        for m in re.finditer(r'^\s*([A-Za-z_][\w\s\*]*?)\b(_?alif[A-Za-z_]\w*)\s*\(([^;{]*?)\)\s*;', text, re.M):
            ret, name, args = m.group(1).strip(), m.group(2), m.group(3).strip()
            if name in found:
                continue
            found[name] = (ret, [] if (not args or args == 'void') else split_params(args))
        for m in re.finditer(r'ALIFAPI_FUNC\(([^)]*)\)\s*(_?alif[A-Za-z_]\w*)\s*\(([^;{]*?)\)\s*;', text, re.M):
            ret, name, args = m.group(1).strip(), m.group(2), m.group(3).strip()
            if name in found:
                continue
            found[name] = (ret, [] if (not args or args == 'void') else split_params(args))
    return found


def rust_type(ty):
    t = ty.replace(' ', '')
    if t in ('AlifIntT', 'int'):
        return 'i32'
    if t == 'AlifSizeT':
        return 'i64'
    if t in ('Location', 'AlifSourceLocation'):
        return 'AlifSourceLocation'
    if t == 'AlifJumpTargetLabel':
        return 'AlifJumpTargetLabel'
    if t in ('AlifCompileFBlockType', 'AlifCompileOpType', 'AlifCompilerOpType'):
        return 'i32'
    if t == 'char*' or t == 'constchar*':
        return '*const u8'
    return '*mut c_void'


def cpp_extern_type(ty):
    t = ty.replace(' ', '')
    if t in ('AlifIntT', 'int'):
        return 'int'
    if t == 'AlifSizeT':
        return 'long long'
    if t in ('Location', 'AlifSourceLocation'):
        return 'AlifSourceLocation'
    if t == 'AlifJumpTargetLabel':
        return 'AlifJumpTargetLabel'
    if t in ('AlifCompileFBlockType', 'AlifCompileOpType', 'AlifCompilerOpType'):
        return 'int'
    if t in ('char*', 'constchar*'):
        return 'const uint8_t*'
    return 'void*'


def cpp_arg(ty, nm):
    t = ty.replace(' ', '')
    if t in ('AlifIntT', 'int', 'AlifSizeT'):
        return nm
    if t in ('Location', 'AlifSourceLocation', 'AlifJumpTargetLabel'):
        return nm
    if t in ('AlifCompileFBlockType', 'AlifCompileOpType', 'AlifCompilerOpType'):
        return '(int)' + nm
    if t in ('char*', 'constchar*'):
        return '(const uint8_t*)' + nm
    return '(void*)' + nm


def rust_exports():
    names = set()
    for root, _dirs, files in os.walk(os.path.join(HERE, '..', 'src')):
        for f in files:
            if f.endswith('.rs'):
                t = open(os.path.join(root, f), errors='ignore').read()
                for m in re.finditer(r'extern "C" fn alifRustCompiler_(\w+)', t):
                    names.add(m.group(1))
    return names


RUST_EXPORTS = rust_exports()


def main():
    d = decls()
    keep = [w for w in WANT if w in RUST_EXPORTS]
    skipped = [w for w in WANT if w not in RUST_EXPORTS]
    print('staying in C++ (not exported by the crate):', skipped)
    WANT[:] = keep
    missing = [w for w in WANT if w not in d]
    if missing:
        print('no declaration for:', missing)
    out = ['// Generated by tools/gen_switch.py - the C++ entry points AlifCompile.cpp exported,',
           '// each forwarding to the Rust implementation. Built when USE_RUST_COMPILER=1.',
           '#include "alif.h"', '#include "AlifCore_Compile.h"', '#include "AlifCore_SymTable.h"',
           '#include "AlifCompile.h"', '#include <cstdint>', '#include <cstdio>', '#include <cstdlib>', '',
           'static int alifRustTrace_ = -1;',
           'static inline bool alifRustTraceOn_() {',
           '    if (alifRustTrace_ < 0) alifRustTrace_ = std::getenv("ALIF_RUST_TRACE") ? 1 : 0;',
           '    return alifRustTrace_ != 0;',
           '}',
           '#define ALIF_RUST_TRACE(name) do { if (alifRustTraceOn_()) std::fprintf(stderr, "[rust] %s\\n", name); } while (0)', '']
    for name in WANT:
        if name not in d:
            continue
        ret, params = d[name]
        parsed = []
        for i, p in enumerate(params):
            m = re.match(r'^(.*?[\w\*])\s+([A-Za-z_]\w*)$', p.strip())
            ty, nm = (m.group(1).strip(), m.group(2)) if m else (p.strip(), 'a%d' % i)
            parsed.append((ty, nm))
        eparams = ', '.join('%s %s' % (cpp_extern_type(ty), nm) for ty, nm in parsed)
        eret = 'void' if ret == 'void' else cpp_extern_type(ret)
        out.append('extern "C" %s alifRustCompiler_%s(%s);' % (eret, name, eparams))
        cargs = ', '.join(cpp_arg(ty, nm) for ty, nm in parsed)
        cparams = ', '.join('%s %s' % (ty, nm) for ty, nm in parsed)
        call = 'alifRustCompiler_%s(%s)' % (name, cargs)
        trace = '    ALIF_RUST_TRACE("%s");\n' % name
        if ret == 'void':
            body = trace + '    %s;' % call
        else:
            body = trace + '    return (%s)%s;' % (ret, call)
        out.append('%s %s(%s) {\n%s\n}\n' % (ret, name, cparams, body))
    open(OUT, 'w').write('\n'.join(out) + '\n')
    print('wrote', OUT, 'for', len([w for w in WANT if w in d]), 'symbols')


main()

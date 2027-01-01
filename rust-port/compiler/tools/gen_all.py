#!/usr/bin/env python3
"""Emit every translatable parser rule into one Rust file and compile it.

Usage: python3 gen_all.py [--keep]
Writes /tmp/all_rules.rs, compiles with rustc --emit=metadata, and prints an
error profile (class -> count) plus the distinct unresolved function names.
"""
import json, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
# Every input is resolved from this file's own location: the repo holds the C++
# source, so there is no reason to read another tree, and no reason for /tmp.
COMPILER = os.path.abspath(os.path.join(HERE, '..'))
RUSTPORT = os.path.abspath(os.path.join(COMPILER, '..'))
REPO = os.path.abspath(os.path.join(RUSTPORT, '..'))
GEN = os.path.join(COMPILER, '.gen')
CXX2RUST = os.path.join(RUSTPORT, 'parser', 'tools', 'cxx2rust.py')
SRC = os.path.join(REPO, 'source', 'AlifCore', 'Objects', 'AlifCompile.cpp')
PRELUDE = os.path.join(GEN, 'prelude.rs')
CONSTS = os.path.join(GEN, 'consts.rs')
OUT = os.path.join(GEN, 'all_rules.rs')
COMMITTED = os.path.join(COMPILER, 'src', 'rules.rs')
ENV = dict(os.environ)
_TOOLCHAIN = os.environ.get('ALIF_TOOLCHAIN', '/workspace/toolchain')
if os.path.isdir(os.path.join(_TOOLCHAIN, 'rustup')):
    ENV.update(PATH=os.path.join(_TOOLCHAIN, 'cargo', 'bin') + ':' + os.environ.get('PATH', ''),
               RUSTUP_HOME=os.path.join(_TOOLCHAIN, 'rustup'),
               CARGO_HOME=os.path.join(_TOOLCHAIN, 'cargo'))

import gen_shims
import gen_extra

EXTRAS = '''
extern "C" {
    fn alifRustP_stackOverflow(p: *mut AlifParser);
    fn alifRustP_errOccurred() -> AlifIntT;
    fn alifRustP_newGenericSeq(size: i64, astMem: *mut c_void) -> *mut c_void;
    fn alifRustP_seqSetUntyped(seq: *mut c_void, i: AlifIntT, v: *mut c_void);
    fn alifRustAST_nameOf(e: *mut c_void) -> *mut c_void;
    fn alifRustAST_callArgs(e: *mut c_void) -> *mut c_void;
    fn alifRustAST_callKeywords(e: *mut c_void) -> *mut c_void;
    fn alifRustP_raiseSyntax(p: *mut AlifParser, msg: *const u8) -> *mut c_void;
    fn alifRustP_raiseIndent(p: *mut AlifParser, msg: *const u8) -> *mut c_void;
    fn alifRustP_raiseInvalidTarget(p: *mut AlifParser, t: AlifIntT, e: *mut c_void) -> *mut c_void;
    fn alifRustP_raiseSyntax1(p: *mut AlifParser, msg: *const u8, n: AlifIntT) -> *mut c_void;
    fn alifRustP_raiseIndent1(p: *mut AlifParser, msg: *const u8, n: AlifIntT) -> *mut c_void;
    fn alifRustP_dummyName(p: *mut AlifParser) -> *mut c_void;
    fn alifRustP_alifTrue() -> *mut c_void;
    fn alifRustP_alifFalse() -> *mut c_void;
    fn alifRustP_alifNone() -> *mut c_void;
    fn alifRustAST_compKey(c: *mut c_void) -> *mut c_void;
    fn alifRustAST_compVal(c: *mut c_void) -> *mut c_void;
}
'''


HANDWRITTEN = '''
// Static helpers that live inside AlifCompile.cpp and therefore cannot be
// bridged. Ported by hand, line for line, from the C++ source.
#[inline]
unsafe fn dict_lookupArg(_dict: *mut c_void, _name: *mut c_void) -> AlifIntT {
    let v = alifRustC_alifDict_getItemWithError(_dict, _name);
    if v.is_null() {
        return ERROR;
    }
    alifRustC_alifLong_asLong(v)
}
'''


HANDWRITTEN += '''
// Static helper inside AlifCompile.cpp; ported by hand.
#[inline]
unsafe fn list2dict(_list: *mut c_void) -> *mut c_void {
    let dict = alifRustC_alifDict_new();
    if dict.is_null() { return core::ptr::null_mut(); }
    let n = alifRustC_alifList_size(_list);
    let mut i: i64 = 0;
    while i < n {
        let v = alifRustC_alifLong_fromSizeT(i);
        if v.is_null() {
            alifRustC_decref(dict);
            return core::ptr::null_mut();
        }
        let k = alifRustC_listGetItem(_list, i);
        if alifRustC_alifDict_setItem(dict, k, v) < 0 {
            alifRustC_decref(v);
            alifRustC_decref(dict);
            return core::ptr::null_mut();
        }
        alifRustC_decref(v);
        i += 1;
    }
    dict
}

#[inline]
unsafe fn dict_byType(_src: *mut c_void, _scopeType: AlifIntT, _flag: AlifIntT, _offset: i64) -> *mut c_void {
    let mut i = _offset;
    let dest = alifRustC_alifDict_new();
    if dest.is_null() { return core::ptr::null_mut(); }
    let sortedKeys = alifRustC_alifDict_keys(_src);
    if sortedKeys.is_null() {
        alifRustC_decref(dest);
        return core::ptr::null_mut();
    }
    if alifRustC_alifList_sort(sortedKeys) != 0 {
        alifRustC_decref(sortedKeys);
        alifRustC_decref(dest);
        return core::ptr::null_mut();
    }
    let numKeys = alifRustC_listGetSize(sortedKeys);
    let mut keyI: i64 = 0;
    while keyI < numKeys {
        let k = alifRustC_listGetItem(sortedKeys, keyI);
        let v = alifRustC_alifDict_getItemWithError(_src, k);
        if v.is_null() {
            if alifRustC_alifErr_occurred().is_null() {
                alifRustC_alifErr_setObject(_alifExcKeyError_, k);
            }
            alifRustC_decref(sortedKeys);
            alifRustC_decref(dest);
            return core::ptr::null_mut();
        }
        let vi = alifRustC_alifLong_asLong(v);
        if vi == -1 && !alifRustC_alifErr_occurred().is_null() {
            alifRustC_decref(sortedKeys);
            alifRustC_decref(dest);
            return core::ptr::null_mut();
        }
        if alifRustC_symbolToScope(vi as i64) == _scopeType || (vi as i64 & _flag as i64) != 0 {
            let item = alifRustC_alifLong_fromSizeT(i);
            if item.is_null() {
                alifRustC_decref(sortedKeys);
                alifRustC_decref(dest);
                return core::ptr::null_mut();
            }
            i += 1;
            if alifRustC_alifDict_setItem(dest, k, item) < 0 {
                alifRustC_decref(sortedKeys);
                alifRustC_decref(item);
                alifRustC_decref(dest);
                return core::ptr::null_mut();
            }
            alifRustC_decref(item);
        }
        keyI += 1;
    }
    alifRustC_decref(sortedKeys);
    dest
}
'''


EXTRA_FUNCS = ['const_cacheInsert', 'merge_constsRecursive', 'optimizeAndAssemble_codeUnit']
EXTRA_SIG = {'_alifCompiler_tweakInlinedComprehensionScopes': 'AlifCompiler* _c, Location _loc, AlifSTEntryObject* _entry, AlifCompilerInlinedComprehensionState* _state',
             '_alifCompiler_pushFBlock': 'AlifCompiler* _c, Location _loc, AlifCompileFBlockType _t, AlifJumpTargetLabel _blockLabel, AlifJumpTargetLabel _exit, void* _datum',
             '_alifCompiler_popFBlock': 'AlifCompiler* _c, AlifCompileFBlockType _t, AlifJumpTargetLabel _blockLabel',
             'const_cacheInsert': 'AlifObject* _constCache, AlifObject* _o, bool _recursive',
             'merge_constsRecursive': 'AlifObject* _constCache, AlifObject* _o',
             'optimizeAndAssemble_codeUnit': 'CompilerUnit* u, AlifObject* const_cache, AlifIntT _codeFlags, AlifObject* filename'}


def rule_names():
    src = open(SRC).read()
    return re.findall(r'^(?:static\s+)?[\w\s\*]+?\b(\w+)\s*\([^;{]*?\b(?:AlifCompiler\s*\*\s*_c|CompilerUnit\s*\*\s*_u)\b[^;{]*?\)\s*\{', src, re.M)


SIG = {}


RET = {}


def signatures():
    src = open(SRC).read()
    out = {}
    for m in re.finditer(r'^(?:static\s+)?([\w\s\*]+?)\b(\w+)\s*\(([^;{]*?)\)\s*\{', src, re.M):
        out[m.group(2)] = m.group(3)
        RET[m.group(2)] = m.group(1).strip()
    return out


def rust_ret(name):
    """Rust return type for a translated function, from its C return type."""
    r = RET.get(name, '').replace('static', '').strip()
    if r in ('void', ''):
        return None
    if r in ('AlifIntT', 'int'):
        return 'i32'
    if r == 'AlifSizeT':
        return 'i64'
    return '*mut c_void'


def rust_params(sig):
    """Map a C++ parameter list to Rust (name, type) pairs."""
    if not sig.strip() or sig.strip() == 'void':
        return []
    parts, depth, cur = [], 0, ''
    for ch in sig:
        if ch == '(':
            depth += 1
        elif ch == ')':
            depth -= 1
        if ch == ',' and depth == 0:
            parts.append(cur.strip()); cur = ''
        else:
            cur += ch
    if cur.strip():
        parts.append(cur.strip())
    out = []
    for i, p in enumerate(parts):
        m = re.match(r'^(.*?[\w\*])\s+([A-Za-z_]\w*)$', p.strip())
        if m:
            ty, nm = m.group(1).strip(), m.group(2)
        else:
            ty, nm = p.strip(), f'a{i}'
        if ty.replace(' ', '') in ('AlifIntT', 'int'):
            out.append((nm, 'i32'))
        elif ty.replace(' ', '') == 'bool':
            out.append((nm, 'bool'))
        elif ty.replace(' ', '') == 'AlifSizeT*':
            out.append((nm, '*mut i64'))
        elif ty.replace(' ', '') == 'AlifSizeT':
            out.append((nm, 'i64'))
        elif ty.replace(' ', '') in ('AlifCompileFBlockType', 'AlifCompileOpType'):
            out.append((nm, 'i32'))
        elif ty.replace(' ', '') in ('Location', 'AlifSourceLocation'):
            out.append((nm, 'AlifSourceLocation'))
        elif ty.replace(' ', '') == 'AlifJumpTargetLabel':
            out.append((nm, 'AlifJumpTargetLabel'))
        elif ty.replace(' ', '') == 'AlifCompileCodeUnitMetadata*':
            out.append((nm, '*mut AlifCompileCodeUnitMetadata'))
        elif ty.replace(' ', '') == 'AlifCompilerFlags*':
            out.append((nm, '*mut AlifCompilerFlags'))
        elif ty.replace(' ', '') == 'AlifCompilerOpType*':
            out.append((nm, '*mut AlifCompilerOpType'))
        elif ty.replace(' ', '') == 'AlifCompilerInlinedComprehensionState*':
            out.append((nm, '*mut AlifCompilerInlinedComprehensionState'))
        else:
            out.append((nm, '*mut c_void'))
    return out


def _fix_err_format(text):
    """alifErr_format is variadic: route each call to a fixed-arity bridge."""
    def repl(m):
        exc, fmt, rest = m.group(1), m.group(2), m.group(3)
        args = [a.strip() for a in rest.split(',') if a.strip()]
        fmt_c = fmt[:-1] + '\\0".as_ptr() as *const u8'
        return 'alifRustC_errFormat%d(%s,%s,%s)' % (len(args), exc, fmt_c, ','.join(args))
    return re.sub(r'alifErr_format\(([^,]+),("(?:[^"\\]|\\.)*"),([^;]*)\)', repl, text)


def _err_format_pass(text):
    """alifErr_format is variadic: route each call to a fixed-arity bridge."""
    def repl(m):
        exc, fmt, rest = m.group(1), m.group(2), m.group(3)
        args = [a.strip() for a in rest.split(',') if a.strip()]
        fmt_c = fmt[:-1] + '\\0".as_ptr() as *const u8'
        return 'alifRustC_errFormat%d(%s,%s,%s)' % (len(args), exc, fmt_c, ','.join(args))
    return re.sub(r'alifErr_format\(([^,]+),("(?:[^"\\]|\\.)*"),([^;]*)\)', repl, text)


def wrap_goto(body):
    """C `goto label; ... label:` -> one-shot loop plus the label's code after it.

    AlifCompile.cpp uses this shape for cleanup tails (`goto finally`, `goto error`).
    Everything before the label runs inside `'done: loop { }`; breaking out of the
    loop lands exactly where the label's code starts, which is also where plain
    fallthrough lands, so both paths behave like the C original.
    """
    if "break 'done;" not in body:
        return body
    lines = body.split('\n')
    idx = [i for i, l in enumerate(lines)
           if re.match(r'^\s*[A-Za-z_]\w* : ', l) or l.strip() == '// done:']
    if len(idx) != 1:
        return body
    i = idx[0]
    pre = ['    ' + l if l.strip() else l for l in lines[:i]]
    # Variables declared before the label are used after it (the C code relies on
    # function scope), so hoist the declarations and keep the assignments in place.
    hoisted = []
    for k, l in enumerate(pre):
        m = re.match(r'^(\s*)let mut (\w+) = (.*);$', l)
        if not m:
            continue
        ind, name, expr = m.group(1), m.group(2), m.group(3)
        zero = 'core::ptr::null_mut()' if 'null_mut()' in expr else '0'
        hoisted.append(f'{ind}let mut {name} = {zero};')
        pre[k] = f'{ind}{name} = {expr};'
    post = lines[i + 1:]
    if re.match(r'^\s*[A-Za-z_]\w* : ', lines[i]):
        _m = re.match(r'^(\s*)[A-Za-z_]\w* : (.*)$', lines[i])
        post = [_m.group(1) + _m.group(2)] + post
    return ('\n'.join(hoisted) + "\n    'done: loop {\n" + '\n'.join(pre) + "\n        break 'done;\n    }\n"
            + '\n'.join(post))


def rustify(body):
    body = re.sub(r'\band\b', '&&', body)
    body = re.sub(r'(?<!is_)null\(\)', 'core::ptr::null_mut()', body)
    body = body.rstrip()
    if body.endswith('return res;'):
        body = body[:-len('return res;')].rstrip()
    return body


def main():
    for p, what in ((CXX2RUST, 'translator'), (SRC, 'C++ source')):
        if not os.path.exists(p):
            print(f'FATAL: {what} not found at {p} - this tree is not the repo layout')
            sys.exit(1)
    SIG.update(signatures())
    SIG.update(EXTRA_SIG)
    names = rule_names() + EXTRA_FUNCS
    # The bridge map, derived in this run from the committed missing.txt and the
    # repo headers. Used twice: to undo the translator's own mapping (it looks up
    # extramap.json relative to its cwd, and /tmp) so every fixup below sees one
    # spelling, and to re-apply the canonical symbol at the end.
    _EMAP = gen_extra.build()[0]
    # The translator looks for extramap.json relative to its own cwd and in /tmp,
    # so the same rule translates to different symbols depending on where the
    # generator was run from. Pin it: an empty canonical map in a directory we
    # own, and run the translator there. The map is applied once, at the end.
    os.makedirs(GEN, exist_ok=True)
    json.dump({}, open(os.path.join(GEN, 'extramap.json'), 'w'))
    ok, failed = [], []
    why = ''
    parts = []
    for n in names:
        try:
            r = subprocess.run([sys.executable, CXX2RUST, n],
                               capture_output=True, text=True, timeout=10, cwd=GEN,
                               env=dict(os.environ, ALIF_SRC=SRC, ALIF_EXTRA_FUNCS=','.join(EXTRA_FUNCS)))
        except subprocess.TimeoutExpired:
            failed.append(n + '(timeout)')
            continue
        if r.returncode != 0:
            failed.append(n)
            if not why:
                why = '\n'.join(r.stderr.strip().splitlines()[-3:])
            continue
        ok.append(n)
        body = wrap_goto(rustify(r.stdout))
        for _c, _v in _EMAP.items():
            _r = (_v or {}).get('rust')
            if _r:
                body = body.replace(_r + '(', _c + '(')
        # `!alifErr_occurred()` on an i32-returning helper: == 0, not is_null().
        body = body.replace('alifRustP_errOccurred().is_null()', 'alifRustP_errOccurred() == 0')
        # C macros with no Rust equivalent: route them through their bridges.
        # `_e->V.attribute.val` lost its receiver: compVal takes the expression.
        # `InstrSequence x{}; memset(&x,0,sizeof)`: an opaque, over-sized buffer
        # instead of a mirrored struct, since the C struct is only ever passed on.
        # start_location is a C static: fill a location first, then pass its address.
        for flag in ('false', 'true'):
            arg4 = 'core::ptr::null_mut()' if flag == 'false' else '1 as *mut c_void'
            body = body.replace(
                'alifRustC__alifCodegen_body(c,start_location(stmts),stmts,' + flag + ')',
                '{let mut _loc: AlifSourceLocation = core::mem::zeroed();'
                ' alifRustC_startLocation(stmts as *mut c_void, &mut _loc as *mut _ as *mut c_void);'
                ' alifRustC__alifCodegen_body(c,&_loc as *const _ as *const u8,stmts,' + arg4 + ')}')
        body = re.sub(r'memset\(\(&mut (\w+) as \*mut _ as \*mut c_void\),0,sizeof\(InstrSequence\)\);',
                      r'let mut \1: [u64; 16] = [0u64; 16];', body)
        # `!steX(...)`: the ste accessors return ints, so negate against zero.
        body = re.sub(r'!alifRustC_(ste\w+)\(([^()]*)\)', r'(alifRustC_\1(\2) == 0)', body)
        # `.is_null()` on things that are not pointers.
        # `fBlock[nfBlocks++]`: index with the old value, then bump.
        body = body.replace('f = & (*cc.u_).fBlock [(*cc.u_).nfBlocks += 1];',
                            '{let _i = (*cc.u_).nfBlocks; (*cc.u_).nfBlocks += 1; f = &mut (*cc.u_).fBlock[_i as usize];}')
        body = body.replace('return & (*cc.u_).fBlock [(*cc.u_).nfBlocks - 1];',
                            '{let _i = (*cc.u_).nfBlocks - 1; return &mut (*cc.u_).fBlock[_i as usize] as *mut _ as *mut c_void;}')
        # A struct literal cast to a pointer: take its address instead.
        body = body.replace('AlifCompilerFlags{flags:0,featureVersion:0} as *mut AlifCompilerFlags',
                            '&mut AlifCompilerFlags{flags:0,featureVersion:0} as *mut AlifCompilerFlags')
        body = body.replace('(!(*cc.u_).is_null())', '(!cc.u_.is_null())')
        body = re.sub(r'(alifRustC_alifST_isFunctionLike\([^)]*\))\.is_null\(\)', r'(\1 == 0)', body)
        body = body.replace('if _recursive.is_null()', 'if _recursive == false')
        body = body.replace('alifRustC_alifCapsule_new(cc.u_,', 'alifRustC_alifCapsule_new(cc.u_ as *mut c_void,')
        body = body.replace('alifRustCompiler_compiler_unitFree(cc.u_);', 'alifRustCompiler_compiler_unitFree(cc.u_ as *mut c_void);')
        body = body.replace('cc.u_ =alifRustC_alifCapsule_getPointer(capsule,capsule_name());',
                            'cc.u_ = alifRustC_alifCapsule_getPointer(capsule,capsule_name()) as *mut CompilerUnit;')
        # Bridge calls that take a C string: pass the bytes with their terminator.
        body = re.sub(r'((?:alifRustC_)?(?:alifUStr_equalToUTF8|__alifUStr_equalToASCIIString)\([^,]+,\s*)"([^"]*)"',
                      lambda m: m.group(1) + '"' + m.group(2) + '\\0".as_ptr()', body)
        # `f->x` where f is a raw pointer to the fBlock entry.
        body = re.sub(r'\bf\.(block|loc|exit|datum)\b', r'(*f).\1', body)
        # `!capsule` on a pointer: an explicit null test.
        body = body.replace('if !capsule ||', 'if capsule.is_null() ||')
        body = body.replace('(*(f as *mut AlifPToken)).type_ = _t;', '(*f).type_ = _t;')
        body = body.replace('alifRustC_alifList_new(core::ptr::null_mut())', 'alifRustC_alifList_new(0)')
        body = re.sub(r'(?:alifRustC_)?alifMem_dataAlloc\(core::mem::size_of::<CompilerUnit>\(\) as i64\) as \*mut CompilerUnit',
                      'alifRustC_alifMem_dataAlloc(core::mem::size_of::<CompilerUnit>() as i64) as *mut c_void as *mut CompilerUnit', body)
        body = body.replace('>= MAXBLOCKS {', '>= MAXBLOCKS as i32 {')
        body = body.replace('_flags = & localFlags;', '_flags = localFlags;')
        body = body.replace('as *mut CompilerUnit;\n        if (alifRustC_alifFuture_fromAST',
                            'as *mut c_void as *mut CompilerUnit;\n        if (alifRustC_alifFuture_fromAST')
        # pushFBlock's `f` is a pointer to one fBlock entry, not to void.
        body = body.replace('let mut f: *mut c_void = core::ptr::null_mut();',
                            'let mut f: *mut AlifCompileFBlockInfo = core::ptr::null_mut();')
        body = body.replace('let mut consts = 0;', 'let mut consts: *mut c_void = core::ptr::null_mut();')
        body = body.replace('constsDict_keysInorder(', 'alifRustC_constsDictKeysInorder(')
        body = body.replace('alifRustAST_compVal(attribute)', 'alifRustAST_compVal(_e)')
        body = body.replace('& ALIF_STR(DotLocals)', 'alifRustC_str_dotLocals()')
        body = re.sub(r"ALIF_LATIN1_CHR\('(.)'\)", r"alifRustC_latin1Chr(b'\1' as i8)", body)
        body = re.sub(r'ALIF_XNEWREF\(', 'alifRustC_newref(', body)
        body = re.sub(r'ALIF_INCREF\(', 'alifRustC_increfOnly(', body)
        body = re.sub(r'ALIFFROZENSET_CHECKEXACT\(', 'alifRustC_frozenSetCheckExact(', body)
        body = re.sub(r'ALIFSET_GET_SIZE\(', 'alifRustC_setGetSize(', body)
        body = re.sub(r'\bif \((\*\w+)\)\.(tempSymbols|fastHidden|pushedLocals) \{',
                      r'if !(\1).\2.is_null() {', body)
        m = re.search(r'return (\w+);\s*$', body)
        ret = m.group(1) if m else 'res'
        if m:
            body = body[:m.start()].rstrip()
        if (rust_ret(n) or '') == 'i64':
            body = body.replace('return ERROR;', 'return ERROR as i64;')
        if not re.search(r'\bres\b', body) and ret == 'res':
            # A void function ends with (), not with a null pointer.
            rt = rust_ret(n) or '()'
            if rt == '()':
                ret = '()'
            elif rt.startswith('*mut') or rt.startswith('*const'):
                ret = 'core::ptr::null_mut()'
            elif rt == 'bool':
                ret = 'false'
            else:
                ret = '0'
        parts.append(
            '#[no_mangle]\n#[inline]\n'
            f'pub unsafe extern "C" fn alifRustCompiler_{n}(' + ', '.join(f'mut {nm}: {ty}' for nm, ty in rust_params(SIG.get(n, ''))) + ') -> ' + (rust_ret(n) or '()') + ' {\n'
            + ('    let cc = &mut *(a0 as *mut AlifCompiler);\n' if False else '')
            + (f'    let c = _c;\n    let cc = &mut *(_c as *mut AlifCompiler);\n' if '_c' in [nm for nm, _ in rust_params(SIG.get(n, ''))] else '')
            + ('    let u = _u;\n    let uu = &mut *(_u as *mut CompilerUnit);\n' if '_u' in [nm for nm, _ in rust_params(SIG.get(n, ''))] else '')
            + f'{body}\n'
            f'    {ret}\n}}\n')
    if failed:
        # A rule that does not translate is a missing function, not a warning:
        # this used to be swallowed and shipped a 97-line rules.rs with rc=0.
        print(f'FATAL: {len(failed)} of {len(names)} rules failed to translate: {", ".join(failed)}')
        if why:
            print('  translator stderr: ' + why.replace('\n', '\n  '))
        print('  nothing was written')
        sys.exit(1)
    # The bridge declarations are part of the output, not a manual prep step.
    shims = gen_shims.render()[1] + HANDWRITTEN
    enums = ''
    crate_mode = '--crate' in sys.argv
    if crate_mode:
        head = ('// Generated by tools/gen_all.py - the compiler functions, for the compiler crate.\n'
                '#![allow(non_snake_case, non_camel_case_types, dead_code, unused_mut, unused_variables,\n'
                '         unreachable_code, unused_assignments, unused_parens, unused_braces)]\n'
                'use core::ffi::c_void;\n'
                'use crate::*;\n')
        text = head + shims + '\n'.join(parts)
        # Final pass over the assembled file: per-function rules run before the
        # function is wrapped, so a few fixes have to happen after assembly.
        FINAL_FIXUPS = [
            ('cc.flags = * _flags;', 'cc.flags = core::ptr::read(_flags);'),
            ('alifRustAST_optimize(', 'alifRustC_alifAST_optimize('),
            ('cc.optimize =(_optimize == - 1)? _alif_getConfig().optimizationLevel : _optimize;',
             'cc.optimize = if _optimize == - 1 { alifRustC_getConfigOptimizationLevel() } else { _optimize };'),
            ('return & (*cc.u_).metadata;', 'return &mut (*cc.u_).metadata as *mut _ as *mut c_void;'),
            ('while alifRustC__alifSet_nextEntry(_o,', 'while alifRustC__alifSet_nextEntry(_o,'),
            ('if alifRustC_frozenSetCheckExact(_o) {', 'if alifRustC_frozenSetCheckExact(_o) != 0 {'),
            ('while alifRustC__alifSet_nextEntry(', 'while alifRustC__alifSet_nextEntry('),
            ('if alifRustC_tupleCheckExact(k_) {', 'if alifRustC_tupleCheckExact(k_) != 0 {'),
            ('nlocals =alifRustC_dictGetSize(', 'nlocals = alifRustC_dictGetSize('),
            ('nparams =alifRustC_listGetSize(', 'nparams = alifRustC_listGetSize('),
            ('nlocals = alifRustC_dictGetSize((*(u as *mut CompilerUnit)).metadata.varnames);',
             'nlocals = alifRustC_dictGetSize((*(u as *mut CompilerUnit)).metadata.varnames) as i32;'),
            ('nparams = alifRustC_listGetSize(alifRustC_steVarNames((*(u as *mut CompilerUnit)).ste));',
             'nparams = alifRustC_listGetSize(alifRustC_steVarNames((*(u as *mut CompilerUnit)).ste)) as i32;'),
            ('& (*(u as *mut CompilerUnit)).metadata,', '&mut (*(u as *mut CompilerUnit)).metadata as *mut _ as *mut c_void,'),
            ('(alifRustC_steNested(ste) != 0) != 0', 'alifRustC_steNested(ste) != 0'),
            ('(alifRustC_steGenerator(ste) != 0) && alifRustC_steCoroutine(ste)', '(alifRustC_steGenerator(ste) != 0) && alifRustC_steCoroutine(ste) != 0'),
            ('if alifRustC_tupleCheckExact(_o) {', 'if alifRustC_tupleCheckExact(_o) != 0 {'),
            ('if alifRustC_tupleCheckExact(u_) {', 'if alifRustC_tupleCheckExact(u_) != 0 {'),
            ('if ste.varArgs {', 'if alifRustC_steVarArgs(ste as *mut c_void) != 0 {'),
            ('if ste.varKeywords {', 'if alifRustC_steVarKeywords(ste as *mut c_void) != 0 {'),
            ('if ste.hasDocstring {', 'if alifRustC_steHasDocstring(ste as *mut c_void) != 0 {'),
            ('&&!(*cc.u_).inInlinedComp', '&&((*cc.u_).inInlinedComp == 0)'),
            ('|| in_class_block {', '|| in_class_block != 0 {'),
            ('alifRustC_alifST_isFunctionLike((*cc.u_).ste).is_null()', 'alifRustC_alifST_isFunctionLike((*cc.u_).ste) == 0'),
            ('alifRustC_symbolToScope(symbol)', 'alifRustC_symbolToScope(symbol as i64)'),
            ('alifRustC_symbolToScope(outsymbol)', 'alifRustC_symbolToScope(outsymbol as i64)'),
            ('alifRustC_alifLong_fromLong(outsymbol)', 'alifRustC_alifLong_fromLong(outsymbol as i64 as *mut c_void)'),
            ('& cc.future', '&mut cc.future as *mut _ as *mut c_void'),
            ('(*u).metadata = * _umd;', '(*u).metadata = core::ptr::read(_umd as *mut AlifCompileCodeUnitMetadata);'),
            ('_entry.symbols', 'alifRustC_steSymbols(_entry)'),
            ('alifRustC_alifMem_dataAlloc(core::mem::size_of::<CompilerUnit>() as i64)',
             'alifRustC_alifMem_dataAlloc(core::mem::size_of::<CompilerUnit>() as i64 as *mut c_void)'),
            ('(alifRustC__alifUStr_equalToASCIIString(_name, b"__class__\\0".as_ptr())|| alifRustC__alifUStr_equalToASCIIString(_name, b"__classDict__\\0".as_ptr()))',
             '((alifRustC__alifUStr_equalToASCIIString(_name, b"__class__\\0".as_ptr()) != 0)|| (alifRustC__alifUStr_equalToASCIIString(_name, b"__classDict__\\0".as_ptr()) != 0))'),
            ('{let _i = (*cc.u_).nfBlocks - 1; return &mut (*cc.u_).fBlock[_i as usize];}',
             '{let _i = (*cc.u_).nfBlocks - 1; return &mut (*cc.u_).fBlock[_i as usize] as *mut _ as *mut c_void;}'),
            ('{let _i = (*cc.u_).nfBlocks; (*cc.u_).nfBlocks += 1; f = &mut (*cc.u_).fBlock[_i as usize];}',
             '{let _i = (*cc.u_).nfBlocks; (*cc.u_).nfBlocks += 1; f = &mut (*cc.u_).fBlock[_i as usize];}'),
        ]
        # hoist optimizedInstrs: the C declares it at function scope, the goto wrap
        # put the declaration inside the loop body where the later use cannot see it.
        text = text.replace(
            "        let mut optimizedInstrs: *mut c_void = core::ptr::null_mut();\n"
            "        let mut optimizedInstrs: [u64; 16] = [0u64; 16];\n", "")
        text = text.replace(
            "        let mut consts: *mut c_void = core::ptr::null_mut();\n    'done: loop {",
            "        let mut consts: *mut c_void = core::ptr::null_mut();\n"
            "    let mut optimizedInstrs: [u64; 16] = [0u64; 16];\n    'done: loop {")
        text = re.sub(r'(?:alifRustC_)?alifErr_setString\(([^,]+),"([^"]*)"\)',
                      r'alifRustC_alifErr_setString(\1,"\2\\0".as_ptr() as *const u8)', text)
        text = re.sub(r'while alifRustC__alifSet_nextEntry\((.*)\) \{', r'while (alifRustC__alifSet_nextEntry(\1)) != 0 {', text)
        for a, b in FINAL_FIXUPS:
            text = text.replace(a, b)
        # Same fixups, made tolerant of the layer prefix gen_extra now puts in
        # every bridge symbol: the anchors above were written for the pre-prefix
        # spelling, so they silently stopped matching and the raw translator
        # output shipped instead.
        text = re.sub(r'((?:alifRustC_(?:[A-Za-z0-9]+_)?)?alifSet_new)\(0\)',
                      r'\1(core::ptr::null_mut())', text)
        text = re.sub(r'((?:alifRustC_(?:[A-Za-z0-9]+_)?)?alifCapsule_new)\(cc\.u_,',
                      r'\1(cc.u_ as *mut c_void,', text)
        text = re.sub(r'cc\.u_ ?= ?((?:alifRustC_(?:[A-Za-z0-9]+_)?)?alifCapsule_getPointer\(capsule,capsule_name\(\)\));',
                      r'cc.u_ = \1 as *mut CompilerUnit;', text)
        text = re.sub(r'((?:alifRustC_(?:[A-Za-z0-9]+_)?)?__alifUStr_equalToASCIIString\([^,]+,\s*)"([^"\\]*)"',
                      lambda m: m.group(1) + 'b"' + m.group(2) + '\\0".as_ptr()', text)
        text = re.sub(r'((?:alifRustC_(?:[A-Za-z0-9]+_)?)?alifUStr_equalToUTF8\([^,]+,\s*)"([^"\\]*)"',
                      lambda m: m.group(1) + '"' + m.group(2) + '\\0".as_ptr()', text)
        text = re.sub(r'\(\*u\)\.private_ = (alifRustC_newref\(_private\));',
                      r'(*u).private_ = if _private.is_null() { core::ptr::null_mut() } else { \1 };', text)
        text = re.sub(r'((?:alifRustC_(?:[A-Za-z0-9]+_)?)?alifLong_fromLong)\(outsymbol\)',
                      r'\1(outsymbol as i64 as *mut c_void)', text)
        text = re.sub(r'((?:alifRustC_(?:[A-Za-z0-9]+_)?)?alifST_isFunctionLike\(\(\*cc\.u_\)\.ste\))\.is_null\(\)',
                      r'\1 == 0', text)
        # start_location: the C macro is a static; fill a Location first, then pass
        # its address. Prefix-tolerant, like the rest.
        def _loc_block(m):
            arg4 = 'core::ptr::null_mut()' if m.group(2) == 'false' else '1 as *mut c_void'
            return ('{let mut _loc: AlifSourceLocation = core::mem::zeroed();'
                    ' alifRustC_startLocation(stmts as *mut c_void, &mut _loc as *mut _ as *mut c_void);'
                    ' ' + m.group(1) + '(c,&_loc as *const _ as *const u8,stmts,' + arg4 + ')}')
        text = re.sub(r'((?:alifRustC_(?:[A-Za-z0-9]+_)?)?_alifCodegen_body)\(c,start_location\(stmts\),stmts,(false|true)\)',
                      _loc_block, text)
        text = re.sub(r'while ((?:alifRustC_(?:[A-Za-z0-9]+_)?)?_alifSet_nextEntry\([^{]*\)) \{',
                      r'while (\1) != 0 {', text)
        # __alifUStr_equalToASCIIString takes a C string: the bytes with their
        # terminator, and the result compared against zero, not used as a bool.
        text = re.sub(r'((?:alifRustC_(?:[A-Za-z0-9]+_)?)?_*alifUStr_equalToASCIIString\(_name,)"([^"\\]*)"',
                      lambda m: m.group(1) + ' b"' + m.group(2) + '\\0".as_ptr()', text)
        text = re.sub(r'((?:alifRustC_(?:[A-Za-z0-9]+_)?)?_*alifUStr_equalToASCIIString\(_name, b"[^"]*"\.as_ptr\(\)\))'
                      r'\|\| ((?:alifRustC_(?:[A-Za-z0-9]+_)?)?_*alifUStr_equalToASCIIString\(_name, b"[^"]*"\.as_ptr\(\)\))',
                      r'(\1 != 0)|| (\2 != 0)', text)
        # apply the bridge name map to everything still carrying a C name
        # The bridge map is derived from the committed missing.txt and the repo
        # headers, in this run. A stale or absent extramap.json must not decide
        # which symbol a call lands on.
        _emap = _EMAP
        _strs = []
        def _stash(m):
            _strs.append(m.group(0))
            return '\x00STR%d\x00' % (len(_strs) - 1)
        text = re.sub(r'"(?:[^"\\]|\\.)*"', _stash, text)
        for _c, _v in _emap.items():
            _r = (_v or {}).get('rust')
            if _r:
                # The translator emits either the bare C name or its own
                # default `alifRustC_` prefix depending on its cwd; the bridge
                # symbol belongs to the map, so both spellings are rewritten.
                text = re.sub(r'(?<![\w])(?:alifRustC_)?' + re.escape(_c) + r'\(', _r + '(', text)
        text = re.sub(r'\x00STR(\d+)\x00', lambda m: _strs[int(m.group(1))], text)
        text = _err_format_pass(text)
        # Write gate: the committed file stays the source of truth until the
        # generation reproduces it byte for byte.
        committed = open(COMMITTED).read() if os.path.exists(COMMITTED) else ''
        if text == committed:
            print(f'compiler/src/rules.rs: generation reproduces the committed file exactly ({text.count(chr(10))} lines)')
            return
        import difflib
        diff = list(difflib.unified_diff(committed.splitlines(True), text.splitlines(True),
                                         'committed/rust-port/compiler/src/rules.rs', 'generated', n=3))
        os.makedirs(GEN, exist_ok=True)
        newp = os.path.join(GEN, 'rules.rs.new')
        open(newp, 'w').write(text)
        print(f'MISMATCH: generated {text.count(chr(10))} lines, committed has {committed.count(chr(10))} lines')
        print(f'  generated file left at {newp}; the committed file was NOT touched')
        sys.stdout.writelines(diff[:20])
        if '--write' in sys.argv:
            open(COMMITTED, 'w').write(text)
            print('--write: replaced src/rules.rs')
            return
        sys.exit(1)
    open(OUT, 'w').write(open(PRELUDE).read() + open(CONSTS).read() + EXTRAS + shims + enums + '\n'.join(parts))
    print(f'translated {len(ok)}/{len(names)} rules; translator failures: {failed}')

    c = subprocess.run(['rustc', '--edition', '2021', '--crate-type', 'lib', '--emit=metadata',
                        '-o', '/tmp/all.meta', OUT], capture_output=True, text=True, env=ENV)
    err = c.stderr
    open('/tmp/all.err', 'w').write(err)
    if c.returncode == 0:
        print('COMPILES')
        return
    classes = {}
    for line in err.splitlines():
        if line.startswith('error'):
            key = re.sub(r'^error(\[E\d+\])?: ', '', line)
            key = re.sub(r'`[^`]*`', '`X`', key)
            classes[key] = classes.get(key, 0) + 1
    for k, v in sorted(classes.items(), key=lambda kv: -kv[1])[:12]:
        print(f'{v:5d}  {k[:110]}')
    unresolved = sorted(set(re.findall(r'cannot find function `(\w+)`', err)))
    print(f'distinct unresolved functions: {len(unresolved)}')
    own = [u for u in unresolved if u.startswith('alifRustParser_')]
    ext = [u for u in unresolved if not u.startswith('alifRustParser_')]
    print(f'  rules not yet in the set: {len(own)}')
    print(f'  external shims needed: {len(ext)}')
    open('/tmp/unresolved.txt', 'w').write('\n'.join(ext))
    for u in ext[:20]:
        print('   ', u)


if __name__ == '__main__':
    main()

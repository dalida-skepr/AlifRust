#!/usr/bin/env python3
"""Bridge any remaining C/C++ function the generated rules call.

Reads /tmp/missing.txt (names rustc could not resolve), finds each one's
declaration in the Alif headers, and emits extern "C" bridges into
bridges_extra_gen.cpp plus the name map the translator uses.
"""
import json, os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from gen_shims import split_params, BY_VALUE_STRUCT, LABEL

HERE = os.path.dirname(os.path.abspath(__file__))
COMPILER = os.path.abspath(os.path.join(HERE, '..'))
REPO = os.path.abspath(os.path.join(COMPILER, '..', '..'))
INC = os.path.join(REPO, 'source', 'AlifCore', 'Include')
OUT_CPP = os.path.join(HERE, '..', 'bridges_extra_gen.cpp')
MAP = os.path.join(HERE, '..', 'extramap.json')


def decls():
    """name -> (ret, params, header) for every C function declared under Include/.

    الترويسة جزء من الناتج لا زينة: تعارض الأسماء يُحلّ بمعرفة أين يعيش كل اسم،
    ورسالة تقول «هذان يتعارضان» بلا ملف تُرسل القارئ إلى بحث يدوي في Include/."""
    found = {}
    for root, _, files in os.walk(INC):
        for f in files:
            if not f.endswith('.h'):
                continue
            text = open(os.path.join(root, f), errors='ignore').read()
            # collapse multi-line declarations so the single-line regexes match
            text = re.sub(r'\(\s*\n\s*', '(', text)
            text = re.sub(r',\s*\n\s*', ', ', text)
            for m in re.finditer(r'^\s*([A-Za-z_][\w\s\*]*?)\b([A-Za-z_]\w*)\s*\(([^;{]*?)\)\s*;', text, re.M):
                ret, name, args = m.group(1).strip(), m.group(2), m.group(3).strip()
                if name in found or ret.split()[-1] in ('typedef', 'return', 'else'):
                    continue
                found[name] = (ret, [] if (not args or args == 'void') else split_params(args),
                               os.path.relpath(os.path.join(root, f), INC))
            for m in re.finditer(r'^\s*ALIFAPI_FUNC\(([^)]*)\)\s*([A-Za-z_]\w*)\s*\(([^;{]*?)\)\s*;', text, re.M):
                ret, name, args = m.group(1).strip(), m.group(2), m.group(3).strip()
                if name not in found:
                    found[name] = (ret, [] if (not args or args == 'void') else split_params(args),
                                   os.path.relpath(os.path.join(root, f), INC))
    return found


RET_OVERRIDE = {'alifSymtable_free': 'void'}
# name -> list of rust param types when the header parse gets it wrong
PARAM_OVERRIDE = {}


def kind_of(ty):
    base = ty.replace(' ', '')
    if base in BY_VALUE_STRUCT:
        return 'loc'
    if ty in LABEL:
        return 'label'
    if base in ('constchar*', 'char*'):
        return 'cstr'
    if ty.endswith('_') or ty in ('AlifCompileFBlockType', 'AlifCompilerOpType', 'ScopeType_'):
        return 'enum'
    if base in ('AlifIntT', 'AlifSizeT', 'int'):
        return 'int'
    return 'ptr'


def build():
    SKIP = {'sizeof', 'FREE', 'DEF_FREE_CLASS', 'DEF_COMP_CELL', 'ALIF_ID',
            'ALIFLIST_GET_SIZE', 'ALIFLIST_GET_ITEM', 'ALIFDICT_GET_SIZE',
            'ALIF_XNEWREF', 'ALIF_INCREF', 'ALIFCOMPILERFLAGS_INIT', '__class__',
            '__classDict__', '_alifUStr_equalToUTF8'}
    SRC_LIST = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'missing.txt')
    names = [n.strip() for n in open(SRC_LIST if os.path.exists(SRC_LIST) else '/tmp/missing.txt') if n.strip()]
    names = [n for n in names if n not in SKIP and re.match(r'^_?[a-z]', n)]
    names = list(dict.fromkeys(names))
    d = decls()
    if not d:
        # os.walk on a missing directory yields nothing and raises nothing: an
        # absent header tree produced an empty bridge file with rc=0, which reads
        # as success and shows up later as "the generator drifted 79 lines".
        print(f'FATAL: no declarations under {INC} - the header tree is missing or is '
              f'not the one this tree was built from; refusing to write an empty bridge file',
              file=sys.stderr)
        sys.exit(1)
    # الترويسات تُشتق من الأسماء المجسَّرة نفسها، لا من قائمة ثابتة: قائمة ثابتة
    # تُنسى، فتصرّف الجسر وتفشل عند أول دالة من ترويسة غير مذكورة. وقد حدث:
    # `_alifDict_next` تعيش في AlifCore_Dict.h ولم تكن في القائمة.
    base_includes = ['alif.h', 'AlifCore_Compile.h', 'AlifCore_SymTable.h',
                     'AlifCore_Code.h', 'AlifCore_UStrObject.h']
    used_headers = set()
    cpp = []
    rsm = {}
    for name in names:
        if name not in d:
            continue
        ret, params, _header = d[name]
        ret = RET_OVERRIDE.get(name, ret)
        # بادئة الطبقة: كل تعارض في هذه الشجرة هو واجهة عامة في Main/ ونظيرها
        # الذي يأخذ الخيط في Core/، فالتسمية تفصل الطبقتين لا الأسماء. والبادئة
        # تُشتق من مسار الترويسة الذي يعيش فيه الاسم، لا من قائمة يدوية.
        layer = re.sub(r'\W', '_', _header.split('/')[0]) if '/' in _header else 'Root'
        cname = 'alifRustC_' + layer + '_' + name
        cpp_args, call_args, rs_args, ok = [], [], [], True
        _ov = PARAM_OVERRIDE.get(name)
        for i, p in enumerate(params):
            p = p.strip()
            if p == '...' or '(' in p:
                ok = False
                break
            m2 = re.match(r'^(.*?[\w\*])\s+([A-Za-z_]\w*)$', p)
            ty, nm = (m2.group(1).strip(), m2.group(2)) if m2 else (p, f'a{i}')
            k = kind_of(ty)
            if _ov and i < len(_ov):
                rs_args.append(f'{nm}: {_ov[i]}')
                if _ov[i] == 'i64':
                    cpp_args.append(f'long long {nm}')
                else:
                    cpp_args.append(f'int {nm}')
                call_args.append(nm)
                continue
            if k == 'loc':
                cpp_args.append(f'const void* {nm}')
                call_args.append(f'*(const AlifSourceLocation*){nm}')
                rs_args.append(f'{nm}: *const u8')
            elif k == 'label':
                cpp_args.append(f'int {nm}')
                call_args.append(f'AlifJumpTargetLabel{{ {nm} }}')
                rs_args.append(f'{nm}: i32')
            elif k == 'enum':
                cpp_args.append(f'int {nm}')
                call_args.append(f'({ty}){nm}')
                rs_args.append(f'{nm}: i32')
            elif k == 'cstr':
                cpp_args.append(f'const char* {nm}')
                call_args.append(nm)
                rs_args.append(f'{nm}: *const u8')
            elif k == 'int':
                rt = 'i64' if ty.strip() == 'AlifSizeT' else 'i32'
                cpp_args.append(f'{"long long" if rt == "i64" else "int"} {nm}')
                call_args.append(nm)
                rs_args.append(f'{nm}: {rt}')
            else:
                # long في MSVC عرضه 32 بت و64 في LP64: أي قيمة 64 بت تمرّ عليه
                # تُقصّ في صمت على ويندوز. لا تُصلح هنا آليًا (الدالة ++C نفسها
                # تأخذ long)، لكن اطبع تحذيرًا حتى لا يمرّ الجسر بلا انتباه -
                # الصنف يُجرَد بالنمط السلوكي لا بالاسم (PROVIDERS.md).
                if ty.strip() == 'long':
                    import sys as _sys
                    print(f'gen_extra: WARNING {name}: parameter {nm} is long - '
                          f'32 bits on MSVC, 64 on LP64; 64-bit values truncate on Windows',
                          file=_sys.stderr)
                cpp_args.append(f'void* {nm}')
                call_args.append(f'({ty}){nm}')
                rs_args.append(f'{nm}: *mut c_void')
        if not ok:
            continue
        call = f'{name}({", ".join(call_args)})'
        if ret.strip() == 'void':
            cpp.append(f'extern "C" void {cname}({", ".join(cpp_args) or "void"}) {{ {call}; }}')
            rs_ret = None
        else:
            is_ptr = ret.strip().endswith('*')
            cpp_ret = 'void*' if is_ptr else ('long long' if ret.strip() == 'AlifSizeT' else 'int')
            rs_ret = '*mut c_void' if is_ptr else ('i64' if ret.strip() == 'AlifSizeT' else 'i32')
            cpp.append(f'extern "C" {cpp_ret} {cname}({", ".join(cpp_args) or "void"}) '
                       f'{{ return ({"void*" if is_ptr else cpp_ret}){call}; }}')
        rsm[name] = {'rust': cname, 'ret': rs_ret, 'args': rs_args}
        used_headers.add(os.path.basename(_header))
    includes = base_includes + sorted(h for h in used_headers if h not in base_includes)
    bridge_lines = cpp
    cpp = ['// Generated by tools/gen_extra.py - bridges for the remaining C helpers.']
    cpp += ['#include "%s"' % h for h in includes]
    cpp += ['']
    cpp += bridge_lines
    # تعارض أسماء الجسور: رمز رست يُشتق من اسم الدالة ++C بإضافة بادئة، فدالتان
    # اسماهما يفترقان بشرطة سفلية واحدة تُنتجان رمزين يفترقان بحرف واحد -
    # ويصير من السهل أن يسمّي الجسرُ المرتكب واحدة والمولِّد الأخرى (حدث فعلًا:
    # _alifDict_next بخمس وسائط وalifDict_next بأربع، وكلاهما alifRustC_alifDict_next
    # في الاستعمال). المولِّد لا يختار: يطبع التعارض ويخرج بفشل، والقرار للمبرمج.
    # يُفحص التصريح لا الجسر: الدالتان قد تُصرَّحان معًا ولا تُجسَّر إلا واحدة،
    # وهو بالضبط ما حدث - _alifDict_next ليست في قائمة النواقص، ففحص rsm وحده
    # كان سيصمت. الفحص على decls() يرى التعارض قبل أن يصير جسرًا.
    # تعارض أسماء الجسور: الرمز المولَّد هو alifRustC_<الطبقة>_<الاسم>، والطبقة
    # تُشتق من مسار الترويسة. فالفحص على الرمز المولَّد نفسه، لا على شكل الاسم:
    # الحكم على «اسمين يفترقان بشرطة سفلية» كان صحيحًا حين كان الرمز يُشتق من
    # الاسم وحده، وصار خاطئًا بعد بادئة الطبقة - ودالتان في طبقتين ليستا تعارضًا.
    # والفحص على الرمز يمسك التعارض الحقيقي: رمز واحد يملكه اسمان.
    _decl = decls()
    claimed = {}
    for n, v in _decl.items():
        layer = re.sub(r'\W', '_', v[2].split('/')[0]) if '/' in v[2] else 'Root'
        claimed.setdefault('alifRustC_' + layer + '_' + n, []).append(n)
    collisions = {sym: ns for sym, ns in claimed.items() if len(ns) > 1}
    if collisions:
        print('FATAL: bridge name collision - one generated symbol claimed by more than '
              'one C function:', file=sys.stderr)
        for sym in sorted(collisions):
            for m in collisions[sym]:
                print(f'  {sym}  <-  {m}({", ".join(_decl[m][1])})  [{_decl[m][2]}]',
                      file=sys.stderr)
        print('  rename one bridge explicitly, or teach the generator which owns the name',
              file=sys.stderr)
        if os.environ.get('GEN_EXTRA_STRICT', '1') != '0':
            sys.exit(1)
    rs = ['// Generated by tools/gen_extra.py - Rust declarations for the bridges above.',
          'extern "C" {']
    for name, v in rsm.items():
        args = ', '.join(v['args']) or ''
        ret = '' if v['ret'] is None else f" -> {v['ret']}"
        rs.append(f'    pub fn {v["rust"]}({args}){ret};')
    rs.append('}')
    if not rsm:
        print('FATAL: bridged 0 of %d names - refusing to write an empty bridge file' % len(names),
              file=sys.stderr)
        sys.exit(1)
    return rsm, cpp, rs, len(names)


def main():
    rsm, cpp, rs, nnames = build()
    open(OUT_CPP, 'w').write('\n'.join(cpp) + '\n')
    json.dump(rsm, open(MAP, 'w'), indent=1)
    open(os.path.join(HERE, '..', 'src', 'extramap.rs'), 'w').write('\n'.join(rs) + '\n')
    print(f'bridged {len(rsm)} of {nnames} missing names')


if __name__ == '__main__':
    main()

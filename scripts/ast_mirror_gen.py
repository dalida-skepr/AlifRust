#!/usr/bin/env python3
"""Generate the AST mirror's Rust structs and C++ offset export from AlifCore_AST.h.

The mirror is 39 node kinds and 106 field paths. Hand-written assertions drift the first
time the header changes, and a stale assertion that still passes is worse than none, so
the list is generated from the header and the generator is committed beside its output:

    python3 scripts/ast_mirror_gen.py            # rewrite both files
    python3 scripts/ast_mirror_gen.py --check    # fail if either is stale

Outputs:
    rust-port/objects/src/ast_mirror_gen.rs      repr(C) structs, union, ExprMirror, check
    source/AlifCore/Objects/AlifASTLayout.inc    offsetof statements for alifRustC_astLayout
"""
import re
import sys

HEADER = 'source/AlifCore/Include/Core/AlifCore_AST.h'
RS_OUT = 'rust-port/objects/src/ast_mirror_gen.rs'
INC_OUT = 'source/AlifCore/Objects/AlifASTLayout.inc'

# C++ field type -> Rust field type. Anything not listed and not a pointer is an error,
# so a new field type in the header cannot be silently mirrored as the wrong width.
SCALARS = {
    'AlifIntT': 'i32', 'int': 'i32', 'long': 'i64', 'bool': 'bool',
    'ExprContext_': 'i32', 'BoolOp_': 'i32', 'Operator_': 'i32', 'UnaryOp_': 'i32',
    'CmpOp_': 'i32',
}



KEYWORDS = {
    'type', 'await', 'if', 'else', 'match', 'ref', 'move', 'box', 'loop', 'in', 'fn',
    'let', 'const', 'static', 'impl', 'trait', 'struct', 'enum', 'use', 'mod', 'pub',
    'crate', 'self', 'super', 'where', 'while', 'for', 'return', 'break', 'continue',
    'unsafe', 'extern', 'as', 'dyn', 'async', 'do', 'final', 'macro', 'override',
    'priv', 'try', 'typeof', 'unsized', 'virtual', 'yield', 'union', 'true', 'false',
}


def rs_name(n):
    """A C++ field name that is a Rust keyword needs the raw identifier form."""
    return f'r#{n}' if n in KEYWORDS else n


def parse_union(header_text, cls):
    body = re.search(r'class ' + cls + r' \{.*?union \{(.*?)\n\t\} V(?:\{\})?;', header_text, re.S)
    if not body:
        raise SystemExit(f'no union found for {cls}')
    variants = []
    for m in re.finditer(r'class \{\s*public:\s*(.*?)\}\s*(\w+)(?:\{\})?;', body.group(1), re.S):
        fields, name = m.group(1), m.group(2)
        flist = []
        for line in fields.split('\n'):
            line = line.strip()
            # A field may or may not carry an initialiser (`ASDLExprSeq* decoratorList;`
            # next to `Identifier name{};`). Both are fields; skipping the bare form is
            # how the first generated Stmt mirror lost decoratorList and shifted every
            # field after it - the startup check named the field, which is the point.
            if not line or not line.endswith(';'):
                continue
            decl = line[:-1].strip()
            if decl.endswith('{}'):
                decl = decl[:-2].strip()
            fname = re.search(r'(\w+)$', decl).group(1)
            ftype = decl[:decl.rfind(fname)].strip()
            if ftype in ('Constant', 'String', 'Identifier'):
                rtype = '*mut c_void'
            elif ftype.endswith('*') or ftype.endswith('Ty'):
                rtype = '*mut c_void'
            elif ftype in SCALARS:
                rtype = SCALARS[ftype]
            else:
                raise SystemExit(f'unmapped field type {ftype!r} in {cls}.{name}.{fname}')
            flist.append((rtype, fname))
        variants.append((name, flist))
    return variants


def emit_class(cls, variants, union_bytes, positions=True):
    """Rust structs, union, mirror and offset list for one AST class."""
    n_fields = sum(len(f) for _, f in variants)
    n = (7 if positions else 3) + len(variants) + n_fields
    rs = [f'// {cls}: {len(variants)} variants, {n_fields} fields, {n} asserted offsets.',
          f'pub const {cls.upper()}_UNION_BYTES: usize = {union_bytes};', '']
    for name, fields in variants:
        rs.append('#[repr(C)]')
        rs.append('#[derive(Clone, Copy)]')
        rs.append(f'pub struct {cls}{name[0].upper() + name[1:]}Variant {{')
        for rtype, fname in fields:
            rs.append(f'    pub {rs_name(fname)}: {rtype},')
        rs.append('}')
        rs.append('')
    rs.append('#[repr(C)]')
    rs.append(f'pub union {cls}VUnion {{')
    for name, fields in variants:
        rs.append(f'    pub {rs_name(name)}: {cls}{name[0].upper() + name[1:]}Variant,')
    rs.append(f'    pub raw: [u8; {cls.upper()}_UNION_BYTES],')
    rs.append('}')
    rs.append('')
    rs.append('#[repr(C)]')
    rs.append(f'pub struct {cls}Mirror {{')
    rs.append('    pub kind: i32,')
    rs.append('    pub _pad: i32,')
    rs.append(f'    pub v: {cls}VUnion,')
    if positions:
        rs.append('    pub lineNo: i32,')
        rs.append('    pub colOffset: i32,')
        rs.append('    pub endLineNo: i32,')
        rs.append('    pub endColOffset: i32,')
    rs.append('}')
    rs.append('')
    rs.append(f'pub const {cls.upper()}_LAYOUT_FIELDS: usize = {n};')
    rs.append('')
    rs.append(f'pub fn {cls.lower()}_offsets() -> [usize; {cls.upper()}_LAYOUT_FIELDS] {{')
    rs.append('    [')
    rs.append(f'        core::mem::size_of::<{cls}Mirror>(),')
    pos = ('lineNo', 'colOffset', 'endLineNo', 'endColOffset') if positions else ()
    for f in ('kind',) + pos + ('v',):
        rs.append(f'        core::mem::offset_of!({cls}Mirror, {f}),')
    for name, fields in variants:
        cap = name[0].upper() + name[1:]
        rs.append(f'        core::mem::offset_of!({cls}Mirror, v) + core::mem::offset_of!({cls}VUnion, {rs_name(name)}),')
        for _rtype, fname in fields:
            rs.append(f'        core::mem::offset_of!({cls}Mirror, v) + core::mem::offset_of!({cls}VUnion, {rs_name(name)})'
                      f' + core::mem::offset_of!({cls}{cap}Variant, {rs_name(fname)}),')
    rs.append('    ]')
    rs.append('}')
    rs.append('')
    return rs, n


def emit_inc(cls, variants, base, positions=True):
    """The C++ side: the same offsets, in the same order, written from offsetof."""
    inc = []
    i = base
    pos = (f'offsetof({cls}, lineNo)', f'offsetof({cls}, colOffset)',
           f'offsetof({cls}, endLineNo)', f'offsetof({cls}, endColOffset)') if positions else ()
    for expr in (f'sizeof({cls})', f'offsetof({cls}, type)') + pos + (f'offsetof({cls}, V)',):
        inc.append(f'\t_out[{i}] = {expr};')
        i += 1
    for name, fields in variants:
        inc.append(f'\t_out[{i}] = offsetof({cls}, V.{name});')
        i += 1
        for _rtype, fname in fields:
            inc.append(f'\t_out[{i}] = offsetof({cls}, V.{name}.{fname});')
            i += 1
    return inc, i - base



# بنية مسطّحة بلا union: تُولَّد بنفس مبدأ الكتل، لكن الحقول في المستوى الأول.
# `Arg` أولها: لا union لها في الترويسة، فمسار emit_union لا يصلح لها.
def emit_flat_rs(cls, fields):
    rs = ['#[repr(C)]', '#[derive(Clone, Copy)]', f'pub struct {cls}Mirror {{']
    for fname, rtype in fields:
        rs.append(f'    pub {rs_name(fname)}: {rtype},')
    rs.append('}')
    rs.append('')
    n = 1 + len(fields)
    rs.append(f'pub const {cls.upper()}_LAYOUT_FIELDS: usize = {n};')
    rs.append('')
    rs.append(f'pub fn {cls.lower()}_offsets() -> [usize; {cls.upper()}_LAYOUT_FIELDS] {{')
    rs.append('    [')
    rs.append(f'        core::mem::size_of::<{cls}Mirror>(),')
    for fname, _t in fields:
        rs.append(f'        core::mem::offset_of!({cls}Mirror, {rs_name(fname)}),')
    rs.append('    ]')
    rs.append('}')
    rs.append('')
    return rs, n


def emit_flat_inc(cls, fields, base):
    inc = []
    i = base
    inc.append(f'\t_out[{i}] = sizeof({cls});')
    i += 1
    for fname, _t in fields:
        inc.append(f'\t_out[{i}] = offsetof({cls}, {fname});')
        i += 1
    return inc, i - base


def main():
    text = open(HEADER, encoding='utf-8').read()
    rs = [f'// GENERATED by scripts/ast_mirror_gen.py from {HEADER} - do not edit.',
          '// Every offset below is compared with the C++ offsetof list at memory init.',
          '']
    inc = [f'// GENERATED by scripts/ast_mirror_gen.py from {HEADER} - do not edit.']
    base = 0
    total = 0
    # sizeof()/union sizes measured with g++ against the header at b3390c00:
    # Expr 48/24, Stmt 72/48, Module 24/16, Excepthandler 48/24, TypeParam 48/24.
    for cls, union_bytes, positions in (('Expr', 24, True), ('Stmt', 48, True),
                                        ('Module', 16, False), ('Excepthandler', 24, True),
                                        ('TypeParam', 24, True)):
        variants = parse_union(text, cls)
        block, n = emit_class(cls, variants, union_bytes, positions)
        lines, written = emit_inc(cls, variants, base, positions)
        assert n == written, (cls, n, written)
        rs.extend(block)
        inc.extend(lines)
        base += n
        total += n
        print(f'{cls}: {len(variants)} variants, {sum(len(f) for _, f in variants)} fields, {n} offsets')
    arg_fields = [('arg', '*mut c_void'), ('annotation', '*mut c_void'),
                  ('typeComment', '*mut c_void'), ('lineNo', 'i32'), ('colOffset', 'i32'),
                  ('endLineNo', 'i32'), ('endColOffset', 'i32')]
    block, n = emit_flat_rs('Arg', arg_fields)
    lines, written = emit_flat_inc('Arg', arg_fields, base)
    assert n == written, ('Arg', n, written)
    rs.extend(block)
    inc.extend(lines)
    base += n
    total += n
    print(f'Arg: flat struct, {len(arg_fields)} fields, {n} offsets')
    for cls, fields in (
            ('WithItem', [('contextExpr', '*mut c_void'), ('optionalVars', '*mut c_void')]),
            ('Keyword', [('arg', '*mut c_void'), ('val', '*mut c_void'),
                         ('lineNo', 'i32'), ('colOffset', 'i32'),
                         ('endLineNo', 'i32'), ('endColOffset', 'i32')]),
            ('Alias', [('name', '*mut c_void'), ('asName', '*mut c_void'),
                       ('lineNo', 'i32'), ('colOffset', 'i32'),
                       ('endLineNo', 'i32'), ('endColOffset', 'i32')])):
        block, n = emit_flat_rs(cls, fields)
        lines, written = emit_flat_inc(cls, fields, base)
        assert n == written, (cls, n, written)
        rs.extend(block)
        inc.extend(lines)
        base += n
        total += n
        print(f'{cls}: flat struct, {len(fields)} fields, {n} offsets')
    rs.append(f'pub const AST_LAYOUT_FIELDS: usize = {total};')
    rs.append('')
    rs.append('/// Every offset the mirror believes, Expr block first, then Stmt.')
    rs.append('pub fn ast_mirror_offsets() -> [usize; AST_LAYOUT_FIELDS] {')
    rs.append('    let mut out = [0usize; AST_LAYOUT_FIELDS];')
    rs.append('    let mut i = 0;')
    rs.append('    for v in expr_offsets() { out[i] = v; i += 1; }')
    rs.append('    for v in stmt_offsets() { out[i] = v; i += 1; }')
    rs.append('    for v in module_offsets() { out[i] = v; i += 1; }')
    rs.append('    for v in excepthandler_offsets() { out[i] = v; i += 1; }')
    rs.append('    for v in typeparam_offsets() { out[i] = v; i += 1; }')
    rs.append('    for v in arg_offsets() { out[i] = v; i += 1; }')
    rs.append('    for v in withitem_offsets() { out[i] = v; i += 1; }')
    rs.append('    for v in alias_offsets() { out[i] = v; i += 1; }')
    rs.append('    for v in keyword_offsets() { out[i] = v; i += 1; }')
    rs.append('    out')
    rs.append('}')
    rs_text = '\n'.join(rs) + '\n'
    inc_text = '\n'.join(inc) + '\n'
    if '--check' in sys.argv:
        import os
        cur_rs = open(RS_OUT, encoding='utf-8').read() if os.path.exists(RS_OUT) else ''
        cur_inc = open(INC_OUT, encoding='utf-8').read() if os.path.exists(INC_OUT) else ''
        if cur_rs != rs_text or cur_inc != inc_text:
            print('stale: run python3 scripts/ast_mirror_gen.py')
            return 1
        print('generated files are current')
        return 0
    open(RS_OUT, 'w', encoding='utf-8').write(rs_text)
    open(INC_OUT, 'w', encoding='utf-8').write(inc_text)
    print(f'wrote {RS_OUT} and {INC_OUT}: {total} asserted offsets')
    return 0


if __name__ == '__main__':
    sys.exit(main())

#!/usr/bin/env python3
"""Transpile one C++ parser rule to Rust and check that it compiles.

Usage: python3 check_rule.py <rule-name> [<rule-name> ...]
Writes /tmp/rcheck/<rule>.rs and reports COMPILES / FAIL with the first errors.
"""
import re, subprocess, sys, os

CARGO_ENV = dict(os.environ,
                 PATH='/workspace/toolchain/cargo/bin:' + os.environ.get('PATH', ''),
                 RUSTUP_HOME='/workspace/toolchain/rustup',
                 CARGO_HOME='/workspace/toolchain/cargo')

HERE = os.path.dirname(os.path.abspath(__file__))
PRELUDE = '/tmp/prelude.rs'
EXTRA = '''
extern "C" {
    fn alifRustParser_expression(p: *mut AlifParser) -> *mut c_void;
    fn alifRustP_stackOverflow(p: *mut AlifParser);
    fn alifRustP_errOccurred() -> AlifIntT;
    fn alifRustP_newGenericSeq(size: i64, astMem: *mut c_void) -> *mut c_void;
    fn alifRustP_seqSetUntyped(seq: *mut c_void, i: AlifIntT, v: *mut c_void);
    fn alifRustP_isMemorized(p: *mut AlifParser, type_: AlifIntT, res: *mut c_void) -> AlifIntT;
    fn alifRustP_insertMemo(p: *mut AlifParser, mark: AlifIntT, type_: AlifIntT, res: *mut c_void);
}
'''


def rustify(body):
    body = body.replace(' and ', ' && ')
    body = re.sub(r'(?<!is_)null\(\)', 'core::ptr::null_mut()', body)
    body = body.replace('alifRustP_errOccurred()', '(alifRustP_errOccurred() != 0)')
    body = body.rstrip()
    if body.endswith('return res;'):
        body = body[:-len('return res;')].rstrip()
    return body


def check(rule):
    out = f'/tmp/rcheck/{rule}.body'
    r = subprocess.run([sys.executable, os.path.join(HERE, 'cxx2rust.py'), rule],
                       capture_output=True, text=True)
    if r.returncode != 0:
        print(f'{rule}: TRANSPILE_FAIL\n  ' + r.stderr.strip().splitlines()[-1][:160])
        return False
    body = rustify(r.stdout)
    fn = f'''
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_{rule}(p: *mut AlifParser) -> *mut c_void {{
    let pp = &mut *p;
    if pp.level >= MAXSTACK {{ alifRustP_stackOverflow(p); }}
    pp.level += 1;
{body}
    pp.level -= 1;
    res
}}
'''
    src = open(PRELUDE).read() + EXTRA + open('/tmp/consts.rs').read() + fn
    rs = f'/tmp/rcheck/{rule}.rs'
    open(rs, 'w').write(src)
    c = subprocess.run(['rustc', '--edition', '2021', '--crate-type', 'lib',
                        '-o', f'/tmp/rcheck/{rule}.rlib', rs],
                       capture_output=True, text=True, env=CARGO_ENV)
    if c.returncode == 0:
        print(f'{rule}: COMPILES')
        return True
    errs = [l for l in c.stderr.splitlines() if l.startswith('error')]
    print(f'{rule}: FAIL ({len(errs)} errors)')
    for e in errs[:4]:
        print('  ' + e[:160])
    return False


if __name__ == '__main__':
    os.makedirs('/tmp/rcheck', exist_ok=True)
    if not os.path.exists(PRELUDE):
        print('missing /tmp/prelude.rs (the struct mirrors); regenerate it from parser/src/lib.rs')
        sys.exit(2)
    ok = sum(check(r) for r in sys.argv[1:])
    print(f'{ok}/{len(sys.argv)-1} rules compile')

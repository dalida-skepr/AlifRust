# تعطيل مقصود لـparse_exit_always_ok: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/run.rs'
old = 'pub unsafe extern "C" fn alifRustRun_parseExitCode(code: P, out: *mut c_int) -> c_int {\n    if alifRustC_objIsLong(code) != 0 {'
new = 'pub unsafe extern "C" fn alifRustRun_parseExitCode(code: P, out: *mut c_int) -> c_int {\n    *out = 0;\n    return 1;\n    #[allow(unreachable_code)]\n    if alifRustC_objIsLong(code) != 0 {'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): parse_exit_always_ok' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))
s = open(path, encoding='utf-8').read()
s += '\n#[no_mangle]\npub static SABOTAGE_parse_exit_always_ok: u8 = 0;\n'
open(path, 'w', encoding='utf-8').write(s)

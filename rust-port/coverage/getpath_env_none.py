# تعطيل مقصود لـgetpath_env_none: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/getpath.rs'
old = '    let v = alifRustC_gpGetenv(name);'
new = '    let v: *const std::ffi::c_char = std::ptr::null();\n    let _ = alifRustC_gpGetenv(name);'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): getpath_env_none' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))
s = open(path, encoding='utf-8').read()
s += '\n#[no_mangle]\npub static SABOTAGE_getpath_env_none: u8 = 0;\n'
open(path, 'w', encoding='utf-8').write(s)

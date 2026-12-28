# تعطيل مقصود لـgetpath_decode_none: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/getpath.rs'
old = '    let u = if !s.is_null() && *s != 0 {\n        let mut len: u64 = 0;'
new = '    let u = if false {\n        let mut len: u64 = 0;'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): getpath_decode_none' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))
s = open(path, encoding='utf-8').read()
s += '\n#[no_mangle]\npub static SABOTAGE_getpath_decode_none: u8 = 0;\n'
open(path, 'w', encoding='utf-8').write(s)

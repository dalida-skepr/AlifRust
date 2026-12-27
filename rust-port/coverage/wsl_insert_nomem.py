# تعطيل مقصود لـwsl_insert_nomem: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/wstrlist.rs'
old = 'pub unsafe extern "C" fn alifRustWStringList_insert(list: P, index: i64, item: *const i32) -> c_int {\n    let len = alifRustC_wslLength(list);'
new = 'pub unsafe extern "C" fn alifRustWStringList_insert(list: P, index: i64, item: *const i32) -> c_int {\n    let _ = (list, index, item);\n    return NO_MEMORY;\n    #[allow(unreachable_code)]\n    let len = alifRustC_wslLength(list);'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): wsl_insert_nomem' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))

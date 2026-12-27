# تعطيل مقصود لـwsl_copy_noop: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/wstrlist.rs'
old = 'pub unsafe extern "C" fn alifRustWStringList_copy(dst: P, src: P) -> c_int {\n    let src_len = alifRustC_wslLength(src);'
new = 'pub unsafe extern "C" fn alifRustWStringList_copy(dst: P, src: P) -> c_int {\n    let _ = (dst, src);\n    return 0;\n    #[allow(unreachable_code)]\n    let src_len = alifRustC_wslLength(src);'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): wsl_copy_noop' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))

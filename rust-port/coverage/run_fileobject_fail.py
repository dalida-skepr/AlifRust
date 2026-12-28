# تعطيل مقصود لـrun_fileobject_fail: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/run.rs'
old = '    let res = alifRustC_runSimpleFileObject(fp, name, closeIt, flags);'
new = '    let _ = (fp, name, closeIt, flags);\n    return -1;\n    #[allow(unreachable_code)]\n    let res = alifRustC_runSimpleFileObject(fp, name, closeIt, flags);'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): run_fileobject_fail' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))
s = open(path, encoding='utf-8').read()
s += '\n#[no_mangle]\npub static SABOTAGE_run_fileobject_fail: u8 = 0;\n'
open(path, 'w', encoding='utf-8').write(s)

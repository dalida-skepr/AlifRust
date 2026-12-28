# تعطيل مقصود لـsimplefile_no_run: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/run.rs'
old = '    let v = alifRustC_runFile(fp, filename, FILE_INPUT, dict, dict, closeIt, flags);'
new = '    let _ = (fp, filename, FILE_INPUT, dict, closeIt, flags);\n    return -1;\n    #[allow(unreachable_code)]\n    let v = alifRustC_runFile(fp, filename, FILE_INPUT, dict, dict, closeIt, flags);'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): simplefile_no_run' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))
s = open(path, encoding='utf-8').read()
s += '\n#[no_mangle]\npub static SABOTAGE_simplefile_no_run: u8 = 0;\n'
open(path, 'w', encoding='utf-8').write(s)

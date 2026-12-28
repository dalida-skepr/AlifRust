# تعطيل مقصود لـrunmod_no_eval: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/run.rs'
old = '    let v = alifRustC_runEvalCodeObj(thread, co, globals, locals);'
new = '    let _ = (thread, co, globals, locals);\n    alifRustC_runDecRef(co);\n    return std::ptr::null_mut();\n    #[allow(unreachable_code)]\n    let v = alifRustC_runEvalCodeObj(thread, co, globals, locals);'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): runmod_no_eval' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))
s = open(path, encoding='utf-8').read()
s += '\n#[no_mangle]\npub static SABOTAGE_runmod_no_eval: u8 = 0;\n'
open(path, 'w', encoding='utf-8').write(s)

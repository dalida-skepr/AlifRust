#!/usr/bin/env python3
"""يبني ثلاث نُسخ من alifOS_strToULong عشان شاهد مؤشر النهاية:

  ref.cpp   المرجع: جسم ++C المجمّد في reference_strtoul.cpp + جداول الملف
            و_alifLongDigitValue_ من LongObject.cpp (الحالي).
  ours.rs   نفس جسم رست الحي من rust-port/objects/src/lib.rs، مترجم لوحده
            مع الشيمات الخمسة مكتوبة كدوال رست.
  bug.cpp   المرجع بالخطوتين الزيادتين اللي اتسحبت (تخطي العلامة العربية
            وفحص 0x) في فرع «صفر بلا بادئة» بلا return 0.

المخرج اللي بيتقاس هو **مؤشر النهاية** (النص الباقي) مش القيمة: بيتطبع
hexًا حتى لا يتحول اختلاف ترميز الطباعة إلى فرق.
"""
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..', '..'))
REF = os.path.join(HERE, 'reference_strtoul.cpp')
LONG = os.path.join(ROOT, 'source/AlifCore/Objects/LongObject.cpp')
LIB = os.path.join(ROOT, 'rust-port/objects/src/lib.rs')

INPUTS = ["00x1F", "  0abc", "12z", "0x", "", "0x1F", "0b101", "0o17",
          "0777", " 42xyz", "0", "0000", "0 x", "00x", "0b2", "1F",
          "0س1F", "00س1F"]
BASES = [0, 10, 16]

CPP_PRELUDE = '''#include <cstdio>
#include <cstring>
#include <cctype>
#include <cerrno>
#include <climits>
#define SIZEOF_LONG 8
#define ALIF_ISSPACE(c) isspace((unsigned char)(c))
#define ALIF_CHARMASK(c) ((unsigned char)(c))
typedef int AlifIntT;
'''

CPP_MAIN = '''
static void print_rest(const char* p) {
	if (p == (const char*)0xdeadbeef) { printf("<untouched>"); return; }
	for (const unsigned char* q = (const unsigned char*)p; *q; q++) printf("%%02x", *q);
}
int main() {
	const char* inputs[] = {%(inputs)s};
	int bases[] = {%(bases)s};
	for (unsigned bi = 0; bi < %(nbases)d; bi++) {
		for (unsigned i = 0; i < sizeof(inputs)/sizeof(inputs[0]); i++) {
			errno = 0;
			char* end = (char*)0xdeadbeef;
			unsigned long v = alifOS_strToULong(inputs[i], &end, bases[bi]);
			printf("base=%%d in=[%%s] val=%%lu rest=[", bases[bi], inputs[i], v);
			print_rest(end);
			printf("] errno=%%d\\n", errno);
		}
	}
	return 0;
}
'''

RS_TAIL = r'''
fn main() {
    let inputs: [&str; %(ninputs)d] = [%(inputs)s];
    let bases: [i32; %(nbases)d] = [%(bases)s];
    for b in bases {
        for inp in inputs {
            let mut buf: Vec<u8> = inp.as_bytes().to_vec();
            buf.push(0);
            unsafe {
                ERRNO_RANGE = false;
                let mut end: *mut u8 = 0xdeadbeef as *mut u8;
                let v = str_to_ulong(buf.as_ptr(), &mut end as *mut *mut u8, b);
                print!("base={} in=[{}] val={} rest=[", b, inp, v);
                if end as usize == 0xdeadbeef {
                    print!("<untouched>");
                } else {
                    let off = (end as usize) - (buf.as_ptr() as usize);
                    for byte in &buf[off..buf.len() - 1] { print!("{:02x}", byte); }
                }
                println!("] errno={}", if ERRNO_RANGE { 34 } else { 0 });
            }
        }
    }
}
'''


def cpp_literals(items):
    return ', '.join('"%s"' % i.replace('\\', '\\\\').replace('"', '\\"') for i in items)


def extract_reference():
    src = open(REF, encoding='utf-8').read().split('\n')
    s = next(i for i, l in enumerate(src) if '_smallMax_[]' in l)
    e = next(i for i in range(s, len(src)) if src[i].strip() == '};')
    small = '\n'.join(src[s:e + 1])
    s2 = next(i for i, l in enumerate(src) if '#if SIZEOF_LONG == 4' in l)
    e2 = next(i for i in range(s2, len(src)) if src[i].strip() == '#endif')
    limit = '\n'.join(src[s2:e2 + 1])
    fs = next(i for i, l in enumerate(src) if l.startswith('unsigned long alifOS_strToULong('))
    fe = next(i for i in range(fs, len(src)) if src[i].strip() == 'return (unsigned long)-1;')
    fend = next(i for i in range(fe, len(src)) if src[i].strip() == '}')
    return small, limit, '\n'.join(src[fs:fend + 1])


def digit_value_table():
    lo = open(LONG, encoding='utf-8').read()
    m = re.search(r'_alifLongDigitValue_\[256\]\s*=\s*\{(.*?)\};', lo, re.S)
    txt = re.sub(r'/\*.*?\*/', '', m.group(1), flags=re.S)
    txt = re.sub(r'//[^\n]*', '', txt)
    nums = [int(x) for x in re.findall(r'-?\d+', txt)]
    if len(nums) != 256:
        sys.exit('digitValue table: expected 256 entries, got %d' % len(nums))
    return nums


def rust_body():
    lib = open(LIB, encoding='utf-8').read().split('\n')
    s = next(i for i, l in enumerate(lib) if l.startswith('unsafe fn str_to_ulong_overflowed'))
    f = next(i for i, l in enumerate(lib) if l.startswith('pub unsafe extern "C" fn alifRustObjects_strToULong'))
    e = next(i for i in range(f, len(lib)) if lib[i] == '}')
    body = '\n'.join(lib[s:e + 1])
    body = body.replace('#[no_mangle]\n', '')
    body = body.replace('pub unsafe extern "C" fn alifRustObjects_strToULong', 'pub unsafe fn str_to_ulong')
    return body


WITHDRAWN_OLD = '''			else {
				/* skip all zeroes... */
				while (*_str == '0')
					++_str;
				while (ALIF_ISSPACE(*_str))
					++_str;
				if (_ptr)
					*_ptr = (char*)_str;
				return 0;
			}'''

WITHDRAWN_NEW = '''			else {
				while (*_str == '0') ++_str;
				while (ALIF_ISSPACE(*_str)) ++_str;
				if ((unsigned char)*_str == 216 or (unsigned char)*_str == 217) { _str++; }
				if ((unsigned char)*_str == 179 or *_str == 'x' or *_str == 'X') {
					if (_alifLongDigitValue_[ALIF_CHARMASK(_str[1])] >= 16) {
						if (_ptr) *_ptr = (char*)_str;
						return 0;
					}
					++_str;
				}
			}'''


def main():
    small, limit, body = extract_reference()
    dv = digit_value_table()
    cpp_tables = '\n'.join([
        small,
        limit,
        'unsigned char _alifLongDigitValue_[256] = {%s};' % ','.join(str(n) for n in dv),
    ])
    cpp_main = CPP_MAIN % {'inputs': cpp_literals(INPUTS), 'bases': ', '.join(str(b) for b in BASES),
                           'nbases': len(BASES)}
    open(os.path.join(HERE, 'ref.cpp'), 'w', encoding='utf-8').write(
        CPP_PRELUDE + cpp_tables + '\n' + body + '\n' + cpp_main)

    if WITHDRAWN_OLD not in body:
        sys.exit('the withdrawn branch pattern is not in the frozen reference any more')
    open(os.path.join(HERE, 'bug.cpp'), 'w', encoding='utf-8').write(
        CPP_PRELUDE + cpp_tables + '\n' + body.replace(WITHDRAWN_OLD, WITHDRAWN_NEW) + '\n' + cpp_main)

    sm_nums = [x.strip() for x in re.sub(r'/\*.*?\*/', '', re.search(
        r'static const unsigned long _smallMax_\[\] = \{(.*?)\};',
        open(REF, encoding='utf-8').read(), re.S).group(1), flags=re.S).split(',') if x.strip()]
    dl = re.search(r'#elif SIZEOF_LONG == 8\s*/\*.*?\*/\s*static const AlifIntT _digitLimit_\[\] = \{(.*?)\};',
                   open(REF, encoding='utf-8').read(), re.S).group(1)
    dl_nums = [int(x) for x in re.findall(r'\d+', re.sub(r'/\*.*?\*/', '', dl, flags=re.S))]

    rs_head = '\n'.join([
        'use std::os::raw::c_int;',
        'type AlifIntT = c_int;',
        'static mut ERRNO_RANGE: bool = false;',
        'static DIGIT_VALUE: [i32; 256] = [%s];' % ','.join(str(n) for n in dv),
        'static SMALL_MAX: [u64; %d] = [%s];' % (
            len(sm_nums), ','.join(n.replace('ULONG_MAX', 'u64::MAX') for n in sm_nums)),
        'static DIGIT_LIMIT: [i32; %d] = [%s];' % (len(dl_nums), ','.join(str(n) for n in dl_nums)),
        '',
        '#[allow(non_snake_case)]',
        'unsafe fn alifRustC_objects_digitValue(c: AlifIntT) -> AlifIntT { DIGIT_VALUE[(c as u8) as usize] }',
        'unsafe fn alifRustC_objects_digitLimit(b: AlifIntT) -> AlifIntT { DIGIT_LIMIT[b as usize] }',
        'unsafe fn alifRustC_objects_smallMax(b: AlifIntT) -> u64 { SMALL_MAX[b as usize] }',
        'unsafe fn alifRustC_objects_isSpaceC(c: AlifIntT) -> AlifIntT { if c == 0x20 || (c >= 0x09 && c <= 0x0d) { 1 } else { 0 } }',
        'unsafe fn alifRustC_objects_setErrnoRange() { ERRNO_RANGE = true; }',
        'const AR_DIGIT1: u8 = 216;',
        'const AR_DIGIT2: u8 = 217;',
        'const AR_X: u8 = 179;',
        'const AR_O: u8 = 133;',
        'const AR_B: u8 = 171;',
        '',
        rust_body(),
    ])
    rs_tail = RS_TAIL % {
        'ninputs': len(INPUTS),
        'inputs': ', '.join('"%s"' % i for i in INPUTS),
        'bases': ', '.join(str(b) for b in BASES),
        'nbases': len(BASES),
    }
    open(os.path.join(HERE, 'ours.rs'), 'w', encoding='utf-8').write(rs_head + rs_tail)
    print('wrote ref.cpp, bug.cpp, ours.rs (%d inputs x %d bases)' % (len(INPUTS), len(BASES)))


if __name__ == '__main__':
    main()

#!/usr/bin/env python3
"""اصنع نسخة من FastSearch.h فيها أثر، بلا مساس بجسم الخوارزمية.

كل إدراج سطر TR أو TR1 بعد قوس دالة أو بعد شرط، فلا يتغيّر منطق. تُقرأ الترويسة
من الشجرة الحقيقية في كل مرة، فلا تنسخ عن الشجرة.
"""
import re
import sys

SRC = sys.argv[1] if len(sys.argv) > 1 else 'source/AlifCore/Include/Main/StringLib/FastSearch.h'
OUT = sys.argv[2] if len(sys.argv) > 2 else '/tmp/fastsearch-trace/FastSearchTrace.h'

src = open(SRC, encoding='utf-8').read()


def insert_after(anchor, line):
    global src
    if anchor not in src:
        raise SystemExit('مرساة غير موجودة: %r' % anchor[:60])
    src = src.replace(anchor, anchor + line, 1)


insert_after('STRINGLIB(findChar)(const STRINGLIB_CHAR* s, AlifSizeT n, STRINGLIB_CHAR ch)\n{\n',
             ' TR("findChar");\n')
insert_after('STRINGLIB(rFindChar)(const STRINGLIB_CHAR* s, AlifSizeT n, STRINGLIB_CHAR ch)\n{',
             '\n TR("rFindChar");')
insert_after('STRINGLIB(twoWay)(const STRINGLIB_CHAR* haystack, AlifSizeT len_haystack,\n\tSTRINGLIB(preWork)* p) {',
             '\n TR("twoWay");')
insert_after('STRINGLIB(twoWayFind)(const STRINGLIB_CHAR* haystack, AlifSizeT len_haystack,\n\tconst STRINGLIB_CHAR* needle, AlifSizeT len_needle) {',
             '\n TR("twoWayFind");')
insert_after('STRINGLIB(twoWayCount)(const STRINGLIB_CHAR* haystack,\n\tAlifSizeT len_haystack, const STRINGLIB_CHAR* needle,\n\tAlifSizeT len_needle, AlifSizeT maxcount) {',
             '\n TR("twoWayCount");')
insert_after('STRINGLIB(defaultFind)(const STRINGLIB_CHAR* s, AlifSizeT n,\n\tconst STRINGLIB_CHAR* p, AlifSizeT m,\n\tAlifSizeT maxcount, int mode) {',
             '\n TR("defaultFind");')
insert_after('STRINGLIB(adaptiveFind)(const STRINGLIB_CHAR* s, AlifSizeT n,\n\tconst STRINGLIB_CHAR* p, AlifSizeT m,\n\tAlifSizeT maxcount, int mode) {',
             '\n TR("adaptiveFind");')
insert_after('STRINGLIB(defaultRfind)(const STRINGLIB_CHAR* s, AlifSizeT n,\n\tconst STRINGLIB_CHAR* p, AlifSizeT m,\n\tAlifSizeT maxcount, int mode) {',
             '\n TR("defaultRfind");')

# التسليم نفسه: يُطبع حين يقع، لا حين يُكتب.
insert_after('\t\t\thits += j + 1;\n\t\t\tif (hits > m / 4 && w - i > 2000) {',
             '\n\t\t\t\tTR1("HANDOFF i=%lld hits=%lld w-i=%lld count=%lld", (long long)i, '
             '(long long)hits, (long long)(w - i), (long long)count);')

# مواضع الاختيار الخمسة، كما هي في نهاية FASTSEARCH.
pairs = [
    ('\t\t\treturn STRINGLIB(defaultFind)(s, n, p, m, maxcount, mode);', 'default'),
    ('\t\t\t\treturn STRINGLIB(twoWayFind)(s, n, p, m);', 'twoway'),
    ('\t\t\t\treturn STRINGLIB(twoWayCount)(s, n, p, m, maxcount);', 'twowaycount'),
    ('\t\t\treturn STRINGLIB(adaptiveFind)(s, n, p, m, maxcount, mode);', 'adaptive'),
    ('\t\treturn STRINGLIB(defaultRfind)(s, n, p, m, maxcount, mode);', 'rsearch'),
]
for anchor, name in pairs:
    if anchor not in src:
        raise SystemExit('مرساة غير موجودة: %r' % anchor)
    indent = anchor[:len(anchor) - len(anchor.lstrip('\t'))]
    src = src.replace(anchor,
                      indent + 'TR1("DISPATCH ' + name + ' n=%lld m=%lld", '
                      '(long long)n, (long long)m, 0, 0);\n' + anchor, 1)

open(OUT, 'w', encoding='utf-8').write(src)
print(OUT)

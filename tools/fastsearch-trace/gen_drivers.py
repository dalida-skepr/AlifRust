#!/usr/bin/env python3
"""ولّد سائقين حول FastSearchTrace.h: واحد لوحدات 8 بت وواحد لوحدات 16 بت.

السائق يقرأ سطورًا من المدخل: النمط، البداية، النهاية، النص، الإبرة، ويستدعي
نفس ما يستدعيه ++C من `findSlice`/`count`، فيطبع الأثر ثم النتيجة.
"""
import sys

TRACE = sys.argv[1] if len(sys.argv) > 1 else '/tmp/fastsearch-trace/FastSearchTrace.h'
OUTDIR = sys.argv[2] if len(sys.argv) > 2 else '/tmp/fastsearch-trace'

TEMPLATE = r'''
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <vector>
#include <string>
#include <iostream>
#include <cstddef>

typedef int64_t AlifSizeT;
typedef int32_t AlifIntT;
typedef %(UTYPE)s U;

#define ALIF_LOCAL_INLINE(_t) static inline _t
#define ALIF_MAX(a,b) ((a)>(b)?(a):(b))
#define ALIF_MIN(a,b) ((a)<(b)?(a):(b))
#define ALIF_SAFE_DOWNCAST(v,w,n) ((n)(v))
#define ALIF_ALIGN_DOWN(p,a) ((void*)((uintptr_t)(p) & ~(uintptr_t)((a)-1)))
#define ALIF_SIZET_MAX INT64_MAX
#define ALIF_UNREACHABLE() __builtin_unreachable()

static void TR(const char* s) { printf("  [%s]\n", s); }
static void TR1(const char* fmt, long long a, long long b, long long c, long long d) {
	printf("  ["); printf(fmt, a, b, c, d); printf("]\n");
}

#define LONG_BIT 64
#define STRINGLIB_IS_UNICODE 1
#define FASTSEARCH trace_fastSearch
#define STRINGLIB(_F) trace_##_F
#define STRINGLIB_SIZEOF_CHAR %(SZ)d
#define STRINGLIB_MAX_CHAR %(MAXCH)s
#define STRINGLIB_CHAR U
#define STRINGLIB_FAST_MEMCHR memchr
#include "%(TRACE)s"
#include "StringLib/Find.h"
#include "StringLib/Count.h"

#define ADJUST_INDICES(_start, _end, _len) \
	do { if (_end > _len) _end = _len; else if (_end < 0) { _end += _len; if (_end < 0) _end = 0; } \
	     if (_start < 0) { _start += _len; if (_start < 0) _start = 0; } } while (0)

static AlifSizeT find_entry(const U* buf, AlifSizeT len1, const U* sub, AlifSizeT len2,
		AlifSizeT start, AlifSizeT end) {
	ADJUST_INDICES(start, end, len1);
	if (end - start < len2) return -1;
	if (len2 == 1) {
		AlifSizeT r = trace_findChar(buf + start, end - start, sub[0]);
		return r == -1 ? -1 : start + r;
	}
	return trace_findSlice(buf, len1, sub, len2, start, end);
}

static AlifSizeT count_entry(const U* buf, AlifSizeT len1, const U* sub, AlifSizeT len2,
		AlifSizeT start, AlifSizeT end) {
	ADJUST_INDICES(start, end, len1);
	if (end - start < len2) return 0;
	return trace_count(buf + start, end - start, sub, len2, ALIF_SIZET_MAX);
}

int main() {
	std::string line;
	while (std::getline(std::cin, line)) {
		if (line.empty()) continue;
		char mode[16]; long long start, end;
		char* p = (char*)line.c_str();
		if (sscanf(p, "%15[^,],%lld,%lld", mode, &start, &end) != 3) { printf("BAD LINE\n"); continue; }
		char* h = strstr(p, ",hay:");
		char* nd = strstr(p, ",needle:");
		if (!h || !nd) { printf("BAD LINE\n"); continue; }
		std::vector<U> hay, needle;
		auto parse = [](char* s, char* stop, size_t skip, std::vector<U>& out) {
			s += skip;
			while (s < stop) {
				out.push_back((U)strtoul(s, &s, 10));
				if (s < stop && *s == '.') { s++; continue; }
				break;
			}
		};
		parse(h, nd, 5, hay);
		parse(nd, nd + strlen(nd), 8, needle);
		printf("%s start=%lld end=%lld n=%zu m=%zu -> ", mode, start, end, hay.size(), needle.size());
		AlifSizeT r = 0;
		if (mode[0] == 'f')
			r = find_entry(hay.data(), (AlifSizeT)hay.size(), needle.data(), (AlifSizeT)needle.size(), (AlifSizeT)start, (AlifSizeT)end);
		else
			r = count_entry(hay.data(), (AlifSizeT)hay.size(), needle.data(), (AlifSizeT)needle.size(), (AlifSizeT)start, (AlifSizeT)end);
		printf("RESULT %lld\n", (long long)r);
	}
	return 0;
}
'''
for name, utype, sz, maxch in [('u8', 'uint8_t', 1, '0xFFu'), ('u16', 'uint16_t', 2, '0xFFFFu')]:
    t = (TEMPLATE.replace('%(UTYPE)s', utype).replace('%(SZ)d', str(sz))
         .replace('%(MAXCH)s', maxch).replace('%(TRACE)s', TRACE))
    path = '%s/drv_%s.cpp' % (OUTDIR, name)
    open(path, 'w').write(t)
    print(path)

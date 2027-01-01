#!/bin/sh
# Conformance runner: run every tests/conformance/*.alif AND every tests/*.alif
# through two builds and compare stdout, stderr and exit code exactly. An
# optional third binary - the published release, normally - is compared against
# the reference the same way and reported on its own line, because a pipeline
# difference is not a port difference and the two must never be added together.
#
# Usage: scripts/conformance.sh <reference> <candidate> [label] [third]
#
# THE SCOPE CHANGED ON 2026-12-29, deliberately, and the old number is kept here
# so nobody reads the new one as a regression:
#   before: tests/conformance only -> 470 programs, 466 same / 4 differ
#   after:  tests/conformance + tests -> 560 programs, 554 same / 6 differ
# The two extra differences are conf328_int_percent and conf430_format_specifiers,
# the stale pins for the % / format-specifier divergence the string and formatter
# lane owns; they are documented in scripts/conformance_known_diffs.txt. The
# reason for the change: the 90 programs under tests/ were compared against their
# own .expected by the gate, but nothing compared them BUILD AGAINST BUILD, so a
# divergence there could only ever surface as a stale expectation on one build.
# A coverage hole that depends on remembering a flag is the same hole with a
# shorter fuse. ALIF_CONF_EXTRA=conf narrows the walk back to tests/conformance
# for anyone reproducing an older number.
#
# Each program runs in a private directory that holds a copy of the corpus, so a
# program that writes a file cannot touch the tree and a program that imports a
# module sitting beside it resolves the same way in every build.
#
# Memory addresses are normalised only when both sides printed the same number
# of them in that stream, and then each is replaced by its position (<addr1>,
# <addr2> ...). A build that prints a different number of objects stays a diff.
#
# SPLIT RUNS: the full sweep is ~1038 programs x 2 builds and does not fit one
# command window, so it is normally run in 3-4 batches. **Each batch needs its own
# output file.** Two batches appending to the same file, or a count taken by adding
# a partial run to another partial run, gives a random number - that is how the
# modules lane reported 722 differences that did not exist. Sum `same` and `DIFF`
# lines only across complete batches, and only if every batch covers disjoint
# programs.
#
# A difference is a finding, not a failure of this script: it prints the program,
# both sides, and where the full diff was kept. Nothing is fixed here.
set -u
ORIG="$(pwd)"
cd "$(dirname "$0")/.." || exit 2
ROOT="$(pwd)"

REF="${1:-}"
CAND="${2:-}"
LABEL="${3:-conf}"
THIRD="${4:-}"
if [ -z "$REF" ] || [ -z "$CAND" ]; then
	echo "usage: scripts/conformance.sh <reference> <candidate> [label] [third]" >&2
	exit 2
fi
case "$REF" in /*) ;; *) REF="$ORIG/$REF" ;; esac
case "$CAND" in /*) ;; *) CAND="$ORIG/$CAND" ;; esac
if [ -n "$THIRD" ]; then
	case "$THIRD" in /*) ;; *) THIRD="$ORIG/$THIRD" ;; esac
fi
# RESUME: السويب الكامل لا يدخل نافذة أمر واحدة، والسكربت كان يبدأ من الصفر كل مرة.
# ALIF_CONF_RESULTS=path يفعّل الاستئناف: سطر لكل برنامج مع md5 الثنائي والالتزام،
# وملف نتائج لثنائي أو التزام مختلف يُرفض صراحة. أي برنامج بلا سطر = غير مقيس.
RESULTS="${ALIF_CONF_RESULTS:-}"
resumed=0
if [ -n "$RESULTS" ]; then
	CAND_MD5=$(md5sum "$CAND" | awk '{print $1}')
	CAND_COMMIT=$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo "?")
	HEADER="# binary=$CAND_MD5 commit=$CAND_COMMIT"
	if [ -f "$RESULTS" ]; then
		first=$(head -1 "$RESULTS")
		if [ "$first" != "$HEADER" ]; then
			echo "conformance: ملف النتائج لثنائي/التزام مختلف - لا جمع بين تشغيلين" >&2
			echo "  في الملف: $first" >&2
			echo "  الحالي:   $HEADER" >&2
			exit 3
		fi
	else
		echo "$HEADER" > "$RESULTS"
	fi
fi

for b in "$REF" "$CAND" $THIRD; do
	[ -x "$b" ] || { echo "conformance: no executable at $b" >&2; exit 2; }
done

# نسخة واحدة في المرة: بعض البرامج تكتب على مسارات مطلقة (/tmp/alif_objio25.txt)،
# وعزل المجلد يحمي المسارات النسبية وحدها. تشغيلان متزامنان تخانقا مرة على نفس
# الملف وطلعا فرقين وهميين كلّفوا bisect كامل. القفل على اسم التسمية، فتشغيل
# بتسمية تانية مسموح ومقصود (ثنائي آخر).
LOCKFILE="${TMPDIR:-/tmp}/alif-conformance-$LABEL.lock"
exec 9>"$LOCKFILE"
if ! flock -n 9; then
	echo "conformance: نسخة أخرى تعمل بنفس التسمية ($LABEL) - القفل $LOCKFILE مشغول" >&2
	exit 4
fi
WORK=$(mktemp -d) || exit 2
trap 'rm -rf "$WORK"' EXIT
DIFFS="/tmp/alif-conformance-$LABEL"
rm -rf "$DIFFS"
mkdir -p "$DIFFS"

# The header names what was actually compared. A comparison against a binary
# that is not the one you think you built is the commonest way to get a false
# difference, so the commit, the path, the build time and whether the Rust lexer
# is in the binary are printed before the first program.
commit_of() {
	( cd "$ROOT" && git describe --always --dirty 2>/dev/null ) || echo unknown
}
rust_lexer() {
	nm "$1" 2>/dev/null | grep -c "alifRustTokenizer_get"
}

# A binary older than the sources it claims to be built from is the commonest way
# a conformance result ends up measuring yesterday's code, so the header counts
# the sources newer than each binary and prints the number.
sources_newer() {
	find "$ROOT/source" "$ROOT/rust-port" \( -name '*.cpp' -o -name '*.h' -o -name '*.rs' \) 2>/dev/null |
		grep -v 'FrozenModules/' |
		grep -v 'GetPath\.h$' |
		while IFS= read -r f; do
			[ "$f" -nt "$1" ] && echo "$f"
		done | wc -l
}

provenance() {
	printf "%s  (%s, rust-lexer=%s, sources newer than the binary=%s)" \
		"$1" "$(date -r "$1" '+%Y-%m-%d %H:%M:%S')" "$(rust_lexer "$1")" "$(sources_newer "$1")"
}

ref_lexer=$(rust_lexer "$REF")
cand_lexer=$(rust_lexer "$CAND")
echo "== conformance run [$LABEL]"
echo "   tree:      $(commit_of)  (uncommitted files: $(cd "$ROOT" && git status --porcelain 2>/dev/null | wc -l))"
echo "   reference: $(provenance "$REF")"
echo "   reference side: an archived binary, not a rebuild - the C++ eval loop was deleted at 3e369395, so the reference is frozen at d4d5688c (archived md5 c6b7d52a)"
echo "   candidate: $(provenance "$CAND")"
if [ -n "$THIRD" ]; then
	echo "   third:     $(provenance "$THIRD")  [a stripped release carries no symbols, so rust-lexer=0 there means nothing]"
fi
if [ "$ref_lexer" != 0 ] && [ "$cand_lexer" = 0 ]; then
	echo "conformance: the reference runs the Rust lexer and the candidate does not - the candidate is not the build you meant to compare" >&2
	exit 2
fi
echo

norm() {
	sed -e "s|$ROOT|<repo>|g" -e "s|$WORK|<work>|g"
}

ADDRESS_RE='0x[0-9a-f][0-9a-f]*'
normalise_addresses() {
	src=$1
	dst=$2
	i=1
	: >"$dst"
	while IFS= read -r line || [ -n "$line" ]; do
		out=""
		rest=$line
		while :; do
			case "$rest" in
				*0x*) ;;
				*) out="$out$rest"; break ;;
			esac
			pre=${rest%%0x*}
			tail=${rest#*0x}
			head=$(printf '%s' "$tail" | sed 's/[^0-9a-f].*//')
			rest=${tail#"$head"}
			out="$out$pre<addr$i>"
			i=$((i + 1))
		done
		printf '%s\n' "$out" >>"$dst"
	done <"$src"
	return 0
}

run_one() {
	bin=$1
	prog=$2
	dir=$3
	mkdir -p "$dir"
	# Only what this program can reach is copied: the program itself, the module
	# files, and any corpus program it names in an import line (the circular pair
	# imports each other). Copying the whole corpus beside every program was
	# quadratic in program count and made the sweep outgrow a single run.
	cp "$prog" "$dir/" 2>/dev/null
	# A module file is not a test program: the corpus keeps modules in a
	# subfolder and they are copied beside each program, so an import resolves
	# the same way in every build without the runner treating a module as a test.
	cp "$ROOT"/tests/conformance/modules/*.alif "$dir/" 2>/dev/null
	grep -oE '(استورد|من)[[:space:]]+[^[:space:]]+' "$prog" 2>/dev/null |
		awk '{print $2}' | sort -u |
		while IFS= read -r mod; do
			cp "$ROOT/tests/conformance/$mod.alif" "$dir/" 2>/dev/null
		done
	mkdir -p "$dir/tmp"
	( cd "$dir" && TMPDIR="$dir/tmp" timeout 60 "$bin" "$(basename "$prog")" >out.txt 2>err.txt </dev/null; echo "rc=$?" >rc.txt )
	sed "s|$dir|<run>|g" "$dir/out.txt" | norm >"$dir/out.norm"
	sed "s|$dir|<run>|g" "$dir/err.txt" | norm >"$dir/err.norm"
}

# Compare one run directory against the reference's, normalising addresses only
# when both sides printed the same number of them.
compare_to_ref() {
	dir=$1
	for stream in out err; do
		nref=$(grep -o "$ADDRESS_RE" "$a/$stream.norm" | wc -l)
		nother=$(grep -o "$ADDRESS_RE" "$dir/$stream.norm" | wc -l)
		if [ "$nref" -gt 0 ] && [ "$nref" = "$nother" ]; then
			normalise_addresses "$dir/$stream.norm" "$dir/$stream.cmp"
		else
			cp "$dir/$stream.norm" "$dir/$stream.cmp"
		fi
	done
	if cmp -s "$a/out.cmp" "$dir/out.cmp" && cmp -s "$a/err.cmp" "$dir/err.cmp" && cmp -s "$a/rc.txt" "$dir/rc.txt"; then
		return 0
	fi
	return 1
}

same=0
differ=0
third_differ=0
failed_list=""
third_list=""
# The corpus under tests/conformance is walked always. tests/*.alif is a second,
# older series: the gate compares it against its own .expected, but nothing
# compared those programs BUILD AGAINST BUILD until ALIF_CONF_EXTRA=tests was
# added - so a divergence there could only ever show up as a stale expectation
# on one build, never as the two builds disagreeing. Opt-in, because it changes
# the counts a baseline is read against.
SETS="$ROOT/tests/conformance/*.alif $ROOT/tests/*.alif"
case "${ALIF_CONF_EXTRA:-}" in
	conf) SETS="$ROOT/tests/conformance/*.alif" ;;
esac
for prog in $SETS; do
	[ -f "$prog" ] || continue
	name=$(basename "$prog" .alif)
	# مفتاح الاستئناف مسار البرنامج بالنسبة للجذر، لا اسمه المجرّد: برنامجان بنفس
	# الاسم في tests/ وtests/conformance/ برنامجان مختلفان ولا يجوز أن يُحسب أحدهما
	# عن الآخر.
	key=${prog#"$ROOT"/}
	# مفتاح الاستئناف هو اسم البرنامج وحده، فبرنامجان بنفس الاسم في tests/ وtests/conformance/
	# (وهما متطابقان بايت-بايت) يُقاس أحدهما مرة واحدة. أي تكرار بغير التطابق لازم يُقاس يدويًا.
	if [ -n "$RESULTS" ] && grep -qF "$key|" "$RESULTS"; then
		resumed=$((resumed + 1))
		continue
	fi
	a="$WORK/$name/ref"
	b="$WORK/$name/cand"
	run_one "$REF" "$prog" "$a"
	run_one "$CAND" "$prog" "$b"
	for stream in out err; do
		nref=$(grep -o "$ADDRESS_RE" "$a/$stream.norm" | wc -l)
		ncand=$(grep -o "$ADDRESS_RE" "$b/$stream.norm" | wc -l)
		if [ "$nref" -gt 0 ] && [ "$nref" = "$ncand" ]; then
			normalise_addresses "$a/$stream.norm" "$a/$stream.cmp"
			normalise_addresses "$b/$stream.norm" "$b/$stream.cmp"
		else
			cp "$a/$stream.norm" "$a/$stream.cmp"
			cp "$b/$stream.norm" "$b/$stream.cmp"
		fi
	done
	if cmp -s "$a/out.cmp" "$b/out.cmp" && cmp -s "$a/err.cmp" "$b/err.cmp" && cmp -s "$a/rc.txt" "$b/rc.txt"; then
		same=$((same + 1))
		echo "same $name"
		[ -n "$RESULTS" ] && echo "$key|same" >> "$RESULTS"
	else
		differ=$((differ + 1))
		failed_list="$failed_list $name"
		echo "DIFF $name"
		{
			echo "=== $name"
			echo "--- reference: $(cat "$a/rc.txt")"
			echo "--- candidate: $(cat "$b/rc.txt")"
			echo "--- addresses: reference $nref, candidate $ncand (normalised only when equal)"
			diff -u "$a/out.cmp" "$b/out.cmp" | sed 's/^/stdout /'
			diff -u "$a/err.cmp" "$b/err.cmp" | sed 's/^/stderr /'
		} >"$DIFFS/$name.diff"
		[ -n "$RESULTS" ] && echo "$key|diff|$(sed -n '2p' "$DIFFS/$name.diff" 2>/dev/null)" >> "$RESULTS"
		head -20 "$DIFFS/$name.diff" | sed 's/^/    /'
	fi
	if [ -n "$THIRD" ]; then
		c="$WORK/$name/third"
		run_one "$THIRD" "$prog" "$c"
		if ! compare_to_ref "$c"; then
			third_differ=$((third_differ + 1))
			third_list="$third_list $name"
			echo "THIRD-DIFF $name"
			{
				echo "=== $name (third binary against the reference)"
				echo "--- reference: $(cat "$a/rc.txt")"
				echo "--- third:     $(cat "$c/rc.txt")"
				diff -u "$a/out.cmp" "$c/out.cmp" | sed 's/^/stdout /'
				diff -u "$a/err.cmp" "$c/err.cmp" | sed 's/^/stderr /'
			} >"$DIFFS/$name.third.diff"
		fi
	fi
done

echo
if [ -n "$RESULTS" ]; then
	recorded=$(grep -vc '^#' "$RESULTS")
	total_programs=$(ls $SETS 2>/dev/null | wc -l)
	# «N/N ناجح» على كوربس ناقص رقم أخضر كاذب: المقام من القرص يكبر ويكبر معه البسط.
	# المقام الثابت هو scripts/corpus-manifest.txt، وصفر برنامج = فشل لا نجاح.
	if [ "$total_programs" -eq 0 ]; then
		echo "[$LABEL] FAIL: صفر برنامج في مجموعة القياس - الكوربس غائب، لا شيء مقيس" >&2
		exit 1
	fi
	if [ -f "$ROOT/scripts/corpus-manifest.txt" ]; then
		_man=$(grep -c "tests/conformance/" "$ROOT/scripts/corpus-manifest.txt")
		if [ "$total_programs" -lt "$_man" ]; then
			echo "[$LABEL] FAIL: $total_programs برنامجًا في مجموعة القياس والمانيفست يسجّل $_man - كوربس ناقص" >&2
			exit 1
		fi
	fi
	echo "[$LABEL] results file: $recorded of $total_programs programs recorded, $resumed resumed, $((total_programs - recorded)) still unmeasured"
fi
echo "[$LABEL] same: $same  differ: $differ"
if [ -n "$THIRD" ]; then
	echo "[$LABEL] the third binary differs from the reference on $third_differ of them"
fi
if [ "$differ" -eq 0 ] && [ "$third_differ" -eq 0 ]; then
	exit 0
fi
echo "findings kept in $DIFFS:"
for n in $failed_list; do echo "  $n.diff"; done
for n in $third_list; do echo "  $n.third.diff"; done
exit 1

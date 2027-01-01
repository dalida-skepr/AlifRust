# cargo يُثبَّت في $HOME/.cargo/bin ولا يكون على PATH في صدفة جديدة، فيسقط
# `make release` بالرمز 127 عند أول استدعاء له. يُضاف هنا مرة واحدة بدل أن
# تكتشفه كل شريحة على حدة. ومسار الأدوات في هذه الشجرة يُقدَّم إن وُجد.
CARGO_HOME ?= $(HOME)/.cargo
export PATH := $(CARGO_HOME)/bin:/workspace/toolchain/cargo/bin:$(PATH)

CPP = c++ # المترجم
CPPFLAGS = -std=c++20 -MMD -MP
RELEASE_FLAGS = -O2 -w
DEBUG_FLAGS = -O0 -g
LDFLAGS = 

# -g تخزين معلومات debug
# -Wall طباعة معظم التنبيهات
# -w عدم طباعة التنبيهات

SOURCE_DIR = ../source
# RUST_TARGET is the one knob for a cross build: android passes
# aarch64-linux-android and every crate builds for it. The per-crate variables
# still work and default to it, so naming one crate cannot leave the rest building
# for the host - which is how the android link died on libalif_objects.a, then on
# libalif_eval.a the moment that one was fixed.
RUST_TARGET ?=
USTR_TARGET ?= $(RUST_TARGET)
OBJECTS_TARGET ?= $(RUST_TARGET)
RUNTIME_TARGET ?= $(RUST_TARGET)
CRATE_TARGETDIR = $(if $(RUST_TARGET),$(RUST_TARGET)/)release

# Every crate's archive lives under its own target dir, and a cross build moves
# that dir. One shape, one line per crate, so no crate can be left on the host path
# by accident.
LEXER_LIBDIR = $(RUSTPORT_DIR)/abiport/target/$(CRATE_TARGETDIR)
PARSER_LIBDIR = $(RUSTPORT_DIR)/parser/target/$(CRATE_TARGETDIR)
COMPILER_LIBDIR = $(RUSTPORT_DIR)/compiler/target/$(CRATE_TARGETDIR)
EVAL_LIBDIR = $(RUSTPORT_DIR)/eval/target/$(CRATE_TARGETDIR)
CLI_LIBDIR = $(RUSTPORT_DIR)/cli/target/$(CRATE_TARGETDIR)
MODULES_LIBDIR = $(RUSTPORT_DIR)/modules/target/$(CRATE_TARGETDIR)
TYPES_LIBDIR = $(RUSTPORT_DIR)/types/target/$(CRATE_TARGETDIR)

BUILD_DIR = build
OBJ_DIR = $(BUILD_DIR)/obj
TARGET_FREEZE =  $(BUILD_DIR)/freezemodule
TARGET_ALIF = $(BUILD_DIR)/alif
TARGET_FROZEN_MODULES = FrozenModules
MACHDEP = لينكس
SOABI=alif-010


ifeq ($(shared), 1)
	CPPFLAGS += -fPIC
	LDFLAGS += -rdynamic -ldl
endif

ifeq ($(asan), 1)
	LDFLAGS += -fsanitize=address
endif

# debugbuild=1: بناء تتبّع - بلا تحسين، برموز كاملة، ومعه معالج الانهيار
# tools/crashtrace (يُربط فقط هنا) و-rdynamic حتى تظهر أسماء الدوال في التتبّع.
# الكائنات في مجلد الإصدار نفسه، فالانتقال بين البناءين يستلزم حذفها أولًا:
# scripts/build-debug.sh يفعل ذلك كاملًا.
ifeq ($(debugbuild), 1)
	RELEASE_FLAGS = -O0 -g -fno-omit-frame-pointer
	LDFLAGS += -rdynamic
	CRASHTRACE_OBJ = $(BUILD_DIR)/crashtrace.o
endif

# USE_RUST_LEXER=1: use the Rust port of the lexer (alif-lexer-abi) instead of
# the C++ alifTokenizer_get. The C++ one stays in the binary as
# alifTokenizer_get_cpp, so both lexers remain reachable.
RUSTPORT_DIR = ../rust-port
RUSTLEX_DIR = $(RUSTPORT_DIR)/abiport
# الأعلام التي يُبنى بها الإصدار، كافتراضٍ **قبل** كل `ifeq` يقرأها. make يقيّم
# `ifeq` بالترتيب، فمتغيّر يُضبط بعد الشرط لا يراه. وبلا هذه الافتراضات يبني
# `make release` مجرّدًا شجرةً نصفها رست ونصفها ++C: `ALIF_RUST_RUNTIME` مفعّل
# افتراضيًا فيستبدل أجسام ++C بنداءات رست، بينما كريتات الـparser/compiler/ustr
# لا تُبنى ولا تُربط، فيسقط الربط بعشرات `undefined reference`. أي رقم بوابة من
# بناء كهذا ليس رقمًا. القيم هنا مطابقة لـ`MAKE_FLAGS` في `scripts/build-release.sh`.
USE_RUST_LEXER ?= 1
USE_RUST_PARSER ?= 1
USE_RUST_COMPILER ?= 1
USE_RUST_EVAL ?= 1
USE_RUST_CLI ?= 1
USE_RUST_USTR ?= 1
USE_RUST_MODULES ?= 1

ifeq ($(USE_RUST_LEXER), 1)
	RUSTLEX_FILTER = $(OBJ_DIR)/AlifCore/Objects/AlifLexer.o
	RUSTLEX_OBJ = $(BUILD_DIR)/AlifLexer_rustlex.o
	RUSTLEX_LIBS = $(RUSTLEX_DIR)/shim.o $(RUSTLEX_OBJ) $(RUSTLEX_DIR)/lexer_switch.o -Wl,--start-group $(LEXER_LIBDIR)/libalif_lexer_abi.a -Wl,--end-group
	RUSTLEX_PREP = cp -f $(OBJ_DIR)/AlifCore/Objects/AlifLexer.o $(RUSTLEX_OBJ) && objcopy --redefine-sym _Z17alifTokenizer_getP10TokenStateP9AlifToken=alifTokenizer_get_cpp $(RUSTLEX_OBJ) && $(CPP) $(CPPFLAGS) $(INCLUDES) -c $(RUSTLEX_DIR)/lexer_switch.cpp -o $(RUSTLEX_DIR)/lexer_switch.o
else
	RUSTLEX_FILTER =
	RUSTLEX_LIBS =
	RUSTLEX_PREP = true
endif

# USE_RUST_PARSER=1: run the parser rules ported to Rust (alif-parser crate).
# The C++ rules stay in the binary; only the file-input entry point switches.
PARSER_DIR = $(RUSTPORT_DIR)/parser
ifeq ($(USE_RUST_PARSER), 1)
	RUSTPARSE_DEF = -DALIF_RUST_PARSER=1
	RUSTPARSE_LIBS = $(PARSER_DIR)/bridges.o -Wl,--start-group $(PARSER_LIBDIR)/libalif_parser.a -Wl,--end-group
else
	RUSTPARSE_DEF =
	RUSTPARSE_LIBS =
endif

# USE_RUST_COMPILER=1: run the compiler unit ported to Rust (alif-compiler crate).
# compiler_switch.cpp owns every symbol the crate exports and forwards to it; the
# C++ definitions stay in the binary under <name>_cpp. The five symbols the crate
# does not export (_alifAST_compile, _alifCompiler_error, _alifCompile_astOptimize,
# _alifCompiler_dictAddObj, _alifCompiler_constCacheMergeOne) stay C++ for now.
COMPILER_DIR = $(RUSTPORT_DIR)/compiler
ifeq ($(USE_RUST_COMPILER), 1)
	RUSTC_FILTER = $(OBJ_DIR)/AlifCore/Objects/AlifCompile.o
	RUSTC_OBJ = $(BUILD_DIR)/AlifCompile_rustc.o
	RUSTC_LIBS = -Wl,--allow-multiple-definition $(COMPILER_DIR)/bridges.o $(COMPILER_DIR)/bridges_extra.o $(COMPILER_DIR)/bridges_extra_gen.o $(COMPILER_DIR)/symtable_bridges.o $(COMPILER_DIR)/bridges_codegen.o $(RUSTC_OBJ) $(COMPILER_DIR)/compiler_switch.o -Wl,--start-group $(COMPILER_LIBDIR)/libalif_compiler.a -Wl,--end-group
	RUSTC_PREP = $(COMPILER_DIR)/switch_prep.sh $(OBJ_DIR)/AlifCore/Objects/AlifCompile.o $(RUSTC_OBJ) "$(CPP)" $(CPPFLAGS) $(INCLUDES)
else
	RUSTC_FILTER =
	RUSTC_LIBS =
	RUSTC_PREP = true
endif

# USE_RUST_EVAL افتراضه 1: حلقة ++C حُذفت، فلا بناء معنى له بدونها. الحارس أدناه
# يبقى لما هو مستحيل فعلًا، لا ليعلّم أحدًا أن يمرّر علمًا.
USE_RUST_EVAL ?= 1
# USE_RUST_EVAL=1: run the interpreter loop ported to Rust (alif-eval crate).
# eval_switch.cpp owns alifEval_evalFrameDefault and forwards to the crate; the
# C++ loop stays in the binary as alifEval_evalFrameDefault_cpp, so the C++ path
# is still the default and still reachable by dropping the flag.
# Right now the crate's entry point is a passthrough to that C++ function: the
# wiring is real and gated, the handlers move across one at a time.
EVAL_DIR = $(RUSTPORT_DIR)/eval

# الحارس يسأل الشجرة لا الالتزام: ما دامت AlifEval.cpp تعرّف الحلقة فالبناء بلا
# المفتاح مشروع (كل شجرة قبل 3e369395). وإن لم تكن، فلا شيء يُربط، والرسالة تقول
# إن المرجع صار مؤرشفًا بدل أن تترك من يبني يطارد رابطًا لم يعد له وجود.
# النمط في متغيّر: make يعدّ الأقواس في النص الخام، فقوسٌ داخل $(shell ...)
# يقطع الاستدعاء عند أول ')'. المتغيّر يُوسَّع بعد التحليل فلا يعدّ.
CPP_LOOP_PATTERN := alifEval_evalFrameDefault(AlifThread
CPP_LOOP_PRESENT := $(shell grep -c '$(CPP_LOOP_PATTERN)' $(SOURCE_DIR)/AlifCore/Objects/AlifEval.cpp 2>/dev/null || echo 0)
ifneq ($(USE_RUST_EVAL), 1)
ifneq ($(filter 0,$(CPP_LOOP_PRESENT)),)
$(error the C++ eval loop was deleted at 3e369395, so a build without USE_RUST_EVAL=1 cannot link. The reference is frozen: commit d4d5688c, archived binary md5 c6b7d52a6776c41ccaffe8c3f204af7a, 8353304 bytes. Measure divergences against that archive; do not rebuild it)
endif
endif

ifeq ($(USE_RUST_EVAL), 1)
	RUSTE_FILTER = $(OBJ_DIR)/AlifCore/Objects/AlifEval.o
	RUSTE_OBJ = $(BUILD_DIR)/AlifEval_rustc.o
	RUSTE_LIBS = -Wl,--allow-multiple-definition $(RUSTE_OBJ) $(EVAL_DIR)/bridges.o $(EVAL_DIR)/eval_switch.o -Wl,--start-group $(EVAL_LIBDIR)/libalif_eval.a -Wl,--end-group
	RUSTE_PREP = $(EVAL_DIR)/switch_prep.sh $(OBJ_DIR)/AlifCore/Objects/AlifEval.o $(RUSTE_OBJ) "$(CPP)" $(CPPFLAGS) $(INCLUDES)
else
	RUSTE_FILTER =
	RUSTE_LIBS =
	RUSTE_PREP = true
endif

# الافتراضي **قبل** `ifeq` الذي يقرأه: make يقيّم `ifeq` بالترتيب، فمتغيّر يُضبط
# بعده لا يراه الشرط. بدون هذا السطر `TYPES_DEPS` تبقى فارغة و`types_switch.o` لا
# يُبنى، فيسقط الربط بـ`undefined reference to alifType_isSubType`.
USE_RUST_TYPES ?= 1

# USE_RUST_TYPES=1: the type object's creation and allocation surface, ported.
# TypeObject.o is filtered out of the link and TypeObject_rustc.o takes its place,
# with the ported symbols renamed to <name>_cpp so the C++ path stays reachable.
TYPES_DIR = $(RUSTPORT_DIR)/types
ifeq ($(USE_RUST_TYPES), 1)
	TYPES_FILTER = $(OBJ_DIR)/AlifCore/Objects/TypeObject.o
	TYPES_OBJ = $(BUILD_DIR)/TypeObject_rustc.o
	TYPES_LIBS = -Wl,--allow-multiple-definition $(TYPES_DIR)/types_switch.o $(TYPES_OBJ) $(TYPES_DIR)/bridges.o -Wl,--start-group $(TYPES_LIBDIR)/libalif_types.a -Wl,--end-group
	TYPES_DEPS = $(TYPES_DIR)/types_switch.o $(TYPES_DIR)/bridges.o $(TYPES_LIBDIR)/libalif_types.a
	# الواجهة تُصدَّر من types_switch.o وحده، وTypeObject_rustc.o يحمل غلافًا
	# ضعيفًا للاسم نفسه. و--allow-multiple-definition يأخذ أول تعريف يجده،
	# فتقديم الغلاف الضعيف في الترتيب يُلغي القوي ويترك المنفذ ميتًا.
	# types_switch.o لا يبنيه make بل السكربت في آخر سطر منه، وبالأعلام الممرَّرة
	# هنا. فتعريف الاسم يجب أن يمرّ في هذا السطر: قاعدة هدف على الكائن نفسه
	# لا تصل إليه أبدًا.
	TYPES_PREP = $(TYPES_DIR)/switch_prep.sh $(OBJ_DIR)/AlifCore/Objects/TypeObject.o $(TYPES_OBJ) "$(CPP)" $(CPPFLAGS) -DALIF_RUST_TYPES=1 $(INCLUDES)
else
	TYPES_FILTER =
	TYPES_DEPS =
	TYPES_LIBS =
	TYPES_PREP = true
endif

# USE_RUST_USTR=1: دوال النص المنقولة إلى رست. يُترجم UStrObject.cpp بالتعريف
# ALIF_RUST_USTR وحده، فالأغلفة فيه تنادي رست، ويُستبدل كائنُه بـUStrObject_rustc.o
# الذي تعيد ustr_switch_prep.sh تسمية الدوال المأخوذة فيه إلى <الاسم>_cpp.
# The flag is permanent, not a build option: the C++ formatter under the #else in
# UStrObject.cpp is on its way out, and a switch nobody turns off is a switch
# nobody tests. The define reaches UStrObject.o alone through its own compile
# rule. The strings code has its own crate (rust-port/ustr), so this links only
# that and the default build stays pure C++ everywhere else - the reference every
# ratio in this project is measured against.
USTR_DIR = $(RUSTPORT_DIR)/ustr
USTR_FILTER = $(OBJ_DIR)/AlifCore/Objects/UStrObject.o
USTR_OBJ = $(BUILD_DIR)/UStrObject_rustc.o
USTR_DEF = -DALIF_RUST_USTR=1
USTR_PREP = $(USTR_DIR)/switch_prep.sh $(OBJ_DIR)/AlifCore/Objects/UStrObject.o $(USTR_OBJ) "$(CPP)" $(CPPFLAGS) $(INCLUDES)
USTR_LIBS = -Wl,--allow-multiple-definition $(USTR_OBJ) $(USTR_OBJDEPS) -Wl,--start-group $(USTR_LIBDIR)/libalif_ustr.a -Wl,--end-group

# USTR_TARGET names the Rust target for a cross build (android passes
# aarch64-linux-android); empty means the host.
ifneq ($(USTR_TARGET),)
	USTR_LIBDIR = $(USTR_DIR)/target/$(USTR_TARGET)/release
else
	USTR_LIBDIR = $(USTR_DIR)/target/release
endif

# The strings crate is part of the default build now, so building it is the
# Makefile's job, not something every caller has to remember to do first. A job
# that ran make release without rust-port/build.sh used to fail with "cannot find
# ../rust-port/ustr/target/release/libalif_ustr.a".
# بناء كريت رست مع حارس صدأ الأرشيف.
# cargo يرد «fresh» لأسباب لا تُرى من make: ملف .rs داخل مجلد الكريت لا يدخله
# الـcrate، أو أرشيف من هدف/عَلم بناء آخر. حينها «ينجح» البناء والربط يأخذ
# أرشيفًا قديمًا، والبصمة لا تتحرك - وهو أسوأ من فشل لأنه يُقرأ أخضر.
# الحارس: إن كان مصدر أحدث من الأرشيف **ولم يتغيّر** الأرشيف بعد cargo، فافشل
# وسمِّ الملف. هذا يمسك «cargo رد fresh» لا «cargo لم يُنادَ» فقط.
define rust_build_guarded
	@_a=$(2); _b=$$(stat -c %Y "$$_a" 2>/dev/null || echo 0); \
	( cd $(1) && cargo build --release $(3) ) || exit 1; \
	_n=$$(ls -t $(4) 2>/dev/null | head -1); \
	if [ -n "$$_n" ] && [ "$$_n" -nt "$$_a" ] && [ "$$(stat -c %Y "$$_a" 2>/dev/null || echo 0)" = "$$_b" ]; then \
		echo "FATAL: $$_a was not rebuilt by cargo although $$_n is newer." >&2; \
		echo "  The crate does not compile that file, or this archive belongs to another target/profile. Refusing to link a stale archive." >&2; \
		exit 1; \
	fi
endef

$(USTR_LIBDIR)/libalif_ustr.a: $(wildcard $(USTR_DIR)/src/*.rs) $(USTR_DIR)/Cargo.toml
	@echo "== cargo: ustr $(USTR_TARGET)"
	$(call rust_build_guarded,$(USTR_DIR),$(USTR_LIBDIR)/libalif_ustr.a,$(if $(USTR_TARGET),--target $(USTR_TARGET),),$(wildcard $(USTR_DIR)/src/*.rs) $(USTR_DIR)/Cargo.toml)

$(USTR_DIR)/bridges.o: $(USTR_DIR)/bridges.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

$(USTR_DIR)/switch.o: $(USTR_DIR)/switch.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

# Every .cpp in the crate directory, derived. Two names were listed here, and the
# second family to land in a crate (tuple, in objects) found the list short: make
# then built the archive and linked a bridges.o nobody had a rule for. A wildcard
# cannot fall behind the crate.
USTR_CXX = $(wildcard $(USTR_DIR)/*.cpp)
USTR_OBJDEPS = $(USTR_CXX:.cpp=.o)
$(USTR_DIR)/%.o: $(USTR_DIR)/%.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

USTR_DEPS = $(USTR_LIBDIR)/libalif_ustr.a $(USTR_OBJDEPS)

# USE_RUST_OBJECTS=1: عائلة الشريحة من نموذج الكائنات في رست. الحزمة تعيش في
# rust-port/objects، والسويتش يملك ثلاثة رموز (alifSlice_new، alifSlice_unpack،
# alifSlice_adjustIndices) وتُعاد تسميتها _cpp في SliceObject_rustc.o. البنية
# و_alifSliceType_ والقائمة الحرة تبقى في ++C: التوزيع ليس عمل رست.
# الافتراضي 1 لأن البناء المشحون هو ما يُقاس، والمرجع صار مؤرشفًا ولا يُبنى.
# USE_RUST_OBJECTS=0 is NOT supported: every forwarder in TupleObject.cpp and
# SetObject.cpp calls into the rust objects crate, so that route would fail to
# link, not to compile. No workflow or script sets it to 0 today; if you add such
# a job, gate it first - the failure will be an undefined reference, and this
# comment is the reason.
USE_RUST_OBJECTS ?= 1
OBJECTS_DIR = $(RUSTPORT_DIR)/objects
# الشجرة قد تسبق الحزمة (كل ما قبل إدخالها): لا توصيل ولا شرط حين لا Cargo.toml.
OBJECTS_WIRED := $(if $(and $(filter 1,$(USE_RUST_OBJECTS)),$(wildcard $(OBJECTS_DIR)/Cargo.toml)),1,)
ifeq ($(OBJECTS_WIRED), 1)
	OBJECTS_FILTER = $(OBJ_DIR)/AlifCore/Objects/SliceObject.o
	OBJECTS_OBJ = $(BUILD_DIR)/SliceObject_rustc.o
	OBJECTS_PREP = bash $(OBJECTS_DIR)/switch_prep.sh $(OBJ_DIR)/AlifCore/Objects/SliceObject.o $(OBJECTS_OBJ) "$(CPP)" $(CPPFLAGS) $(INCLUDES)
	OBJECTS_LIBS = -Wl,--allow-multiple-definition $(OBJECTS_OBJ) $(OBJECTS_OBJDEPS) -Wl,--start-group $(OBJECTS_LIBDIR)/libalif_objects.a -Wl,--end-group
	OBJECTS_DEPS = $(OBJECTS_LIBDIR)/libalif_objects.a $(OBJECTS_OBJDEPS)
else
	OBJECTS_FILTER =
	OBJECTS_OBJ =
	OBJECTS_PREP = true
	OBJECTS_LIBS =
	OBJECTS_DEPS =
endif

# dtoa: تحويل العشري إلى نص والعكس منقولان إلى رست (rust-port/dtoa)، وجسم ++C
# حُذف بالكامل من source/AlifCore/Objects/dtoa/DoubleToASCII.cpp. لا كائن يُستبعد
# ولا أرشيف ++C يُربط: التعريفات الأربعة تأتي من bridges.cpp وحده.
# الدليل: round_off مُثبت بتخريب (بصمة 47d22ffd، سطران تحرّكا)، وbump_up مُثبت
# تفاضليًا (20009 سطرًا مقابل الثنائي المرجعي، صفر فرق)، والشاهد objnum43.
DTOA_DIR = $(RUSTPORT_DIR)/dtoa
DTOA_LIBS = $(DTOA_DIR)/bridges.o -Wl,--start-group $(DTOA_DIR)/target/$(CRATE_TARGETDIR)/libalif_dtoa.a -Wl,--end-group
DTOA_DEPS = $(DTOA_DIR)/target/$(CRATE_TARGETDIR)/libalif_dtoa.a $(DTOA_DIR)/bridges.o

# OBJECTS_TARGET names the Rust target for a cross build, the same way
# USTR_TARGET does. Without it the android link took the host archive and died on
# "libalif_objects.a ... is incompatible with aarch64linux": a cross build that
# links a host-built crate is not a cross build.
ifneq ($(OBJECTS_TARGET),)
	OBJECTS_LIBDIR = $(OBJECTS_DIR)/target/$(OBJECTS_TARGET)/release
else
	OBJECTS_LIBDIR = $(OBJECTS_DIR)/target/release
endif

# حزمة objects: تُبنى بالبناء نفسه، وفقدانها يُقال بجملة لا بأثر رابط.
$(OBJECTS_LIBDIR)/libalif_objects.a: $(wildcard $(OBJECTS_DIR)/src/*.rs) $(OBJECTS_DIR)/Cargo.toml
	@if [ ! -f $(OBJECTS_DIR)/Cargo.toml ]; then \
		echo "the objects crate is missing: $(OBJECTS_DIR)/Cargo.toml does not exist. Build with USE_RUST_OBJECTS=0 only if you mean the C++-only profile." >&2; exit 1; fi
	$(call rust_build_guarded,$(OBJECTS_DIR),$(OBJECTS_LIBDIR)/libalif_objects.a,$(if $(OBJECTS_TARGET),--target $(OBJECTS_TARGET),),$(wildcard $(OBJECTS_DIR)/src/*.rs) $(OBJECTS_DIR)/Cargo.toml)

# Derived like ustr: the crate's C++ side is whatever .cpp files it holds today,
# and the tuple family made that more than two.
# سائق alloccheck يُترجم بيد الهدف نفسه إلى شجرة الكائنات. لو بقي داخل هذا
# النمط لدخل الثنائيَ المشحونَ ككائن ثانٍ فيه main - وهو ما حدث فعلًا حين
# حُذف --allow-multiple-definition فظهر «multiple definition of main».
OBJECTS_CXX = $(filter-out $(OBJECTS_DIR)/alloc-counter.cpp, $(wildcard $(OBJECTS_DIR)/*.cpp))
OBJECTS_OBJDEPS = $(OBJECTS_CXX:.cpp=.o)
$(OBJECTS_DIR)/%.o: $(OBJECTS_DIR)/%.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@


# Every crate in rust-port, built by make. A crate that only rust-port/build.sh
# can build is a crate no clean checkout can build: the all-rust configuration had
# never been buildable from a clone, and every all-rust number quoted today came
# from a tree that had been prepared by hand first. That is the retired-benchmark
# problem wearing a build-system hat.
#
# One pattern rule covers the crates whose directory and library names agree; the
# exceptions are named rather than special-cased in silence:
#   - abiport's library is libalif_lexer_abi.a, not libalif_abiport.a
#   - abiport and parser carry a shim.cpp, the modules crate carries *_def.cpp
#   - the switch objects are produced by each crate's switch_prep.sh, which renames
#     the C++ symbols in the object before compiling the switch, so they cannot be
#     a plain compile rule.
RUST_CRATES = parser compiler eval cli modules types ustr runtime

# What a clean checkout must be able to build for any configuration. Kept as one
# variable so a new crate is one line here rather than a prerequisite edited in
# four places.
RUST_ALL_DEPS = \
	$(LEXER_LIBDIR)/libalif_lexer_abi.a $(RUSTPORT_DIR)/abiport/shim.o \
	$(PARSER_LIBDIR)/libalif_parser.a $(RUSTPORT_DIR)/parser/bridges.o $(RUSTPORT_DIR)/parser/shim.o \
	$(COMPILER_LIBDIR)/libalif_compiler.a $(RUSTPORT_DIR)/compiler/bridges.o \
	$(RUSTPORT_DIR)/compiler/bridges_extra.o $(RUSTPORT_DIR)/compiler/bridges_extra_gen.o $(RUSTPORT_DIR)/compiler/bridges_codegen.o \
	$(RUSTPORT_DIR)/compiler/symtable_bridges.o \
	$(EVAL_LIBDIR)/libalif_eval.a $(RUSTPORT_DIR)/eval/bridges.o \
	$(RUSTPORT_DIR)/eval/eval_switch.o \
	$(CLI_LIBDIR)/libalif_cli.a $(RUSTPORT_DIR)/cli/bridges.o \
	$(MODULES_LIBDIR)/libalif_modules.a $(RUSTPORT_DIR)/modules/bridges.o \
	$(RUSTPORT_DIR)/modules/math_def.o $(RUSTPORT_DIR)/modules/codecs_def.o \
	$(RUSTPORT_DIR)/modules/random_def.o $(RUSTPORT_DIR)/modules/time_def.o \
	$(RUSTPORT_DIR)/modules/signal_def.o $(RUSTPORT_DIR)/modules/posix_def.o \
	$(RUSTPORT_DIR)/modules/posix_def_posix.o \
	$(TYPES_LIBDIR)/libalif_types.a $(RUSTPORT_DIR)/types/bridges.o \
	$(USTR_LIBDIR)/libalif_ustr.a $(RUSTPORT_DIR)/ustr/bridges.o \
	$(RUNTIME_LIBDIR)/libalif_runtime.a $(RUSTPORT_DIR)/runtime/bridges.o \
	$(DTOA_DIR)/target/$(CRATE_TARGETDIR)/libalif_dtoa.a $(DTOA_DIR)/bridges.o

# Explicit per-crate rules, not one pattern rule. A pattern rule with a '%' in both
# the directory and the file part does not match in this Makefile even though the
# same shape matches in isolation, so make reported "no rule to make target
# libalif_parser.a" on a clean checkout while working on any tree that already had
# the archive. One rule per crate is boring and cannot do that.
define rust_crate_rule
$(RUSTPORT_DIR)/$(1)/target/$(CRATE_TARGETDIR)/libalif_$(2).a: $(wildcard $(RUSTPORT_DIR)/$(1)/src/*.rs) $(RUSTPORT_DIR)/$(1)/Cargo.toml
	@echo "== cargo: $(1) $(RUST_TARGET)"
	$(call rust_build_guarded,$(RUSTPORT_DIR)/$(1),$(RUSTPORT_DIR)/$(1)/target/$(CRATE_TARGETDIR)/libalif_$(2).a,$(if $(RUST_TARGET),--target $(RUST_TARGET),),$(wildcard $(RUSTPORT_DIR)/$(1)/src/*.rs) $(RUSTPORT_DIR)/$(1)/Cargo.toml)

endef
# ustr and types keep their own explicit rules above: the strings crate carries the
# USTR_TARGET cross-build for android, and overriding it with the generic rule
# would drop that.
$(foreach _c,parser compiler eval cli modules dtoa,$(eval $(call rust_crate_rule,$(_c),$(_c))))

$(LEXER_LIBDIR)/libalif_lexer_abi.a: $(wildcard $(RUSTPORT_DIR)/abiport/src/*.rs) $(RUSTPORT_DIR)/abiport/Cargo.toml
	@echo "== cargo: abiport $(RUST_TARGET)"
	$(call rust_build_guarded,$(RUSTPORT_DIR)/abiport,$(LEXER_LIBDIR)/libalif_lexer_abi.a,$(if $(RUST_TARGET),--target $(RUST_TARGET),),$(wildcard $(RUSTPORT_DIR)/abiport/src/*.rs) $(RUSTPORT_DIR)/abiport/Cargo.toml)

# A configuration change must rebuild the objects.
#
# Objects carry the configuration in their compile flags: AlifParser.o compiled
# with -DALIF_RUST_PARSER references alifRustParser_parseFile, and the same file
# compiled without it does not. Make cannot see a flag change, so a tree that has
# been built in one configuration and is then built in another links a mixture -
# which fails as an undefined reference in whichever configuration needs the
# symbol the stale object does not reference. This stamp makes the flags a
# dependency: when they differ from the last build, it is touched and every
# object rebuilds.
CFG_STAMP = $(BUILD_DIR)/.config-stamp

.PHONY: FORCE
FORCE:



$(RUST_ALL_DEPS): $(CFG_STAMP)

$(RUSTPORT_DIR)/%/bridges.o: $(RUSTPORT_DIR)/%/bridges.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

# abiport and parser carry a shim.cpp instead of (or beside) bridges.cpp.
# eval_switch.cpp is what installs the Rust evalFrame hook and forwards into the
# crate. rust-port/build.sh compiles it, but make did not, so a clean runner that
# ran make without the script died at the link: "cannot find
# ../rust-port/eval/eval_switch.o". A build must not depend on someone having run
# a script by hand first.
$(RUSTPORT_DIR)/eval/eval_switch.o: $(RUSTPORT_DIR)/eval/eval_switch.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

$(RUSTPORT_DIR)/%/shim.o: $(RUSTPORT_DIR)/%/shim.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

# The compiler crate needs two more bridge objects beside bridges.o. They are not
# covered by the %/bridges.o rule and were only ever built by hand, so a clean
# checkout had no way to make them.
$(COMPILER_DIR)/bridges_extra.o: $(COMPILER_DIR)/bridges_extra.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

$(COMPILER_DIR)/bridges_extra_gen.o: $(COMPILER_DIR)/bridges_extra_gen.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

$(COMPILER_DIR)/symtable_bridges.o: $(COMPILER_DIR)/symtable_bridges.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

$(COMPILER_DIR)/bridges_codegen.o: $(COMPILER_DIR)/bridges_codegen.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

$(RUSTPORT_DIR)/%/shim.o: $(RUSTPORT_DIR)/%/shim.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

$(RUSTPORT_DIR)/modules/%_def.o: $(RUSTPORT_DIR)/modules/%_def.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

# The runtime crate's bridge is compiled with the macro its own headers expect.
$(RUNTIME_DIR)/bridges.o: CPPFLAGS += -DALIF_RUST_RUNTIME


# The same rules for the other crates that a default build now needs. Without
# them make links whatever object happens to be in the tree, and CI - which has
# no such object - fails with "cannot find ../rust-port/<crate>/bridges.o" after
# compiling the whole interpreter. The ustr crate got these rules; the rest did
# not, and the default build moved to them.
$(TYPES_DIR)/bridges.o: $(TYPES_DIR)/bridges.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -c $< -o $@

$(TYPES_LIBDIR)/libalif_types.a: $(wildcard $(TYPES_DIR)/src/*.rs) $(TYPES_DIR)/Cargo.toml
	$(call rust_build_guarded,$(TYPES_DIR),$(TYPES_LIBDIR)/libalif_types.a,$(if $(RUST_TARGET),--target $(RUST_TARGET),),$(wildcard $(TYPES_DIR)/src/*.rs) $(TYPES_DIR)/Cargo.toml)

# Cross builds are the one exception: the strings crate is built for the host, so
# the android job cross-builds the crate for aarch64 (USTR_TARGET) and passes the
# NDK's llvm-objcopy, so no shipping build keeps the C++ strings. The flag stays
# because a C++-only reference build is still useful.
# بلا بادئة جدولة: هذه الأسطر تقع بعد قاعدة لها وصفة، فيقرأها make أوامرَ في تلك
# الوصفة لا إسنادات، ويبقى USTR_DEF=-DALIF_RUST_USTR=1 مهما مرّرتَ 0. أي أن
# المخرج USE_RUST_USTR=0 كان ميتًا: المرجع ++C لم يكن ممكنًا من هنا أصلًا.
ifeq ($(USE_RUST_USTR), 0)
USTR_FILTER =
USTR_DEF =
USTR_PREP = true
USTR_LIBS =
USTR_DEPS =
endif


# USE_RUST_MODULES=1: وحدات ألف المنقولة إلى رست (الرياضيات، الترميزات، العشوائي، الوقت، الإشارة).
# يُستبعد كائن ++C للوحدة من الربط، ويأتي alifInit_math من modules/math_def.o
# الذي ينادي دوال رست. النسخة ++C تبقى في الشجرة كمرجع للمقارنة.
MODULES_DIR = $(RUSTPORT_DIR)/modules
ifeq ($(USE_RUST_MODULES), 1)
	# العلم الذي تراه الشيفرة ++C: أي ملف ينادي رموز alifRust* من حزمة الوحدات
	# يُحرس بهذا العلم، لا بعلم وقت التشغيل. حزمة الوحدات لا تدخل الربط
	# الافتراضي، فحرسها بعلم آخر يجعل البناء الافتراضي ينادي رموزًا غير مربوطة.
	CPPFLAGS += -DALIF_RUST_MODULES=1
	MODULES_FILTER = $(OBJ_DIR)/Modules/MathModule.o $(OBJ_DIR)/Modules/_CodecsModule.o $(OBJ_DIR)/Modules/_RandomModule.o $(OBJ_DIR)/Modules/TimeModule.o $(OBJ_DIR)/Modules/SignalModule.o $(OBJ_DIR)/Modules/PosixModule.o
	MODULES_LIBS = $(MODULES_DIR)/bridges.o $(MODULES_DIR)/math_def.o $(MODULES_DIR)/codecs_def.o $(MODULES_DIR)/random_def.o $(MODULES_DIR)/time_def.o $(MODULES_DIR)/signal_def.o $(MODULES_DIR)/posix_def.o $(MODULES_DIR)/posix_def_posix.o -Wl,--start-group $(MODULES_LIBDIR)/libalif_modules.a -Wl,--end-group
else
	MODULES_FILTER =
	MODULES_LIBS =
endif

# USE_RUST_RUNTIME=1: تهيئة وقت التشغيل منقولة إلى رست (runtime crate).
# `_alifRuntime_` تبقى بنية ++C؛ الجسر runtime/bridges.cpp يملك الأسماء الأربعة
# وينادي رست. التعريف يمرّر إلى كل الكائنات، والكائنان اللذان يحملان تعريفات ++C
# يُعاد بناؤهما قسرًا عند التفعيل حتى لا يبقى كائن قديم يمرّر المسار ++C بصمت.
RUNTIME_DIR = $(RUSTPORT_DIR)/runtime

# RUNTIME_TARGET names the Rust target for a cross build, the way USTR_TARGET does
# for the strings crate: the android job builds the crate for aarch64 and points
# make at that directory, so a host archive is never linked into a target binary
# (the linker says only "incompatible", which is easy to misread as a source bug).
ifneq ($(RUNTIME_TARGET),)
	RUNTIME_LIBDIR = $(RUNTIME_DIR)/target/$(RUNTIME_TARGET)/release
else
	RUNTIME_LIBDIR = $(RUNTIME_DIR)/target/release
endif

# These rules must sit AFTER RUNTIME_DIR is defined: make expands target names
# when it parses them, so a rule written above this line becomes a rule for
# "target/release/libalif_runtime.a" with an empty prefix - it exists, it is just
# for the wrong path, and the real target reports "No rule to make target".
$(RUNTIME_DIR)/bridges.o: $(RUNTIME_DIR)/bridges.cpp
	@$(CPP) $(CPPFLAGS) $(INCLUDES) -DALIF_RUST_RUNTIME -c $< -o $@

$(RUNTIME_LIBDIR)/libalif_runtime.a: $(wildcard $(RUNTIME_DIR)/src/*.rs) $(RUNTIME_DIR)/Cargo.toml
	$(call rust_build_guarded,$(RUNTIME_DIR),$(RUNTIME_LIBDIR)/libalif_runtime.a,$(if $(RUNTIME_TARGET),--target $(RUNTIME_TARGET),),$(wildcard $(RUNTIME_DIR)/src/*.rs) $(RUNTIME_DIR)/Cargo.toml)
# هذان الكائنان يحملان تعريفات ++C المحاطة بـ#ifndef ALIF_RUST_RUNTIME، فلا بد من
# إعادة بنائهما في كل بناء بغضّ النظر عن العلم، وإلا بقي كائن قديم من البناء السابق
# يمرّر المسار الآخر بصمت (خطأ ربط أو سلوك مختلط).
# القائمة **مشتقّة لا محفوظة**: كل ملف مصدر فيه تعريف محاط بـ`#ifndef ALIF_RUST_RUNTIME`
# يجب أن يُعاد بناؤه قسرًا، وإلا بقي كائن قديم يمرّر المسار الآخر بصمت. القائمة
# اليدوية أخطأت أربع مرات (AlifState, AlifLifeCycle, InitConfig, AlifRun, GetPath)،
# فهي الآن تُحسب من المصادر نفسها.
RUNTIME_GUARDED_SRCS := $(shell grep -rl 'ifndef ALIF_RUST_RUNTIME' $(SOURCE_DIR) --include=*.cpp 2>/dev/null)
RUNTIME_GUARDED_OBJS := $(patsubst $(SOURCE_DIR)/%.cpp,$(OBJ_DIR)/%.o,$(RUNTIME_GUARDED_SRCS))
RUNTIME_PREP = rm -f $(RUNTIME_GUARDED_OBJS)
RUNTIME_REBUILD = set -e; $(foreach _o,$(RUNTIME_GUARDED_OBJS),$(CPP) $(CPPFLAGS) -c $(patsubst $(OBJ_DIR)/%.o,$(SOURCE_DIR)/%.cpp,$(_o)) -o $(_o);)
# الافتراضي: وقت التشغيل من رست. البناء بلا رست صار استثناءً صريحًا
# (USE_RUST_RUNTIME=0) يُستعمل للمقارنة لا للإصدار.
# حالة المنصّات عند هذا التحويل: لينكس وحده يبني حزمة runtime ويربطها، فوحده
# يحمل هذا الافتراضي. winBuild لا يشير إلى libalif_runtime إطلاقًا (لا تعريف
# ولا ربط)، فلا شيء يُقلب هناك بعد. ولا يوجد في الشجرة بناء أندرويد أصلًا.
# كل منصّة تُقلب حين يُوصل بناؤها بالحزمة، لا قبل ذلك.
USE_RUST_RUNTIME ?= 1
ifneq ($(USE_RUST_RUNTIME), 0)
	CPPFLAGS += -DALIF_RUST_RUNTIME
	RUNTIME_LIBS = $(RUNTIME_DIR)/bridges.o -Wl,--start-group $(RUNTIME_LIBDIR)/libalif_runtime.a -Wl,--end-group
	RUNTIME_DEPS = $(RUNTIME_DIR)/bridges.o $(RUNTIME_LIBDIR)/libalif_runtime.a
	RUNTIME_CHECK = nm $(TARGET_ALIF) | grep -q alifRustRuntime_initialize || { echo "USE_RUST_RUNTIME: رمز رست غير موجود في الملف — الجسر أو الحزمة لم يُبنَ"; exit 1; }
else
	RUNTIME_LIBS =
	RUNTIME_DEPS =
	RUNTIME_CHECK = true
endif

# USE_RUST_CLI=1: run the command line ported to Rust (alif-cli crate): the
# entry point, running a file, running a command string and the flags routing.
# alif.cpp keeps the C++ entry compiled as alif_mainBytes and ALIF_CPP_CLI=1
# selects it at run time, so the reference the gate compares against is always
# in the binary. Nothing else in the CLI is C++ any more.
CLI_DIR = $(RUSTPORT_DIR)/cli
ifeq ($(USE_RUST_CLI), 1)
	RUSTCLI_DEF = -DALIF_RUST_CLI=1
	RUSTCLI_LIBS = $(CLI_DIR)/bridges.o -Wl,--start-group $(CLI_LIBDIR)/libalif_cli.a -Wl,--end-group
else
	RUSTCLI_DEF =
	RUSTCLI_LIBS =
endif

# اكتشاف النظام
OS_NAME := $(shell uname -s)


SOURCES = 	$(wildcard $(SOURCE_DIR)/Alif/*.cpp)				\
			$(filter-out $(SOURCE_DIR)/AlifCore/Objects/GetPath.cpp $(SOURCE_DIR)/AlifCore/Objects/Frozen.cpp	\
			 $(SOURCE_DIR)/AlifCore/Objects/DynLoadWin.cpp, $(wildcard $(SOURCE_DIR)/AlifCore/Objects/*.cpp))	\
			$(wildcard $(SOURCE_DIR)/AlifCore/Objects/dtoa/*.cpp)	\
			$(wildcard $(SOURCE_DIR)/Modules/*.cpp)			\
			$(wildcard $(SOURCE_DIR)/Modules/_io/*.cpp)		\
			$(wildcard $(SOURCE_DIR)/FreezeModule/*.cpp)		\


INCLUDES =  -I$(SOURCE_DIR)/Alif							\
			-I$(SOURCE_DIR)/AlifCore/Include/Core				\
			-I$(SOURCE_DIR)/AlifCore/Include/Main				\
			-I$(SOURCE_DIR)/AlifCore/Include/Main/Atomics			\
			-I$(SOURCE_DIR)/AlifCore/Include/Main/mimalloc			\
			-I$(SOURCE_DIR)/AlifCore/Include/Main/StringLib			\
			-I$(SOURCE_DIR)/AlifCore/Include/Main/FrozenModules		\
			-I$(SOURCE_DIR)/AlifCore/Objects/clinic				\
			-I$(SOURCE_DIR)/Modules/_io					\
			-I$(SOURCE_DIR)/Modules/_io/clinic			\


all: release

# تحديد اعلام بناء البرنامج
freeze_release: CPPFLAGS += $(RELEASE_FLAGS)
alif_release:  CPPFLAGS += $(RELEASE_FLAGS)
freeze_debug: CPPFLAGS += $(DEBUG_FLAGS)
alif_debug: CPPFLAGS += $(DEBUG_FLAGS)

# تقوم هذه التعليمة بإضافة أمر الى make
# حيث يصبح make -j(nproc)
# وذلك لبناء اللغة بإستخدام ممرات متعددة multithread
release:
ifeq ($(OS_NAME),Darwin)
	@make -j$(shell sysctl -n hw.physicalcpu) freeze_release
else ifeq ($(OS_NAME),Linux)
	@make -j$(shell nproc) freeze_release
else
	@make -j2 freeze_debug
endif
	@make alif_release

debug:
	@make -j2 freeze_debug
	@make alif_debug

freeze_release: $(TARGET_FREEZE)
alif_release : $(TARGET_ALIF)
freeze_debug: $(TARGET_FREEZE)
alif_debug: $(TARGET_ALIF)


# تقوم هذه التعليمة بأخذ كل ملفات المصدر المنتهية ب .cpp 
# وتستبدلها بالملفات المنتهية ب .o
OBJS = $(SOURCES:.cpp=.o)
# تقوم هذه التعليمة بتحويل مسارات الملفات من المصدر الى مسار ملف الكائنات
OBJECTS = $(OBJS:$(SOURCE_DIR)/%.o=$(OBJ_DIR)/%.o)

# After OBJECTS exists: every object depends on the configuration stamp, so a
# flag change rebuilds all of them (see the stamp rule above).
$(OBJECTS): $(CFG_STAMP)

# تقوم هذه التعليمة بإضافة أمر جديد الى المتغير CPPFLAGS
CPPFLAGS += $(addprefix ,$(INCLUDES))
CPPFLAGS += $(RUSTPARSE_DEF)
CPPFLAGS += $(RUSTCLI_DEF)
CPPFLAGS += $(DICT_DEF)

# USE_RUST_DICT=1: دوال القاموس المنقولة إلى رست. الحزمة هي حزمة objects نفسها،
# لكن `DictObject.o` يدخل في `freezemodule` أيضًا، وذلك الهدف لا يحمل
# `OBJECTS_LIBS` (تلك على سطر ربط البرنامج وحده). فالأرشيف يُضاف هنا صراحة
# تحت هذا المفتاح، وإلا انتقل الفشل من "غير معرَّف في البرنامج" إلى "غير معرَّف
# في freezemodule" - وهو ما حدث فعلًا.
# لا مسافة بادئة في هذه الأسطر: المسافة البادئة تجعلها أوامر وصفة لا إسنادات.
USE_RUST_DICT ?= 0
ifeq ($(USE_RUST_DICT), 1)
DICT_DEF = -DALIF_RUST_DICT=1
DICT_LIBS = $(OBJECTS_LIBDIR)/libalif_objects.a
else
DICT_DEF =
DICT_LIBS =
endif



# تقوم هذه التعليمة
# بتحديد قاعدة نمطية لتجميع ملفات المصدر (.cpp)
# إلى ملفات الكائنات (.o). يتم تحديد الملفات المصدرية في المسار المصدري (SOURCE_DIR)
# ويتم تحديد الكائنات في المسار (OBJ_DIR).

# القاعدة النمطية تعني أن كل كائن (.o) في المسار (OBJ_DIR)
# يعتمد على مصدر (.cpp) في المسار المصدري (SOURCE_DIR).
# يتم استخدام العلامة النسبية % لتحديد الجزء المتغير من الاسم 
# (على سبيل المثال، file1 في file1.cpp و file1.o).
$(OBJ_DIR)/AlifCore/Objects/UStrObject.o: $(SOURCE_DIR)/AlifCore/Objects/UStrObject.cpp | $(OBJ_DIR)
	@echo "ترجمة.." $<
	@$(CPP) $(CPPFLAGS) $(USTR_DEF) -c $< -o $@

# التجميد قبل الترجمة لا بعد الربط. كان يعمل في وصفة alif_release بعد الربط،
# فتُترجم الكائنات على ترويسات الجيل السابق ويُربط ثنائي لا يطابق شجرته، ثم
# يظهر الفرق في البناء التالي - أي أن كل تغيير يصل بناءً متأخرًا. الآن كل كائن
# يعتمد على `frozen` اعتمادًا ترتيبيًا، فيُولَّد قبل أول ترجمة.
FROZEN_DIR = ../source/AlifCore/Include/Main/$(TARGET_FROZEN_MODULES)

# ختم التجميد. **الوصفة القديمة كما هي حرفيًا** (ثلاثة نداءات متتالية في shell
# واحد، و`cmp -s || mv` كما هو) — لم يُلمس مسار التوليد المُثبت. اللي اتغيّر أن
# الهدف بقى **ملف ختم** بدل هدف وهمي: الترويسات المولَّدة لم تُعلَن أهدافًا بقواعد،
# لأن ثلاث قواعد منفصلة تعني ثلاث عمليات `freezemodule` قابلة للتوازي وتكتب في
# مجلد البناء نفسه - وهو ما لم يُختبر على بناء حقيقي.
# الختم ملف عادي، فتغيّر ملف `.alif` مجمّد يجعله قديمًا، ويجعل `build/alif` قديمًا
# معه. `frozen` هدف وهمي معتمد عليه **ترتيبيًا** لا يفعل ذلك أبدًا.
FROZEN_STAMP = $(BUILD_DIR)/.frozen-stamp
FROZEN_SRCS = ../source/Modules/تحديد_المسارات.alif \
	../library/مكتبة_الاستيراد/برنامج_الاقلاع.alif \
	../library/مكتبة_الاستيراد/برنامج_الاقلاع_الخارجي.alif

.PHONY: frozen
# Frozen.cpp لا يُبنى بقاعدة كائن، بل يُصرَّف داخل وصفتي alif وconfigcheck، فقاعدة
# على Frozen.o لا يستعملها make ولا يشغّل التجميد أبدًا. ما يعتمد على frozen هو
# الهدفان اللذان يصرّفانه، لا كائن لا وجود له في الشجرة.
# freezemodule يُبنى بمترجم المضيف لأنه يعمل على المضيف، وبناء متقاطع لا يجوز
# أن يعيد ربطه: كائناته مضيفية وربطه بمترجم الهدف يفشل بـ«incompatible with
# aarch64linux». فالمطلوب وجود الملف لا حداثته: إن كان موجودًا يُستعمل كما هو.
$(FROZEN_STAMP): $(TARGET_FREEZE) $(FROZEN_SRCS) | $(BUILD_DIR) frozen_modules_folder
	@mkdir -p "$(FROZEN_DIR)"
	@test -x $(TARGET_FREEZE) || $(MAKE) $(TARGET_FREEZE)
	@mkdir -p "$(FROZEN_DIR)"
	@./build/freezemodule "GetPath" "../source/Modules/تحديد_المسارات.alif" "GetPath.h" \
		|| { echo "freeze failed: GetPath" >&2; exit 1; }
	@cmp -s "GetPath.h" "$(FROZEN_DIR)/GetPath.h" || mv -f "GetPath.h" "$(FROZEN_DIR)"
	@./build/freezemodule "Importlib._bootstrap" "../library/مكتبة_الاستيراد/برنامج_الاقلاع.alif" "Importlib._bootstrap.h" \
		|| { echo "freeze failed: Importlib._bootstrap" >&2; exit 1; }
	@cmp -s "Importlib._bootstrap.h" "$(FROZEN_DIR)/Importlib._bootstrap.h" || mv -f "Importlib._bootstrap.h" "$(FROZEN_DIR)"
	@./build/freezemodule "Importlib._bootstrap_external" "../library/مكتبة_الاستيراد/برنامج_الاقلاع_الخارجي.alif" "Importlib._bootstrap_external.h" \
		|| { echo "freeze failed: Importlib._bootstrap_external" >&2; exit 1; }
	@cmp -s "Importlib._bootstrap_external.h" "$(FROZEN_DIR)/Importlib._bootstrap_external.h" || mv -f "Importlib._bootstrap_external.h" "$(FROZEN_DIR)"
	@touch "$@"

.PHONY: frozen
frozen: $(FROZEN_STAMP)

$(OBJ_DIR)/%.o: $(SOURCE_DIR)/%.cpp | $(OBJ_DIR)
	@echo "ترجمة.." $<
	@$(CPP) $(CPPFLAGS) -c $< -o $@

$(OBJ_DIR)/AlifCore/Objects/GetPlatform.o: $(SOURCE_DIR)/AlifCore/Objects/GetPlatform.cpp | $(OBJ_DIR)
	@echo "ترجمة.." $<
	@$(CPP) $(CPPFLAGS) -DPLATFORM='"$(MACHDEP)"' -c $< -o $@

$(OBJ_DIR)/AlifCore/Objects/DynLoadShlib.o: $(SOURCE_DIR)/AlifCore/Objects/DynLoadShlib.cpp | $(OBJ_DIR)
	@echo "ترجمة.." $<
	@$(CPP) $(CPPFLAGS) -DSOABI='"$(SOABI)"' -c $< -o $@

# يقوم بتحديد قاعدة لربط ملفات الكائنات (OBJECTS)
# إلى ملف الهدف النهائي (TARGET). 
# يتم تحديد ملفات الكائنات في مسار الكائنات (BUILD_DIR).

frozen_modules_folder:
	@if [ -e "$(SOURCE_DIR)/AlifCore/Include/Main/$(TARGET_FROZEN_MODULES)" ] && [ ! -d "$(SOURCE_DIR)/AlifCore/Include/Main/$(TARGET_FROZEN_MODULES)" ]; then \
		echo "تم العثور على ملف باسم: '$(TARGET_FROZEN_MODULES)' في المسار '$(SOURCE_DIR)/AlifCore/Include/Main/'. ستتم إزالته..."; \
		rm -f "$(SOURCE_DIR)/AlifCore/Include/Main/$(TARGET_FROZEN_MODULES)"; \
	fi
	@if [ ! -d "$(SOURCE_DIR)/AlifCore/Include/Main/$(TARGET_FROZEN_MODULES)" ]; then \
		echo "إنشاء المجلد '$(SOURCE_DIR)/AlifCore/Include/Main/$(TARGET_FROZEN_MODULES)'...";  \
		mkdir -p "$(SOURCE_DIR)/AlifCore/Include/Main/$(TARGET_FROZEN_MODULES)";  \
	else \
		echo "المجلد '$(SOURCE_DIR)/AlifCore/Include/Main/$(TARGET_FROZEN_MODULES)' موجود بالفعل. وجود المجلد ليس وجود الترويسات المولَّدة: التوليد يقع في هدف frozen لا هنا.";  \
	fi

# القاعدة تعني أن ملف الهدف النهائي (TARGET) 
# يعتمد على جميع ملفات الكائنات (OBJECTS).
# يتم استخدام العلامة النسبية | لتأكيد أن مسار الكائنات (BUILD_DIR)
# يجب أن يكون موجودًا قبل بدء عملية الربط.
# رابط مجرد الشيفرة يحتاج GetPath.o صراحةً: OBJECTS تستبعده، وحزمة رست كائن
# واحد كبير، فأي رمز يُسحب منها يجرّ كل مراجعها غير المعرّفة ومنها حواشي GetPath.
# بدونه يفشل الربط بـalifRustC_gpMethodCount غير المعرّف متى نُقلت funcs_toDict.
# معالج الانهيار: لا يُبنى إلا في بناء التتبّع، وليس من ملفات source/.
$(BUILD_DIR)/crashtrace.o: ../tools/crashtrace/crashtrace.cpp | $(BUILD_DIR)
	@echo "ترجمة.." $<
	@$(CPP) -std=c++20 -O0 -g -c $< -o $@

# أداة التجميد تُحذف قبل إعادة بنائها: بناء فاشل يترك freezemodule قديمًا
# صالحًا من الشيفرة المعطوبة، فيفشل البناء التالي بنفس خطأ التجميد بعد إصلاح
# المصدر، ويشير التشخيص إلى آخر ملف عُدّل - وهو المكان الخطأ. الأداة ليست
# ناتجًا يحتفظ به أحد، فتُبنى من جديد كل مرة.
$(TARGET_FREEZE): $(OBJECTS) $(USTR_DEPS) $(OBJECTS_DEPS) $(RUNTIME_DEPS) $(TYPES_DEPS) $(RUST_ALL_DEPS) $(CRASHTRACE_OBJ) | $(BUILD_DIR) frozen_modules_folder
	@rm -f $@
	@echo "جاري ربط مجرد الشيفرة..."
	@$(RUSTLEX_PREP)
	@$(RUSTC_PREP)
	@$(USTR_PREP)
	@$(OBJECTS_PREP)
	@$(TYPES_PREP)
	@$(RUSTE_PREP)
	@$(RUNTIME_PREP)
	@$(RUNTIME_REBUILD)
	@$(CPP) $(LDFLAGS) $(filter-out build/obj/Alif/alif.o build/obj/AlifCore/Objects/Frozen.o $(RUSTLEX_FILTER) $(RUSTC_FILTER) $(RUSTE_FILTER) $(TYPES_FILTER) $(USTR_FILTER) $(OBJECTS_FILTER) $(MODULES_FILTER) $(RUST_ALL_DEPS) $(TYPES_DEPS) $(USTR_DEPS) $(OBJECTS_DEPS) $(RUNTIME_DEPS) $(FROZEN_STAMP), $^) $(OBJ_DIR)/AlifCore/Objects/GetPath.o $(RUSTLEX_LIBS) $(RUSTPARSE_LIBS) $(RUSTC_LIBS) $(RUSTE_LIBS) $(TYPES_LIBS) $(USTR_LIBS) $(OBJECTS_LIBS) $(DICT_LIBS) $(MODULES_LIBS) $(DTOA_LIBS) $(RUNTIME_LIBS) -o $@
	@echo "تم بناء مجرد الشيفرة بنجاح"
	@echo "جاري بناء ومعالجة البرامج المكتوبة بلغة ألف"
# مُقارن حقول التكوين: نفس ملفات الكائنات، لكن مدخلًا بديلًا بدل alif.o.
configcheck: $(OBJECTS) $(RUST_ALL_DEPS) $(FROZEN_STAMP) | $(BUILD_DIR)
	@$(CPP) $(CPPFLAGS) -c $(SOURCE_DIR)/../tests/config_check.cpp -o $(OBJ_DIR)/config_check.o
	@$(CPP) $(CPPFLAGS) -c $(SOURCE_DIR)/AlifCore/Objects/GetPath.cpp -o $(OBJ_DIR)/AlifCore/Objects/GetPath.o
	@$(CPP) $(CPPFLAGS) -c $(SOURCE_DIR)/AlifCore/Objects/Frozen.cpp -o $(OBJ_DIR)/AlifCore/Objects/Frozen.o
	@$(RUNTIME_PREP)
	@$(RUNTIME_REBUILD)
	@$(CPP) $(LDFLAGS) $(filter-out build/obj/Alif/alif.o build/obj/FreezeModule/FreezeModule.o build/obj/FreezeModule/GetPathFreeze.o $(RUSTLEX_FILTER) $(RUSTC_FILTER) $(RUSTE_FILTER) $(TYPES_FILTER) $(USTR_FILTER) $(MODULES_FILTER) $(RUST_ALL_DEPS) $(TYPES_DEPS) $(USTR_DEPS) $(OBJECTS_DEPS) $(RUNTIME_DEPS) $(FROZEN_STAMP), $^) $(OBJ_DIR)/config_check.o $(OBJ_DIR)/AlifCore/Objects/GetPath.o $(OBJ_DIR)/AlifCore/Objects/Frozen.o $(RUSTLEX_LIBS) $(RUSTPARSE_LIBS) $(RUSTC_LIBS) $(RUSTE_LIBS) $(TYPES_LIBS) $(USTR_LIBS) $(MODULES_LIBS) $(DTOA_LIBS) $(RUNTIME_LIBS) -o $(BUILD_DIR)/config_check

.PHONY: configcheck

$(TARGET_ALIF): $(OBJECTS) $(USTR_DEPS) $(OBJECTS_DEPS) $(RUNTIME_DEPS) $(TYPES_DEPS) $(RUST_ALL_DEPS) $(CRASHTRACE_OBJ) $(FROZEN_STAMP) | $(BUILD_DIR)
	@echo "ترجمة.." $(SOURCE_DIR)/AlifCore/Objects/GetPath.cpp
	@echo "ترجمة.." $(SOURCE_DIR)/AlifCore/Objects/Frozen.cpp
	@$(CPP) $(CPPFLAGS) -c $(SOURCE_DIR)/AlifCore/Objects/GetPath.cpp -o $(OBJ_DIR)/AlifCore/Objects/GetPath.o
	@$(CPP) $(CPPFLAGS) -c $(SOURCE_DIR)/AlifCore/Objects/Frozen.cpp -o $(OBJ_DIR)/AlifCore/Objects/Frozen.o
	@echo "جاري ربط لغة ألف..."
	@$(RUSTLEX_PREP)
	@$(RUSTC_PREP)
	@$(USTR_PREP)
	@$(OBJECTS_PREP)
	@$(TYPES_PREP)
	@$(RUSTE_PREP)
	@$(RUNTIME_PREP)
	@$(RUNTIME_REBUILD)
	@$(CPP) $(LDFLAGS) $(filter-out build/obj/FreezeModule/FreezeModule.o build/obj/FreezeModule/GetPathFreeze.o $(RUSTLEX_FILTER) $(RUSTC_FILTER) $(RUSTE_FILTER) $(TYPES_FILTER) $(USTR_FILTER) $(OBJECTS_FILTER) $(MODULES_FILTER) $(RUST_ALL_DEPS) $(TYPES_DEPS) $(USTR_DEPS) $(OBJECTS_DEPS) $(RUNTIME_DEPS) $(FROZEN_STAMP), $^)	\
	 -o $@ $(OBJ_DIR)/AlifCore/Objects/GetPath.o $(OBJ_DIR)/AlifCore/Objects/Frozen.o $(RUSTLEX_LIBS) $(RUSTPARSE_LIBS) $(RUSTC_LIBS) $(RUSTE_LIBS) $(TYPES_LIBS) $(USTR_LIBS) $(OBJECTS_LIBS) $(MODULES_LIBS) $(DTOA_LIBS) $(RUNTIME_LIBS) $(RUSTCLI_LIBS)
	@echo "تم بناء لغة ألف بنجاح"

# مدقّق عدّاد المخصّص: سائق صغير يُربط بنفس كائنات وحزم $(TARGET_ALIF) لكن بعنوان
# برنامجه بدل alif.o، فيقيس سلوك objAlloc/objFree/dataFree على البناء الحقيقي.
# إعادة كتابة قائمة الكائنات خارج هذا الملف هي القائمة الثانية التي تعلّم هذا
# المستودع ألا يكتبها، فالسائق يعتمد على ما يعتمد عليه alif نفسه.
ALLOC_DRIVER = $(RUSTPORT_DIR)/objects/alloc-counter.cpp

.PHONY: alloccheck
alloccheck: $(OBJECTS) $(USTR_DEPS) $(OBJECTS_DEPS) $(RUNTIME_DEPS) $(TYPES_DEPS) $(RUST_ALL_DEPS) $(FROZEN_STAMP) | $(BUILD_DIR)
	@echo "ترجمة.. $(ALLOC_DRIVER)"
	@$(CPP) $(CPPFLAGS) -c $(ALLOC_DRIVER) -o $(OBJ_DIR)/alloc_counter.o
	@$(RUSTLEX_PREP)
	@$(RUSTC_PREP)
	@$(USTR_PREP)
	@$(OBJECTS_PREP)
	@$(TYPES_PREP)
	@$(RUSTE_PREP)
	@$(RUNTIME_PREP)
	@$(RUNTIME_REBUILD)
	@$(CPP) $(LDFLAGS) $(filter-out build/obj/Alif/alif.o build/obj/FreezeModule/FreezeModule.o build/obj/FreezeModule/GetPathFreeze.o $(RUSTLEX_FILTER) $(RUSTC_FILTER) $(RUSTE_FILTER) $(TYPES_FILTER) $(USTR_FILTER) $(OBJECTS_FILTER) $(MODULES_FILTER) $(RUST_ALL_DEPS) $(TYPES_DEPS) $(USTR_DEPS) $(OBJECTS_DEPS) $(RUNTIME_DEPS) $(FROZEN_STAMP), $^) \
	 $(OBJ_DIR)/alloc_counter.o $(OBJ_DIR)/AlifCore/Objects/GetPath.o $(OBJ_DIR)/AlifCore/Objects/Frozen.o $(RUSTLEX_LIBS) $(RUSTPARSE_LIBS) $(RUSTC_LIBS) $(RUSTE_LIBS) $(TYPES_LIBS) $(USTR_LIBS) $(OBJECTS_LIBS) $(MODULES_LIBS) $(DTOA_LIBS) $(RUNTIME_LIBS) $(RUSTCLI_LIBS) -o $(BUILD_DIR)/alloccheck
	@out=$$($(BUILD_DIR)/alloccheck); echo "$$out"; \
	 case "$$out" in *"ALLOC: OK"*) ;; *) echo "alloccheck: FAIL - the allocator counter does not behave as the mirror says" >&2; exit 1 ;; esac


# إنشاء الملفات المطلوبة
# قواعد إنشاء المجلدات معرَّفة دائمًا، لا فقط حين لا يكون build موجودًا. الحارس
# القديم (ifeq ($(wildcard build),)) كان يجعل مجلدًا موجودًا بلا build/obj خطأً
# قاتلًا: «No rule to make target 'build/obj'»، وهو ما يمنع بناءً من الصفر إذا
# سبق البناء إنشاء build (بناء حزمة، أو تشغيل مقطوع). الأجساد mkdir -p فهي
# آمنة للتكرار.
$(BUILD_DIR):
	@mkdir -p $@
$(OBJ_DIR):
	@mkdir -p $@
	@mkdir -p $(OBJ_DIR)/Alif
	@mkdir -p $(OBJ_DIR)/AlifCore/Objects
	@mkdir -p $(OBJ_DIR)/AlifCore/Objects/dtoa
	@mkdir -p $(OBJ_DIR)/Modules
	@mkdir -p $(OBJ_DIR)/Modules/_io
	@mkdir -p $(OBJ_DIR)/FreezeModule


clean:
	rm -rf $(BUILD_DIR)

.PHONY: all clean release debug


help:
	@echo "نظام بناء لغة ألف النسخة الخامسة"
	@echo "طريقة البناء:"
	@echo "make          # لبناء اللغة في وضع الإصدار"
	@echo "make release  # لبناء اللغة في وضع الإصدار"
	@echo "make debug    # لبناء اللغة في وضع تتبع الاخطاء"
	@echo "make clean    # لحذف جميع ملفات البناء"
	@echo "يمكن تمرير الوسيطات التالية لخيارات اكثر في البناء:"
	@echo "		asan=1   -> بناء اللغة مع تتبع خطأ العنوان"
	@echo "		shared=1 -> لبناء اللغة في وضع المشاركة لاستيراد مكتبات مكتوبة بلغة cpp"



# Tokenizer-only benchmark harness: the C++ counterpart of rust-port/lexer's
# alif-lex, so the two lexers can be timed on the same input through the same
# entry point the interpreter uses. It links the objects of whichever
# configuration is built, so build it once with the C++ path and once with
# USE_RUST_LEXER=1 to get the two sides of the comparison.
lexbench-cpp: $(BUILD_DIR)/alif $(USTR_DEPS)
	$(CPP) -std=c++20 -O1 $(INCLUDES) ../benchmarks/lexbench/cpplex.cpp \
		$$(find $(OBJ_DIR) -name '*.o' ! -name 'alif.o' ! -path '*FreezeModule*' ! -name 'GetPathFreeze.o' ! -path '$(RUSTLEX_FILTER)') \
		$(USTR_LIBS) $(RUSTLEX_LIBS) \
		-o $(BUILD_DIR)/lexbench-cpp
	@echo "built $(BUILD_DIR)/lexbench-cpp"

# Parse-only benchmark harness: the same driver in both configurations. In a
# USE_RUST_PARSER build the file-input entry point is already the Rust parser, so
# the two binaries differ only in which parser answers that one call.
parsebench: $(BUILD_DIR)/alif $(USTR_DEPS)
	$(CPP) -std=c++20 -O1 $(RUSTPARSE_DEF) $(INCLUDES) ../benchmarks/parsebench/parsebench.cpp \
		$$(find $(OBJ_DIR) -name '*.o' ! -name 'alif.o' ! -path '*FreezeModule*' ! -name 'GetPathFreeze.o' ! -path '$(RUSTLEX_FILTER)' ! -path '$(RUSTC_FILTER)') \
		$(USTR_LIBS) $(RUSTLEX_LIBS) $(RUSTPARSE_LIBS) $(RUSTC_LIBS) \
		-o $(BUILD_DIR)/parsebench
	@echo "built $(BUILD_DIR)/parsebench"

# الختم يحمل CPPFLAGS الأساسية فقط، بلا $(RELEASE_FLAGS): تلك تُضاف لكل هدف على
# حدة (freeze_release وalif_release)، فقراءة CPPFLAGS داخل قاعدة الختم تجعل
# محتواه يعتمد على أي هدف وسّعه - و-`O2 -w` ليست إعدادًا بل علم تصريف يخصّ
# القواعد. النتيجة كانت تبادل محتوى بين make العليا والابن، وختمًا يُعاد كتابته
# في كل تشغيل، وإعادة بناء كل الكائنات في كل مرة: بناءٌ في تمريرة واحدة لا يلاحظ،
# وبناءٌ مقسوم على نوافذ لا ينتهي أبدًا.
# و USE_RUST_* جزء من الختم لا من CPPFLAGS وحدها: تغيير المفتاح يغيّر أي كائنات
# تُصرَّف وأي أرشيفات تُربط، وقد لا يغيّر تعريفًا واحدًا. بلا إضافتها تُشارَك
# كائنات بين مسارين، فيطلب ربطُ مسارٍ رموزًا صرّفها مسار آخر (قيس ٣٠ ديسمبر:
# سطر freezemodule في مسار المحلل حمل eval/bridges.o المصرَّف بالمسار الكامل).
CFG_STAMP_CONTENT = $(filter-out $(RELEASE_FLAGS),$(CPPFLAGS)) | $(USE_RUST_LEXER) $(USE_RUST_PARSER) $(USE_RUST_COMPILER) $(USE_RUST_EVAL) $(USE_RUST_CLI) $(USE_RUST_USTR) $(USE_RUST_TYPES) $(USE_RUST_MODULES) $(USE_RUST_OBJECTS) $(USE_RUST_DICT) $(USE_RUST_RUNTIME)
$(shell mkdir -p $(BUILD_DIR); printf '%s' '$(CFG_STAMP_CONTENT)' > $(CFG_STAMP).tmp; \
	if [ -f $(CFG_STAMP) ] && cmp -s $(CFG_STAMP).tmp $(CFG_STAMP); then rm -f $(CFG_STAMP).tmp; \
	else mv $(CFG_STAMP).tmp $(CFG_STAMP); echo "== configuration changed: objects will rebuild" >&2; fi)

# تبعيات الترويسات. كان make لا يعرفها: تعديل ترويسة لا يعيد بناء من يضمّها،
# فتبقى الأرقام تقيس ثنائيًا سابقًا. -MMD يكتب ملف .d بجانب كل كائن، و-MP يجعل
# حذف ترويسة لا يوقف البناء، و-include يجعل make يقرأها.
# $RUSTPORT_DIR في الجذر كان بيلتقط ١٦٢ ملف .d بتاع cargo تحت */target/release/deps،
# وبعضها مساراته من صندوق قديم: make بيعمل stat لكل واحد فيعلّق ٤٠ ثانية بلا مخرج
# (user 0.058). قياس: `make -n <target>` = ٤٠ث، ونفس الأمر بـDEPS= = ٠٫٠٨ث.
# ملفات .d المطلوبة هي ملفات ترجمة ++C وحدها، وهي تحت BUILD_DIR.
DEPS := $(shell find $(BUILD_DIR) -name '*.d' 2>/dev/null)
-include $(DEPS)

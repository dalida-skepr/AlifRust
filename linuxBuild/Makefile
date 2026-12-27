CPP = c++ # المترجم
CPPFLAGS = -std=c++20
RELEASE_FLAGS = -O2 -w
DEBUG_FLAGS = -O0 -g
LDFLAGS = 

# -g تخزين معلومات debug
# -Wall طباعة معظم التنبيهات
# -w عدم طباعة التنبيهات

SOURCE_DIR = ../source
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

# USE_RUST_LEXER=1: use the Rust port of the lexer (alif-lexer-abi) instead of
# the C++ alifTokenizer_get. The C++ one stays in the binary as
# alifTokenizer_get_cpp, so both lexers remain reachable.
RUSTPORT_DIR = ../rust-port
RUSTLEX_DIR = $(RUSTPORT_DIR)/abiport
ifeq ($(USE_RUST_LEXER), 1)
	RUSTLEX_OBJ = $(BUILD_DIR)/AlifLexer_rustlex.o
	RUSTLEX_FILTER = $(OBJ_DIR)/AlifCore/Objects/AlifLexer.o
	RUSTLEX_LIBS = $(RUSTLEX_DIR)/shim.o $(RUSTLEX_OBJ) -Wl,--start-group $(RUSTLEX_DIR)/target/release/libalif_lexer_abi.a -Wl,--end-group
	RUSTLEX_PREP = cp -f $(OBJ_DIR)/AlifCore/Objects/AlifLexer.o $(RUSTLEX_OBJ) && objcopy --redefine-sym alifTokenizer_get=alifTokenizer_get_cpp $(RUSTLEX_OBJ)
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
	RUSTPARSE_LIBS = $(PARSER_DIR)/bridges.o -Wl,--start-group $(PARSER_DIR)/target/release/libalif_parser.a -Wl,--end-group
else
	RUSTPARSE_DEF =
	RUSTPARSE_LIBS =
endif

# USE_RUST_MODULES=1: وحدات ألف المنقولة إلى رست (الرياضيات، الترميزات، العشوائي، الوقت، الإشارة).
# يُستبعد كائن ++C للوحدة من الربط، ويأتي alifInit_math من modules/math_def.o
# الذي ينادي دوال رست. النسخة ++C تبقى في الشجرة كمرجع للمقارنة.
MODULES_DIR = $(RUSTPORT_DIR)/modules
ifeq ($(USE_RUST_MODULES), 1)
	MODULES_FILTER = $(OBJ_DIR)/Modules/MathModule.o $(OBJ_DIR)/Modules/_CodecsModule.o $(OBJ_DIR)/Modules/_RandomModule.o $(OBJ_DIR)/Modules/TimeModule.o $(OBJ_DIR)/Modules/SignalModule.o
	MODULES_LIBS = $(MODULES_DIR)/bridges.o $(MODULES_DIR)/math_def.o $(MODULES_DIR)/codecs_def.o $(MODULES_DIR)/random_def.o $(MODULES_DIR)/time_def.o $(MODULES_DIR)/signal_def.o -Wl,--start-group $(MODULES_DIR)/target/release/libalif_modules.a -Wl,--end-group
else
	MODULES_FILTER =
	MODULES_LIBS =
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

# تقوم هذه التعليمة بإضافة أمر جديد الى المتغير CPPFLAGS
CPPFLAGS += $(addprefix ,$(INCLUDES))
CPPFLAGS += $(RUSTPARSE_DEF)


# تقوم هذه التعليمة
# بتحديد قاعدة نمطية لتجميع ملفات المصدر (.cpp)
# إلى ملفات الكائنات (.o). يتم تحديد الملفات المصدرية في المسار المصدري (SOURCE_DIR)
# ويتم تحديد الكائنات في المسار (OBJ_DIR).

# القاعدة النمطية تعني أن كل كائن (.o) في المسار (OBJ_DIR)
# يعتمد على مصدر (.cpp) في المسار المصدري (SOURCE_DIR).
# يتم استخدام العلامة النسبية % لتحديد الجزء المتغير من الاسم 
# (على سبيل المثال، file1 في file1.cpp و file1.o).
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
		echo "المجلد '$(SOURCE_DIR)/AlifCore/Include/Main/$(TARGET_FROZEN_MODULES)' موجود بالفعل. متابعة ...";  \
	fi

# القاعدة تعني أن ملف الهدف النهائي (TARGET) 
# يعتمد على جميع ملفات الكائنات (OBJECTS).
# يتم استخدام العلامة النسبية | لتأكيد أن مسار الكائنات (BUILD_DIR)
# يجب أن يكون موجودًا قبل بدء عملية الربط.
$(TARGET_FREEZE): $(OBJECTS) | $(BUILD_DIR) frozen_modules_folder
	@echo "جاري ربط مجرد الشيفرة..."
	@$(RUSTLEX_PREP)
	@$(CPP) $(LDFLAGS) $(filter-out build/obj/Alif/alif.o build/obj/AlifCore/Objects/Frozen.o $(RUSTLEX_FILTER) $(MODULES_FILTER), $^) $(RUSTLEX_LIBS) $(RUSTPARSE_LIBS) $(MODULES_LIBS) -o $@
	@echo "تم بناء مجرد الشيفرة بنجاح"
	@echo "جاري بناء ومعالجة البرامج المكتوبة بلغة ألف"
	@$(shell) ./build/freezemodule "GetPath" "../source/Modules/تحديد_المسارات.alif" "GetPath.h"
	@$(shell) mv -f "GetPath.h" "../source/AlifCore/Include/Main/FrozenModules"
	@$(shell) ./build/freezemodule "Importlib._bootstrap" "../library/مكتبة_الاستيراد/برنامج_الاقلاع.alif" "Importlib._bootstrap.h"
	@$(shell) mv -f "Importlib._bootstrap.h" "../source/AlifCore/Include/Main/FrozenModules"
	@$(shell) ./build/freezemodule "Importlib._bootstrap_external" "../library/مكتبة_الاستيراد/برنامج_الاقلاع_الخارجي.alif" "Importlib._bootstrap_external.h"
	@$(shell) mv -f "Importlib._bootstrap_external.h" "../source/AlifCore/Include/Main/FrozenModules"


$(TARGET_ALIF): $(OBJECTS) | $(BUILD_DIR)
	@echo "ترجمة.." $(SOURCE_DIR)/AlifCore/Objects/GetPath.cpp
	@echo "ترجمة.." $(SOURCE_DIR)/AlifCore/Objects/Frozen.cpp
	@$(CPP) $(CPPFLAGS) -c $(SOURCE_DIR)/AlifCore/Objects/GetPath.cpp -o $(OBJ_DIR)/AlifCore/Objects/GetPath.o
	@$(CPP) $(CPPFLAGS) -c $(SOURCE_DIR)/AlifCore/Objects/Frozen.cpp -o $(OBJ_DIR)/AlifCore/Objects/Frozen.o
	@echo "جاري ربط لغة ألف..."
	@$(RUSTLEX_PREP)
	@$(CPP) $(LDFLAGS) $(filter-out build/obj/FreezeModule/FreezeModule.o build/obj/FreezeModule/GetPathFreeze.o $(RUSTLEX_FILTER) $(MODULES_FILTER), $^)	\
	 -o $@ $(OBJ_DIR)/AlifCore/Objects/GetPath.o $(OBJ_DIR)/AlifCore/Objects/Frozen.o $(RUSTLEX_LIBS) $(RUSTPARSE_LIBS) $(MODULES_LIBS)
	@echo "تم بناء لغة ألف بنجاح"


# إنشاء الملفات المطلوبة
ifeq ($(wildcard $(BUILD_DIR)),)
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
endif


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



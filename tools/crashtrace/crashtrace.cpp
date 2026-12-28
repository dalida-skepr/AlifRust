// تتبّع الانهيار: معالج إشارات يطبع سلسلة إطارات C عند سقوط المفسّر.
//
// يُربط في بناء التتبّع فقط (make ... debugbuild=1، أو scripts/build-debug.sh)،
// ولا أثر له في بناء الإصدار: بلا هذا الملف لا يوجد مُنشئ ولا معالج ولا -rdynamic.
//
// لماذا وُجد: عيوب هذه الشجرة تُنهي العملية بلا أثر - دالة ترد nullptr بلا
// استثناء، أو استثناء ++C يهرب إلى واجهة C فيصل إلى std::terminate. كان
// التشخيص يحتاج gdb، وهو غير موجود على الصندوق. backtrace() من مكتبة C تكفي
// لرؤية الإطار، ومع -rdynamic تظهر أسماء الدوال لا العناوين وحدها.
//
// كل ما هنا غير آمن للإشارة بالمعنى الصارم (snprintf)، لكنه يعمل داخل معالج
// إشارة على خيط واحد بعد توقّف البرنامج، وهو ما يكفي لغرضه.
#include <csignal>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <execinfo.h>
#include <initializer_list>
#include <unistd.h>

namespace {
constexpr int MAX_FRAMES = 96;
constexpr int SIGSTACK_SIZE = 64 * 1024;

bool installed{false};
bool handling{false};
char sigStack[SIGSTACK_SIZE];
}

extern "C" void alifCrashTrace_handler(int _sig, siginfo_t* _info, void* /*_ctx*/) {
	if (handling) {
		signal(_sig, SIG_DFL);
		raise(_sig);
		return;
	}
	handling = true;

	char line[256];
	int len = snprintf(line, sizeof(line), "\n=== تتبّع الانهيار: الإشارة %d (%s)",
			_sig, strsignal(_sig));
	if (len > 0)
		write(2, line, (size_t)len);
	if (_info != nullptr) {
		len = snprintf(line, sizeof(line), "، العنوان %p", _info->si_addr);
		if (len > 0)
			write(2, line, (size_t)len);
	}
	static const char tail[] = " ===\n";
	write(2, tail, sizeof(tail) - 1);

	void* frames[MAX_FRAMES];
	int count = backtrace(frames, MAX_FRAMES);
	static const char head[] = "إطارات C (الأحدث أولًا):\n";
	write(2, head, sizeof(head) - 1);
	backtrace_symbols_fd(frames, count, 2);
	static const char end[] = "=== نهاية التتبّع ===\n";
	write(2, end, sizeof(end) - 1);

	// نعيد الإشارة إلى معالجها الافتراضي حتى يبقى رمز الخروج كما كان (139 مثلًا).
	signal(_sig, SIG_DFL);
	raise(_sig);
}

extern "C" void alifCrashTrace_install() {
	if (installed)
		return;
	installed = true;

	// مكدّس خاص بالإشارة: انهيار بسبب استنفاد المكدّس لا يستطيع العمل على
	// المكدّس المنهار نفسه.
	stack_t ss{};
	ss.ss_sp = sigStack;
	ss.ss_size = sizeof(sigStack);
	ss.ss_flags = 0;
	sigaltstack(&ss, nullptr);

	struct sigaction sa{};
	sa.sa_sigaction = alifCrashTrace_handler;
	sa.sa_flags = SA_SIGINFO | SA_ONSTACK | SA_RESTART;
	sigemptyset(&sa.sa_mask);
	for (int sig : {SIGSEGV, SIGBUS, SIGFPE, SIGILL, SIGABRT})
		sigaction(sig, &sa, nullptr);
}

__attribute__((constructor)) static void alifCrashTrace_autoInstall() {
	if (getenv("ALIF_CRASH_TRACE") == nullptr || getenv("ALIF_CRASH_TRACE")[0] != '0')
		alifCrashTrace_install();
}

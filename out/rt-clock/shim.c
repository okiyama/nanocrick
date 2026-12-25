/* LD_PRELOAD: false clocks and random delays.
   CLK = off|y2099|epoch0|neg|frozen|back|jump|max   DLY = permille of calls delayed   DLYUS = longest delay in us
   SHSEED = seed   SHLOG = file that gets one line of call counts per process that ends normally */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <sys/uio.h>
#include <time.h>
#include <unistd.h>
static long (*rsys)(long, ...);
static ssize_t (*rwrite)(int, const void *, size_t);
static ssize_t (*rwritev)(int, const struct iovec *, int);
static ssize_t (*rpwrite)(int, const void *, size_t, off_t);
static ssize_t (*rread)(int, void *, size_t);
static ssize_t (*rpread)(int, void *, size_t, off_t);
static int (*rfsync)(int), (*rfdatasync)(int), (*rsfr)(int, off_t, off_t, unsigned);
static int clk, dly, dlyus;
static atomic_ulong state, ncalls[4], nwall, ndelay, nio, nfutex;
static uint64_t rnd(void) {
  uint64_t z = atomic_fetch_add(&state, 0x9E3779B97F4A7C15ull) + 0x9E3779B97F4A7C15ull;
  z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ull; z = (z ^ (z >> 27)) * 0x94D049BB133111EBull; return z ^ (z >> 31);
}
__attribute__((constructor)) static void init(void) {
  rsys = dlsym(RTLD_NEXT, "syscall"); rwrite = dlsym(RTLD_NEXT, "write"); rwritev = dlsym(RTLD_NEXT, "writev");
  rpwrite = dlsym(RTLD_NEXT, "pwrite64"); rread = dlsym(RTLD_NEXT, "read"); rpread = dlsym(RTLD_NEXT, "pread64");
  rfsync = dlsym(RTLD_NEXT, "fsync"); rfdatasync = dlsym(RTLD_NEXT, "fdatasync"); rsfr = dlsym(RTLD_NEXT, "sync_file_range");
  const char *n[] = {"off", "y2099", "epoch0", "neg", "frozen", "back", "jump", "max"}, *c = getenv("CLK");
  for (int i = 0; c && i < 8; i++) if (!strcmp(c, n[i])) clk = i;
  dly = getenv("DLY") ? atoi(getenv("DLY")) : 0; dlyus = getenv("DLYUS") ? atoi(getenv("DLYUS")) : 1000;
  atomic_store(&state, getenv("SHSEED") ? strtoull(getenv("SHSEED"), 0, 10) * 7919 + getpid() * 0 : 1);
}
__attribute__((destructor)) static void fini(void) {
  const char *p = getenv("SHLOG"); if (!p) return;
  char b[200]; int k = snprintf(b, sizeof b, "clock_realtime=%lu clock_monotonic=%lu clock_other=%lu time_gettimeofday=%lu io=%lu futex=%lu delayed=%lu\n",
    ncalls[0], ncalls[1], ncalls[2], nwall, nio, nfutex, ndelay);
  int fd = open(p, O_WRONLY | O_CREAT | O_APPEND, 0644); if (fd >= 0) { rwrite(fd, b, k); close(fd); }
}
static void pause_(void) {
  if (!dly || rnd() % 1000 >= (uint64_t)dly) return;
  atomic_fetch_add(&ndelay, 1);
  struct timespec t = {0, (long)(rnd() % dlyus) * 1000}; rsys(SYS_nanosleep, &t, 0);
}
static void lie(struct timespec *t) {
  static atomic_long n; long k = atomic_fetch_add(&n, 1);
  switch (clk) {
    case 1: t->tv_sec = 4070908800 + k; break;                 /* 2099-01-01, then a second per reading */
    case 2: t->tv_sec = 0; t->tv_nsec = 0; break;
    case 3: t->tv_sec = -1000000 - k; break;                   /* before 1970 */
    case 4: t->tv_sec = 1700000000; t->tv_nsec = 5; break;     /* never moves */
    case 5: t->tv_sec = 4000000000 - 3600 * k; break;          /* an hour back per reading */
    case 6: t->tv_sec = rnd() % 8000000000ull; t->tv_nsec = rnd() % 1000000000; break;
    case 7: t->tv_sec = INT64_MAX; t->tv_nsec = 999999999; break;
  }
}
int clock_gettime(clockid_t c, struct timespec *t) {
  atomic_fetch_add(&ncalls[c == 0 ? 0 : c == 1 ? 1 : 2], 1);
  int r = rsys(SYS_clock_gettime, c, t); if (clk) lie(t); return r;
}
int gettimeofday(struct timeval *v, void *z) {
  (void)z; atomic_fetch_add(&nwall, 1); struct timespec t; rsys(SYS_clock_gettime, 0, &t); if (clk) lie(&t);
  v->tv_sec = t.tv_sec; v->tv_usec = t.tv_nsec / 1000; return 0;
}
time_t time(time_t *o) {
  atomic_fetch_add(&nwall, 1); struct timespec t; rsys(SYS_clock_gettime, 0, &t); if (clk) lie(&t);
  if (o) *o = t.tv_sec; return t.tv_sec;
}
#define IO atomic_fetch_add(&nio, 1); pause_()
ssize_t write(int f, const void *b, size_t n) { IO; return rwrite(f, b, n); }
ssize_t writev(int f, const struct iovec *v, int n) { IO; return rwritev(f, v, n); }
ssize_t pwrite64(int f, const void *b, size_t n, off_t o) { IO; return rpwrite(f, b, n, o); }
ssize_t read(int f, void *b, size_t n) { IO; return rread(f, b, n); }
ssize_t pread64(int f, void *b, size_t n, off_t o) { IO; return rpread(f, b, n, o); }
int fsync(int f) { IO; return rfsync(f); }
int fdatasync(int f) { IO; return rfdatasync(f); }
int sync_file_range(int f, off_t o, off_t n, unsigned g) { IO; return rsfr(f, o, n, g); }
long syscall(long n, ...) {                                    /* the standard library's futex calls come through here */
  va_list a; va_start(a, n); long x[6]; for (int i = 0; i < 6; i++) x[i] = va_arg(a, long); va_end(a);
  if (n == SYS_futex) { atomic_fetch_add(&nfutex, 1); pause_(); }
  return rsys(n, x[0], x[1], x[2], x[3], x[4], x[5]);
}

/* Minimal reproducer for the shape of the JSON scan loop in CPython.
 *
 * Purpose: check whether the compiler vectorizes the scalar loop that
 * scanstring_unicode uses (CPython main, PyUnicode_1BYTE_KIND), and whether
 * profile-guided optimisation takes that vectorization away. In CI the same
 * comparison is done with two CPython builds of one commit (see
 * docs/PGO_REGRESJA_JSON.md); this file isolates the compiler behaviour in
 * seconds without building CPython.
 *
 * The build must use the same compiler and flags as the CPython build under
 * test, for example:
 *
 *   cc -O3 -fprofile-generate -o gen pgo_scanstr_repro.c && ./gen train_short
 *   cc -O3 -fprofile-use   -o use pgo_scanstr_repro.c && ./use
 *   cc -O3                 -o plain pgo_scanstr_repro.c && ./plain
 *
 * then compare ``objdump -d <binary>`` for ymm/zmm/xmm inside scan_scalar and
 * compare the reported GB/s on the long corpus.
 *
 * Note: GCC 12.2 does not vectorize this loop even without a profile, so the
 * instrument reports the same number for every build there. A compiler that
 * vectorizes it (GCC 15 does, per docs/PGO_REGRESJA_JSON.md) is required for
 * the experiment to say anything.
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#if defined(_MSC_VER)
#  include <intrin.h>
#  define COMPILER_BARRIER() _ReadWriteBarrier()
#else
#  define COMPILER_BARRIER() __asm__ __volatile__("" ::: "memory")
#endif

typedef long Py_ssize_t;

/* Exactly the shape of scanstring_unicode in CPython main. */
__attribute__((noinline))
static Py_ssize_t
scan_scalar(const unsigned char *buf, Py_ssize_t end, Py_ssize_t len, int strict)
{
    unsigned d = 0;
    Py_ssize_t next;
    for (next = end; next < len; next++) {
        d = buf[next];
        if (d == '"' || d == '\\') {
            break;
        }
        if (d <= 0x1f && strict) {
            return -1;
        }
    }
    return next;
}

static double
now_s(void)
{
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec + (double)ts.tv_nsec * 1e-9;
}

static unsigned char *
make_doc(size_t text_len, const char *filler)
{
    /* "TEXT" + closing quote + NUL */
    unsigned char *buf = malloc(text_len + 2);
    if (!buf) abort();
    memset(buf, filler[0], text_len);
    buf[text_len] = '"';
    buf[text_len + 1] = 0;
    return buf;
}

int
main(int argc, char **argv)
{
    const char *mode = argc > 1 ? argv[1] : "bench";
    const size_t long_len = 64 * 1024;
    unsigned char *long_doc = make_doc(long_len, "a");   /* plain ASCII text */
    unsigned char *short_doc = make_doc(8, "abcdefgh");

    if (strcmp(mode, "train_short") == 0) {
        /* Many short strings, as the CPython test suite mostly has. */
        unsigned long acc = 0;
        for (int i = 0; i < 200000; i++)
            acc += (unsigned long)scan_scalar(short_doc, 0, 8, 1);
        printf("train_short acc=%lu\n", acc);
        return 0;
    }
    if (strcmp(mode, "train_long") == 0) {
        unsigned long acc = 0;
        for (int i = 0; i < 2000; i++)
            acc += (unsigned long)scan_scalar(long_doc, 0, (Py_ssize_t)long_len, 1);
        printf("train_long acc=%lu\n", acc);
        return 0;
    }
    if (strcmp(mode, "train_mixed") == 0) {
        unsigned long acc = 0;
        for (int i = 0; i < 20000; i++) {
            acc += (unsigned long)scan_scalar(short_doc, 0, 8, 1);
            if ((i % 50) == 0)
                acc += (unsigned long)scan_scalar(long_doc, 0, (Py_ssize_t)long_len, 1);
        }
        printf("train_mixed acc=%lu\n", acc);
        return 0;
    }

    /* benchmark: long ASCII text, many repetitions. The barrier stops the
       compiler from hoisting the pure call out of the timing loop. */
    int reps = 4000;
    unsigned long acc = 0;
    double t0 = now_s();
    for (int i = 0; i < reps; i++) {
        COMPILER_BARRIER();
        acc += (unsigned long)scan_scalar(long_doc, 0, (Py_ssize_t)long_len, 1);
    }
    double t1 = now_s();
    double bytes = (double)long_len * reps;
    printf("long_ascii  %8.3f ns/call  %7.2f GB/s  acc=%lu\n",
           (t1 - t0) * 1e9 / reps, bytes / (t1 - t0) / 1e9, acc);

    /* benchmark: short strings (8 bytes) */
    reps = 2000000;
    t0 = now_s();
    acc = 0;
    for (int i = 0; i < reps; i++) {
        COMPILER_BARRIER();
        acc += (unsigned long)scan_scalar(short_doc, 0, 8, 1);
    }
    t1 = now_s();
    printf("short_ascii %8.3f ns/call  acc=%lu\n", (t1 - t0) * 1e9 / reps, acc);
    return 0;
}

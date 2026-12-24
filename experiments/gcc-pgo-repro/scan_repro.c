/* Standalone reproducer and loop-shape benchmark matching CPython's
 * Modules/_json.c:scanstring_unicode() hot scan loop.
 *
 * Compares 5 variants under identical flags (with and without -fprofile-use):
 *   1. shared_scalar       - original shared loop dispatching kind 1/2/4
 *   2. split_scalar        - separate monomorphic scalar loops per kind
 *   3. split_swar_direct   - split kind loops + 8-byte SWAR for 1-byte strings
 *   4. split_swar_prescan8 - split kind loops + 8-byte scalar pre-scan then SWAR
 *   5. split_swar_prescan16- split kind loops + 16-byte scalar pre-scan then SWAR
 *
 * Every variant returns the index of the terminating '"', '\\', or invalid
 * control character (< 0x20 when strict != 0), or `len` if none is found.
 */
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef int64_t Py_ssize_t;
typedef uint8_t Py_UCS1;
typedef uint16_t Py_UCS2;
typedef uint32_t Py_UCS4;

enum {
    KIND_1BYTE = 1,
    KIND_2BYTE = 2,
    KIND_4BYTE = 4,
};

typedef struct {
    Py_ssize_t idx;
    int control_err;
} ScanResult;

static inline Py_UCS4 read_char(int kind, const void *buf, Py_ssize_t i) {
    if (kind == KIND_1BYTE) {
        return ((const Py_UCS1 *)buf)[i];
    }
    if (kind == KIND_2BYTE) {
        return ((const Py_UCS2 *)buf)[i];
    }
    return ((const Py_UCS4 *)buf)[i];
}

__attribute__((noinline))
static ScanResult scan_shared_scalar(int kind, const void *buf, Py_ssize_t end,
                                     Py_ssize_t len, int strict) {
    Py_UCS4 d = 0;
    Py_ssize_t next;
    for (next = end; next < len; next++) {
        d = read_char(kind, buf, next);
        if (d == '"' || d == '\\') {
            break;
        }
        if (d < 0x20 && strict) {
            return (ScanResult){next, 1};
        }
    }
    return (ScanResult){next, 0};
}

__attribute__((noinline))
static ScanResult scan_scalar_1byte(const Py_UCS1 *bytes, Py_ssize_t end,
                                    Py_ssize_t len, int strict) {
    for (Py_ssize_t next = end; next < len; next++) {
        Py_UCS1 d = bytes[next];
        if (d == '"' || d == '\\') {
            return (ScanResult){next, 0};
        }
        if (d < 0x20 && strict) {
            return (ScanResult){next, 1};
        }
    }
    return (ScanResult){len, 0};
}

__attribute__((noinline))
static ScanResult scan_scalar_2byte(const Py_UCS2 *chars, Py_ssize_t end,
                                    Py_ssize_t len, int strict) {
    for (Py_ssize_t next = end; next < len; next++) {
        Py_UCS2 d = chars[next];
        if (d == '"' || d == '\\') {
            return (ScanResult){next, 0};
        }
        if (d < 0x20 && strict) {
            return (ScanResult){next, 1};
        }
    }
    return (ScanResult){len, 0};
}

__attribute__((noinline))
static ScanResult scan_scalar_4byte(const Py_UCS4 *chars, Py_ssize_t end,
                                    Py_ssize_t len, int strict) {
    for (Py_ssize_t next = end; next < len; next++) {
        Py_UCS4 d = chars[next];
        if (d == '"' || d == '\\') {
            return (ScanResult){next, 0};
        }
        if (d < 0x20 && strict) {
            return (ScanResult){next, 1};
        }
    }
    return (ScanResult){len, 0};
}

__attribute__((noinline))
static ScanResult scan_split_scalar(int kind, const void *buf, Py_ssize_t end,
                                    Py_ssize_t len, int strict) {
    if (kind == KIND_1BYTE) {
        return scan_scalar_1byte((const Py_UCS1 *)buf, end, len, strict);
    }
    if (kind == KIND_2BYTE) {
        return scan_scalar_2byte((const Py_UCS2 *)buf, end, len, strict);
    }
    return scan_scalar_4byte((const Py_UCS4 *)buf, end, len, strict);
}

static inline Py_ssize_t skip_swar_8(const Py_UCS1 *bytes, Py_ssize_t next,
                                     Py_ssize_t len) {
    const uint64_t ones = UINT64_C(0x0101010101010101);
    const uint64_t high = UINT64_C(0x8080808080808080);
    while (len - next >= 8) {
        uint64_t word;
        memcpy(&word, bytes + next, sizeof(word));
        uint64_t quote = word ^ UINT64_C(0x2222222222222222);
        uint64_t slash = word ^ UINT64_C(0x5c5c5c5c5c5c5c5c);
        uint64_t control = word & UINT64_C(0xe0e0e0e0e0e0e0e0);
        uint64_t special = ((quote - ones) & ~quote) |
                           ((slash - ones) & ~slash) |
                           ((control - ones) & ~control);
        if (special & high) {
            break;
        }
        next += 8;
    }
    return next;
}

__attribute__((noinline))
static ScanResult scan_swar_1byte_impl(const Py_UCS1 *bytes, Py_ssize_t end,
                                       Py_ssize_t len, int strict,
                                       Py_ssize_t prescan) {
    Py_ssize_t next = end;
    Py_ssize_t pre_limit = next + prescan;
    if (pre_limit > len) {
        pre_limit = len;
    }
    for (; next < pre_limit; next++) {
        Py_UCS1 d = bytes[next];
        if (d == '"' || d == '\\') {
            return (ScanResult){next, 0};
        }
        if (d < 0x20 && strict) {
            return (ScanResult){next, 1};
        }
    }
    next = skip_swar_8(bytes, next, len);
    for (; next < len; next++) {
        Py_UCS1 d = bytes[next];
        if (d == '"' || d == '\\') {
            return (ScanResult){next, 0};
        }
        if (d < 0x20 && strict) {
            return (ScanResult){next, 1};
        }
    }
    return (ScanResult){len, 0};
}

__attribute__((noinline))
static ScanResult scan_split_swar_direct(int kind, const void *buf,
                                         Py_ssize_t end, Py_ssize_t len,
                                         int strict) {
    if (kind == KIND_1BYTE) {
        return scan_swar_1byte_impl((const Py_UCS1 *)buf, end, len, strict, 0);
    }
    if (kind == KIND_2BYTE) {
        return scan_scalar_2byte((const Py_UCS2 *)buf, end, len, strict);
    }
    return scan_scalar_4byte((const Py_UCS4 *)buf, end, len, strict);
}

__attribute__((noinline))
static ScanResult scan_split_swar_prescan8(int kind, const void *buf,
                                           Py_ssize_t end, Py_ssize_t len,
                                           int strict) {
    if (kind == KIND_1BYTE) {
        return scan_swar_1byte_impl((const Py_UCS1 *)buf, end, len, strict, 8);
    }
    if (kind == KIND_2BYTE) {
        return scan_scalar_2byte((const Py_UCS2 *)buf, end, len, strict);
    }
    return scan_scalar_4byte((const Py_UCS4 *)buf, end, len, strict);
}

__attribute__((noinline))
static ScanResult scan_split_swar_prescan16(int kind, const void *buf,
                                            Py_ssize_t end, Py_ssize_t len,
                                            int strict) {
    if (kind == KIND_1BYTE) {
        return scan_swar_1byte_impl((const Py_UCS1 *)buf, end, len, strict, 16);
    }
    if (kind == KIND_2BYTE) {
        return scan_scalar_2byte((const Py_UCS2 *)buf, end, len, strict);
    }
    return scan_scalar_4byte((const Py_UCS4 *)buf, end, len, strict);
}

typedef ScanResult (*ScanFn)(int, const void *, Py_ssize_t, Py_ssize_t, int);

typedef struct {
    const char *name;
    ScanFn fn;
} Variant;

static const Variant kVariants[] = {
    {"shared_scalar", scan_shared_scalar},
    {"split_scalar", scan_split_scalar},
    {"split_swar_direct", scan_split_swar_direct},
    {"split_swar_prescan8", scan_split_swar_prescan8},
    {"split_swar_prescan16", scan_split_swar_prescan16},
};
enum { kNumVariants = 5 };

static double now_sec(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec + (double)ts.tv_nsec * 1e-9;
}

typedef struct {
    const char *name;
    int kind;
    void *buf;
    Py_ssize_t count;
    Py_ssize_t *offsets;
    Py_ssize_t *lens;
    int strict;
} Workload;

static void make_string_stream(Workload *w, const char *name, int kind,
                               Py_ssize_t count, Py_ssize_t min_len,
                               Py_ssize_t max_len, uint32_t fill_char,
                               uint32_t term_char, int strict) {
    w->name = name;
    w->kind = kind;
    w->count = count;
    w->strict = strict;
    w->offsets = malloc((size_t)count * sizeof(Py_ssize_t));
    w->lens = malloc((size_t)count * sizeof(Py_ssize_t));
    Py_ssize_t total = 0;
    uint64_t state = 0x123456789abcdef0ULL;
    for (Py_ssize_t i = 0; i < count; i++) {
        state = state * 6364136223846793005ULL + 1ULL;
        Py_ssize_t span = max_len - min_len + 1;
        Py_ssize_t slen = min_len + (Py_ssize_t)((state >> 32) % (uint64_t)span);
        w->offsets[i] = total;
        total += slen + 1;
        w->lens[i] = total;
    }
    size_t elem = (size_t)kind;
    w->buf = malloc((size_t)total * elem);
    if (!w->buf || !w->offsets || !w->lens) {
        fprintf(stderr, "out of memory\n");
        exit(1);
    }
    for (Py_ssize_t i = 0; i < count; i++) {
        Py_ssize_t off = w->offsets[i];
        Py_ssize_t end = w->lens[i] - 1;
        for (Py_ssize_t j = off; j < end; j++) {
            if (kind == KIND_1BYTE) {
                ((Py_UCS1 *)w->buf)[j] = (Py_UCS1)fill_char;
            } else if (kind == KIND_2BYTE) {
                ((Py_UCS2 *)w->buf)[j] = (Py_UCS2)fill_char;
            } else {
                ((Py_UCS4 *)w->buf)[j] = fill_char;
            }
        }
        if (kind == KIND_1BYTE) {
            ((Py_UCS1 *)w->buf)[end] = (Py_UCS1)term_char;
        } else if (kind == KIND_2BYTE) {
            ((Py_UCS2 *)w->buf)[end] = (Py_UCS2)term_char;
        } else {
            ((Py_UCS4 *)w->buf)[end] = term_char;
        }
    }
}

static void verify_all(void) {
    Py_UCS1 b1[128];
    Py_UCS2 b2[128];
    Py_UCS4 b4[128];
    for (int len = 0; len <= 96; len++) {
        for (int pos = 0; pos <= len; pos++) {
            for (int strict = 0; strict <= 1; strict++) {
                uint32_t specials[] = {'"', '\\', 0x01, 0x1f, 0xe9, 'a'};
                for (int s = 0; s < 6; s++) {
                    for (int i = 0; i < len; i++) {
                        b1[i] = (i == pos) ? (Py_UCS1)specials[s] : 'x';
                        b2[i] = (i == pos) ? (Py_UCS2)specials[s] : 0x0141;
                        b4[i] = (i == pos) ? specials[s] : 0x1f40d;
                    }
                    int kinds[] = {KIND_1BYTE, KIND_2BYTE, KIND_4BYTE};
                    const void *bufs[] = {b1, b2, b4};
                    for (int k = 0; k < 3; k++) {
                        ScanResult ref =
                            scan_shared_scalar(kinds[k], bufs[k], 0, len, strict);
                        for (int v = 1; v < kNumVariants; v++) {
                            ScanResult got =
                                kVariants[v].fn(kinds[k], bufs[k], 0, len, strict);
                            if (got.idx != ref.idx ||
                                got.control_err != ref.control_err) {
                                fprintf(stderr,
                                        "mismatch v=%s kind=%d len=%d pos=%d "
                                        "strict=%d s=%d: got=(%lld,%d) ref=(%lld,%d)\n",
                                        kVariants[v].name, kinds[k], len, pos,
                                        strict, s, (long long)got.idx,
                                        got.control_err, (long long)ref.idx,
                                        ref.control_err);
                                exit(1);
                            }
                        }
                    }
                }
            }
        }
    }
}

static int cmp_double(const void *a, const void *b) {
    double da = *(const double *)a;
    double db = *(const double *)b;
    return (da > db) - (da < db);
}

static double median(double *vals, int n) {
    qsort(vals, (size_t)n, sizeof(double), cmp_double);
    if (n % 2 == 1) {
        return vals[n / 2];
    }
    return 0.5 * (vals[n / 2 - 1] + vals[n / 2]);
}

static void run_workload(const Workload *w, int v, volatile uint64_t *sink) {
    ScanFn fn = kVariants[v].fn;
    uint64_t acc = 0;
    for (Py_ssize_t i = 0; i < w->count; i++) {
        ScanResult r = fn(w->kind, w->buf, w->offsets[i], w->lens[i], w->strict);
        acc += (uint64_t)r.idx + (uint64_t)r.control_err;
    }
    *sink += acc;
}

int main(int argc, char **argv) {
    int train_mode = (argc == 2 && strcmp(argv[1], "--train") == 0);
    verify_all();

    Workload workloads[6];
    /* Mimic CPython's PGO training mix: predominantly short strings/keys. */
    make_string_stream(&workloads[0], "short_fields", KIND_1BYTE, 4096, 1, 14, 'a', '"', 1);
    make_string_stream(&workloads[1], "mixed_lengths", KIND_1BYTE, 1024, 0, 256, 'a', '"', 1);
    make_string_stream(&workloads[2], "ascii_long", KIND_1BYTE, 128, 900, 960, 'T', '"', 1);
    make_string_stream(&workloads[3], "latin1_long", KIND_1BYTE, 128, 900, 960, 0xe9, '"', 1);
    make_string_stream(&workloads[4], "bmp_long", KIND_2BYTE, 128, 900, 960, 0x0141, '"', 1);
    make_string_stream(&workloads[5], "wide4_long", KIND_4BYTE, 128, 900, 960, 0x1f40d, '"', 1);

    volatile uint64_t sink = 0;
    if (train_mode) {
        /* Skew training toward short strings like CPython's test suite PGO profile. */
        for (int iter = 0; iter < 400; iter++) {
            for (int v = 0; v < kNumVariants; v++) {
                run_workload(&workloads[0], v, &sink);
                if (iter % 16 == 0) {
                    run_workload(&workloads[1], v, &sink);
                }
            }
        }
        printf("trained sink=%llu\n", (unsigned long long)sink);
        return 0;
    }

    const int rounds = 12;
    printf("workload,variant,median_us\n");
    for (int wi = 0; wi < 6; wi++) {
        double samples[kNumVariants][12];
        for (int r = 0; r < rounds; r++) {
            for (int k = 0; k < kNumVariants; k++) {
                int v = (k + r) % kNumVariants;
                /* Warmup once. */
                run_workload(&workloads[wi], v, &sink);
                int passes = 0;
                double start = now_sec();
                double elapsed;
                do {
                    for (int p = 0; p < 16; p++) {
                        run_workload(&workloads[wi], v, &sink);
                    }
                    passes += 16;
                    elapsed = now_sec() - start;
                } while (elapsed < 0.04);
                samples[v][r] = (elapsed / passes) * 1e6;
            }
        }
        double base = median(samples[0], rounds);
        printf("summary %s: shared_scalar=%.2fus", workloads[wi].name, base);
        for (int v = 1; v < kNumVariants; v++) {
            double m = median(samples[v], rounds);
            double saved = 100.0 * (1.0 - m / base);
            printf(" | %s=%.2fus (%+.1f%%)", kVariants[v].name, m, saved);
        }
        printf("\n");
    }
    for (int wi = 0; wi < 6; wi++) {
        free(workloads[wi].buf);
        free(workloads[wi].offsets);
        free(workloads[wi].lens);
    }
    (void)sink;
    return 0;
}

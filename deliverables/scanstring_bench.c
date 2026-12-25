/* Standalone benchmark and correctness check for JSON string scanning.
 *
 * Compares the strategies that deliverables/cpython-json.patch (v1) and
 * deliverables/cpython-json-v2.patch (v2) put into Modules/_json.c without
 * building CPython, so a claim about the scanner can be checked in seconds:
 *
 *   v0  scalar      CPython main: the byte loop, relies on the compiler
 *   v1  patch8      v1 patch: 8-byte SWAR, only when >= 32 bytes remain,
 *                   scalar loop still walks the word that holds the match
 *   v2  swar8       same block test without the remaining-document heuristic
 *   v3  sse2_16     v2 patch: 16-byte SSE2, movemask + ctz
 *   v4  avx2_32     32-byte AVX2 when the compiler targets it
 *   v5  swarctz     8-byte SWAR that locates the byte with ctz (portable v2)
 *   v6  sse2swar    16-byte SSE2 with an 8-byte SWAR tail
 *   v7  neonsim     scalar simulation of the AArch64 block path in v3
 *
 * Every variant must return the index of the first byte that is '"', '\\' or,
 * in strict mode, below 0x20, and len when there is none. "fuzz" at the end
 * compares the variants on random buffers.
 *
 *   cc -O3 -o scanstring_bench scanstring_bench.c && ./scanstring_bench
 *
 * Note on interpretation: on x86-64 with GCC 15 a plain -O3 build vectorizes
 * the scalar loop itself, so v0 is not slow there; the GCC 15 profile-guided
 * build does not, which is where the block loops pay off. Check the generated
 * code of the build you measure (`objdump -d` for ymm/zmm/xmm in the scan
 * loop) instead of assuming.
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#if defined(__SSE2__)
#  include <emmintrin.h>
#  define HAVE_SSE2 1
#endif
#if defined(__AVX2__)
#  include <immintrin.h>
#  define HAVE_AVX2 1
#endif

typedef long Py_ssize_t;

static inline int
is_special(unsigned d, int strict)
{
    return d == '"' || d == '\\' || (strict && d <= 0x1f);
}

__attribute__((noinline))
static Py_ssize_t
v0_scalar(const unsigned char *buf, Py_ssize_t end, Py_ssize_t len, int strict)
{
    unsigned d = 0;
    Py_ssize_t next;
    for (next = end; next < len; next++) {
        d = buf[next];
        if (d == '"' || d == '\\') break;
        if (d <= 0x1f && strict) return next;
    }
    return next;
}

#define ONES UINT64_C(0x0101010101010101)
#define HIGH UINT64_C(0x8080808080808080)

static inline uint64_t
swar_special(uint64_t word, int strict)
{
    uint64_t quote = word ^ UINT64_C(0x2222222222222222);
    uint64_t slash = word ^ UINT64_C(0x5c5c5c5c5c5c5c5c);
    uint64_t special = ((quote - ONES) & ~quote) | ((slash - ONES) & ~slash);
    if (strict) {
        uint64_t control = word & UINT64_C(0xe0e0e0e0e0e0e0e0);
        special |= (control - ONES) & ~control;
    }
    return special;
}

__attribute__((noinline))
static Py_ssize_t
v1_patch8(const unsigned char *bytes, Py_ssize_t end, Py_ssize_t len, int strict)
{
    Py_ssize_t next = end;
    if (len - next >= 32) {
        while (len - next >= 8) {
            uint64_t word;
            memcpy(&word, bytes + next, sizeof(word));
            if (swar_special(word, strict) & HIGH) break;
            next += 8;
        }
    }
    for (; next < len; next++) {
        unsigned d = bytes[next];
        if (d == '"' || d == '\\') break;
        if (d <= 0x1f && strict) return next;
    }
    return next;
}

__attribute__((noinline))
static Py_ssize_t
v2_swar8(const unsigned char *bytes, Py_ssize_t end, Py_ssize_t len, int strict)
{
    Py_ssize_t next = end;
    while (len - next >= 8) {
        uint64_t word;
        memcpy(&word, bytes + next, sizeof(word));
        if (swar_special(word, strict) & HIGH) break;
        next += 8;
    }
    for (; next < len; next++) {
        unsigned d = bytes[next];
        if (d == '"' || d == '\\') break;
        if (d <= 0x1f && strict) return next;
    }
    return next;
}

#if defined(HAVE_SSE2)
/* mask of the bytes that end a chunk: '"', '\\' and, when strict, < 0x20 */
static inline unsigned
sse2_mask(__m128i chunk, __m128i q, __m128i s, __m128i below, __m128i zero,
          int strict)
{
    __m128i m = _mm_or_si128(_mm_cmpeq_epi8(chunk, q), _mm_cmpeq_epi8(chunk, s));
    if (strict) {
        m = _mm_or_si128(m, _mm_cmpeq_epi8(_mm_subs_epu8(chunk, below), zero));
    }
    return (unsigned)_mm_movemask_epi8(m);
}

__attribute__((noinline))
static Py_ssize_t
v3_sse2_16(const unsigned char *bytes, Py_ssize_t end, Py_ssize_t len, int strict)
{
    Py_ssize_t next = end;
    const __m128i q = _mm_set1_epi8('"');
    const __m128i s = _mm_set1_epi8('\\');
    const __m128i below = _mm_set1_epi8(0x1f);
    const __m128i zero = _mm_setzero_si128();
    while (len - next >= 16) {
        unsigned mask = sse2_mask(
            _mm_loadu_si128((const __m128i *)(bytes + next)), q, s, below, zero,
            strict);
        if (mask) return next + __builtin_ctz(mask);
        next += 16;
    }
    while (next < len) {
        unsigned d = bytes[next];
        if (d == '"' || d == '\\') break;
        if (d <= 0x1f && strict) return next;
        next++;
    }
    return next;
}

__attribute__((noinline))
static Py_ssize_t
v6_sse2_swar(const unsigned char *bytes, Py_ssize_t end, Py_ssize_t len, int strict)
{
    Py_ssize_t next = end;
    const __m128i q = _mm_set1_epi8('"');
    const __m128i s = _mm_set1_epi8('\\');
    const __m128i below = _mm_set1_epi8(0x1f);
    const __m128i zero = _mm_setzero_si128();
    while (len - next >= 16) {
        unsigned mask = sse2_mask(
            _mm_loadu_si128((const __m128i *)(bytes + next)), q, s, below, zero,
            strict);
        if (mask) return next + __builtin_ctz(mask);
        next += 16;
    }
    if (len - next >= 8) {
        uint64_t word;
        memcpy(&word, bytes + next, sizeof(word));
        uint64_t found = swar_special(word, strict) & HIGH;
        if (found) return next + (Py_ssize_t)(__builtin_ctzll(found) >> 3);
    }
    while (next < len) {
        unsigned d = bytes[next];
        if (d == '"' || d == '\\') break;
        if (d <= 0x1f && strict) return next;
        next++;
    }
    return next;
}
#endif

#if defined(HAVE_AVX2)
__attribute__((noinline))
static Py_ssize_t
v4_avx2_32(const unsigned char *bytes, Py_ssize_t end, Py_ssize_t len, int strict)
{
    Py_ssize_t next = end;
    const __m256i q = _mm256_set1_epi8('"');
    const __m256i s = _mm256_set1_epi8('\\');
    const __m256i below = _mm256_set1_epi8(0x1f);
    const __m256i zero = _mm256_setzero_si256();
    while (len - next >= 32) {
        __m256i chunk = _mm256_loadu_si256((const __m256i *)(bytes + next));
        __m256i m = _mm256_or_si256(_mm256_cmpeq_epi8(chunk, q),
                                    _mm256_cmpeq_epi8(chunk, s));
        if (strict) {
            m = _mm256_or_si256(
                m, _mm256_cmpeq_epi8(_mm256_subs_epu8(chunk, below), zero));
        }
        unsigned mask = (unsigned)_mm256_movemask_epi8(m);
        if (mask) return next + __builtin_ctz(mask);
        next += 32;
    }
    while (next < len) {
        unsigned d = bytes[next];
        if (d == '"' || d == '\\') break;
        if (d <= 0x1f && strict) return next;
        next++;
    }
    return next;
}
#endif

/* Portable version of the v2 patch: 8 bytes at a time, the byte is located with
   ctz, so the scalar loop never runs over the word that held the match. */
__attribute__((noinline))
static Py_ssize_t
v5_swarctz(const unsigned char *bytes, Py_ssize_t end, Py_ssize_t len, int strict)
{
    Py_ssize_t next = end;
    while (len - next >= 8) {
        uint64_t word;
        memcpy(&word, bytes + next, sizeof(word));
        uint64_t found = swar_special(word, strict) & HIGH;
        if (found) {
            return next + (Py_ssize_t)(__builtin_ctzll(found) >> 3);
        }
        next += 8;
    }
    while (next < len) {
        unsigned d = bytes[next];
        if (d == '"' || d == '\\') break;
        if (d <= 0x1f && strict) return next;
        next++;
    }
    return next;
}

/* Scalar simulation of the AArch64 path in cpython-json-v3.patch: one 16-byte
   block is compared as a whole, presence of a match is a reduction, and the
   position comes from the lowest set byte of the two 64-bit halves. The real
   code does the same operations with vld1q_u8/vceqq_u8/vcleq_u8/vmaxvq_u8; the
   ARM64 workflow runs it on hardware. Simulating it here means the locate step
   is fuzzed on any machine. */
__attribute__((noinline))
static Py_ssize_t
v7_neonsim(const unsigned char *bytes, Py_ssize_t end, Py_ssize_t len, int strict)
{
    Py_ssize_t next = end;
    while (len - next >= 16) {
        uint64_t lo, hi;
        memcpy(&lo, bytes + next, sizeof(lo));
        memcpy(&hi, bytes + next + 8, sizeof(hi));
        uint64_t found_lo = swar_special(lo, strict) & HIGH;
        uint64_t found_hi = swar_special(hi, strict) & HIGH;
        if ((found_lo | found_hi) != 0) {
            if (found_lo) {
                return next + (Py_ssize_t)(__builtin_ctzll(found_lo) >> 3);
            }
            return next + 8 + (Py_ssize_t)(__builtin_ctzll(found_hi) >> 3);
        }
        next += 16;
    }
    while (next < len) {
        unsigned d = bytes[next];
        if (d == '"' || d == '\\') break;
        if (d <= 0x1f && strict) return next;
        next++;
    }
    return next;
}

typedef Py_ssize_t (*scan_fn)(const unsigned char *, Py_ssize_t, Py_ssize_t, int);

static double
now_s(void)
{
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec + (double)ts.tv_nsec * 1e-9;
}

/* The start index of every string in a JSON document, so per-value costs can be
   measured instead of the trivial "first quote is right there" case. */
static Py_ssize_t *
value_starts(const unsigned char *buf, size_t len, size_t *out_n)
{
    Py_ssize_t *idx = malloc(sizeof(Py_ssize_t) * (len + 1));
    size_t n = 0;
    for (size_t i = 0; i < len; i++) {
        if (buf[i] == '"') {
            idx[n++] = (Py_ssize_t)i + 1;
            for (i++; i < len && buf[i] != '"'; i++) {}
        }
    }
    *out_n = n;
    return idx;
}

static unsigned char *
slurp(const char *path, size_t *out_len)
{
    FILE *f = fopen(path, "rb");
    if (!f) return NULL;
    if (fseek(f, 0, SEEK_END) != 0) { fclose(f); return NULL; }
    long n = ftell(f);
    if (n < 0) { fclose(f); return NULL; }
    rewind(f);
    unsigned char *buf = malloc((size_t)n + 1);
    if (fread(buf, 1, (size_t)n, f) != (size_t)n) { fclose(f); free(buf); return NULL; }
    fclose(f);
    *out_len = (size_t)n;
    return buf;
}

/* Array of short string values, the shape of telemetry rows and API payloads. */
static unsigned char *
make_short_fields(size_t n, size_t value_len, size_t *out_len)
{
    size_t cap = n * (value_len + 128) + 64;
    unsigned char *buf = malloc(cap);
    size_t p = 0;
    p += (size_t)sprintf((char *)buf + p, "[");
    for (size_t i = 0; i < n; i++) {
        if (i) p += (size_t)sprintf((char *)buf + p, ",");
        p += (size_t)sprintf((char *)buf + p, "{\"id\":%zu,\"name\":\"", i);
        memset(buf + p, 'a', value_len);
        p += value_len;
        p += (size_t)sprintf((char *)buf + p,
                             "\",\"region\":\"eu-west-1\",\"unit\":\"ms\"}");
    }
    p += (size_t)sprintf((char *)buf + p, "]");
    *out_len = p;
    return buf;
}

static void
bench_bytes(const char *label, const unsigned char *buf, size_t len, int reps,
            scan_fn *fns, const char **names, int nfns)
{
    printf("%-20s", label);
    for (int k = 0; k < nfns; k++) {
        double best = 1e9;
        for (int r = 0; r < reps; r++) {
            double t0 = now_s();
            (void)fns[k](buf, 1, (Py_ssize_t)len, 1);
            double dt = now_s() - t0;
            if (dt < best) best = dt;
        }
        printf("  %s=%6.1f GB/s", names[k], (double)len / best / 1e9);
    }
    printf("\n");
}

static volatile unsigned long sink;

static void
bench_values(const char *label, const unsigned char *buf, size_t len, int reps,
             scan_fn *fns, const char **names, int nfns)
{
    size_t nvalues = 0;
    Py_ssize_t *starts = value_starts(buf, len, &nvalues);
    printf("%-20s", label);
    for (int k = 0; k < nfns; k++) {
        double best = 1e9;
        for (int r = 0; r < reps; r++) {
            double t0 = now_s();
            unsigned long acc = 0;
            for (size_t v = 0; v < nvalues; v++)
                acc += (unsigned long)fns[k](buf, starts[v], (Py_ssize_t)len, 1);
            sink += acc;
            double dt = now_s() - t0;
            if (dt < best) best = dt;
        }
        printf("  %s=%6.2f ns/str", names[k], best * 1e9 / (double)nvalues);
    }
    printf("\n");
    free(starts);
}

int
main(int argc, char **argv)
{
    scan_fn fns[] = {v0_scalar, v1_patch8, v2_swar8, v5_swarctz, v7_neonsim,
#if defined(HAVE_SSE2)
                     v3_sse2_16, v6_sse2_swar,
#endif
#if defined(HAVE_AVX2)
                     v4_avx2_32,
#endif
    };
    const char *names[] = {"v0_scalar", "v1_patch8", "v2_swar8", "v5_swarctz", "v7_neonsim",
#if defined(HAVE_SSE2)
                           "v3_sse2", "v6_sse2swar",
#endif
#if defined(HAVE_AVX2)
                           "v4_avx2",
#endif
    };
    int nfns = (int)(sizeof(fns) / sizeof(fns[0]));

    printf("--- single long 1-byte value, 256 KiB, no escapes ---\n");
    size_t len = 256 * 1024;
    unsigned char *buf = malloc(len + 2);
    memset(buf, 'a', len);
    buf[len] = '"';
    bench_bytes("long_ascii", buf, len, 60, fns, names, nfns);
    memset(buf, 0xc3, len);
    bench_bytes("long_latin1", buf, len, 60, fns, names, nfns);
    buf[len - 200] = '\\';
    bench_bytes("escape_near_end", buf, len, 60, fns, names, nfns);
    free(buf);

    printf("--- every string of a document, per-value cost ---\n");
    size_t dlen;
    unsigned char *doc = make_short_fields(4000, 8, &dlen);
    printf("   (%zu B, 8-byte values)\n", dlen);
    bench_values("short_values_8B", doc, dlen, 120, fns, names, nfns);
    free(doc);
    doc = make_short_fields(400, 40, &dlen);
    printf("   (%zu B, 40-byte values)\n", dlen);
    bench_values("medium_values_40B", doc, dlen, 120, fns, names, nfns);
    free(doc);

    if (argc > 1) {
        doc = slurp(argv[1], &dlen);
        if (doc) {
            printf("--- %s ---\n", argv[1]);
            bench_values("file_values", doc, dlen, 60, fns, names, nfns);
            free(doc);
        }
    }

    /* correctness: every variant must agree with the scalar loop */
    {
        unsigned seed = 12345;
        int bad = 0;
        for (int trial = 0; trial < 200000; trial++) {
            size_t n = 1 + (size_t)((seed = seed * 1103515245u + 12345u) >> 16) % 96;
            unsigned char *b = malloc(n);
            for (size_t i = 0; i < n; i++) {
                seed = seed * 1103515245u + 12345u;
                unsigned r = (seed >> 16) % 100;
                b[i] = r < 90 ? (unsigned char)('a' + r % 26)
                              : (r < 93 ? (unsigned char)'"'
                                        : (r < 96 ? (unsigned char)'\\'
                                                   : (unsigned char)(r % 0x20)));
            }
            for (int strict = 0; strict < 2; strict++) {
                Py_ssize_t want = v0_scalar(b, 0, (Py_ssize_t)n, strict);
                for (int k = 1; k < nfns; k++) {
                    Py_ssize_t got = fns[k](b, 0, (Py_ssize_t)n, strict);
                    if (got != want && bad++ < 5) {
                        printf("MISMATCH %s trial=%d len=%zu strict=%d want=%ld got=%ld\n",
                               names[k], trial, n, strict, want, got);
                    }
                }
            }
            free(b);
        }
        printf("fuzz: %s (%d mismatches, 200000 buffers x 2 modes)\n",
               bad ? "FAIL" : "ok", bad);
        return bad ? 1 : 0;
    }
}

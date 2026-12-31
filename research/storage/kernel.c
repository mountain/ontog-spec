/* 0003. GCC on x86-64, little endian with SSE2.
   Each function reads n bytes, writes the first LF offset (n on a miss)
   and returns the count. Keep the three instruction paths distinct. */
#include <emmintrin.h>
#include <stdint.h>
#include <string.h>

#pragma GCC optimize("no-tree-vectorize")

static inline uint64_t finish(const unsigned char *p, size_t n, size_t i,
                              uint64_t first, uint64_t count, uint64_t *prefix) {
    for (; i < n; ++i) {
        if (p[i] == 0x0a) {
            if (first == n) first = i;
            ++count;
        }
    }
    *prefix = first;
    return count;
}

uint64_t lf_scalar(const unsigned char *p, size_t n, uint64_t *prefix) {
    return finish(p, n, 0, n, 0, prefix);
}

uint64_t lf_word(const unsigned char *p, size_t n, uint64_t *prefix) {
    const uint64_t low = UINT64_C(0x7f7f7f7f7f7f7f7f);
    const uint64_t ones = UINT64_C(0x0101010101010101);
    uint64_t first = n, count = 0;
    size_t i = 0;
    for (; n - i >= 8; i += 8) {
        uint64_t x;
        memcpy(&x, p + i, sizeof x);
        x ^= UINT64_C(0x0a0a0a0a0a0a0a0a);
        /* Low seven bits plus 127 never carry into a neighboring byte.
           The inverted high bit marks exactly those bytes where x is zero. */
        uint64_t hits = ~(((x & low) + low) | x | low);
        if (first == n && hits) first = i + __builtin_ctzll(hits) / 8;
        /* Sum eight 0/1 bytes into the most significant byte. */
        count += ((hits >> 7) * ones) >> 56;
    }
    return finish(p, n, i, first, count, prefix);
}

uint64_t lf_simd(const unsigned char *p, size_t n, uint64_t *prefix) {
    const __m128i lf = _mm_set1_epi8(0x0a);
    const __m128i ones = _mm_set1_epi8(1);
    const __m128i zero = _mm_setzero_si128();
    __m128i sums = zero;
    size_t i = 0;
    uint64_t first = n;
    for (; n - i >= 16; i += 16) {
        __m128i block = _mm_loadu_si128((const __m128i_u *)(p + i));
        __m128i hits = _mm_cmpeq_epi8(block, lf);
        if (first == n) {
            unsigned mask = _mm_movemask_epi8(hits);
            if (mask) first = i + __builtin_ctz(mask);
        }
        /* Count the 0/1 bytes in two groups of eight. */
        __m128i groups = _mm_sad_epu8(_mm_and_si128(hits, ones), zero);
        sums = _mm_add_epi64(sums, groups);
    }
    uint64_t lanes[2];
    memcpy(lanes, &sums, sizeof lanes);
    return finish(p, n, i, first, lanes[0] + lanes[1], prefix);
}

/* The inner loops of matrix products and of distances between rows, for the vectors of the processor.
 *
 * Every number of a result is summed up in the order of a simple loop, and there are no fused
 * multiply-adds. So the results are the same to the last bit on every processor.
 *
 * A kernel computes a strip that is one or two vectors wide, for a few rows at once: a processor starts
 * the next addition long before the last one is done, so it needs that many independent sums. */

#define STRIP_MAX 16  /* the widest strip, in numbers */
#define STRIP_ROWS 128 /* how many rows of a strip are used together. They fit in the first cache. */

typedef struct Strip {
    i32 width;
    /* out[r][c] += sum of a[r * a_row + j * a_column] * b[j * b_row + c] for all j < k */
    void (*multiply)(f64 *out, ptrdiff_t out_row, const f64 *a, ptrdiff_t a_row, ptrdiff_t a_column, const f64 *b,
                     ptrdiff_t b_row, ptrdiff_t k, ptrdiff_t rows);
    /* out[r][c] += sum of (a[r][j] - b[j * width + c])^2 for all j < k */
    void (*distances)(f64 *const *out, const f64 *const *a, const f64 *b, ptrdiff_t k, ptrdiff_t rows);
} Strip;

#define STRIP_KERNELS(NAME, TARGET, BYTES, VECTORS, ROWS)                                                  \
    typedef f64 NAME##_vector __attribute__((vector_size(BYTES), aligned(8), may_alias));                  \
    TARGET static inline __attribute__((always_inline)) void NAME##_multiply_rows(                         \
        f64 *out, ptrdiff_t out_row, const f64 *a, ptrdiff_t a_row, ptrdiff_t a_column, const f64 *b, ptrdiff_t b_row,     \
        ptrdiff_t k, int rows) {                                                                               \
        enum { WIDTH = BYTES / 8 };                                                                        \
        NAME##_vector sum[ROWS][VECTORS];                                                                  \
        _Pragma("GCC unroll 16") for (int r = 0; r < rows; r++)                                            \
            _Pragma("GCC unroll 2") for (int v = 0; v < VECTORS; v++)                                      \
                sum[r][v] = *(const NAME##_vector *) (out + r * out_row + v * WIDTH);                      \
        for (ptrdiff_t j = 0; j < k; j++) {                                                                    \
            NAME##_vector row[VECTORS];                                                                    \
            _Pragma("GCC unroll 2") for (int v = 0; v < VECTORS; v++)                                      \
                row[v] = *(const NAME##_vector *) (b + j * b_row + v * WIDTH);                             \
            _Pragma("GCC unroll 16") for (int r = 0; r < rows; r++) {                                      \
                f64 factor = a[r * a_row + j * a_column];                                                  \
                _Pragma("GCC unroll 2") for (int v = 0; v < VECTORS; v++) sum[r][v] += factor * row[v];    \
            }                                                                                              \
        }                                                                                                  \
        _Pragma("GCC unroll 16") for (int r = 0; r < rows; r++)                                            \
            _Pragma("GCC unroll 2") for (int v = 0; v < VECTORS; v++)                                      \
                *(NAME##_vector *) (out + r * out_row + v * WIDTH) = sum[r][v];                            \
    }                                                                                                      \
    TARGET static void NAME##_multiply(f64 *out, ptrdiff_t out_row, const f64 *a, ptrdiff_t a_row, ptrdiff_t a_column, \
                                       const f64 *b, ptrdiff_t b_row, ptrdiff_t k, ptrdiff_t rows) {                   \
        ptrdiff_t r = 0;                                                                                       \
        for (; r + ROWS <= rows; r += ROWS)                                                                \
            NAME##_multiply_rows(out + r * out_row, out_row, a + r * a_row, a_row, a_column, b, b_row, k, ROWS); \
        for (; r < rows; r++)                                                                              \
            NAME##_multiply_rows(out + r * out_row, out_row, a + r * a_row, a_row, a_column, b, b_row, k, 1); \
    }                                                                                                      \
    TARGET static inline __attribute__((always_inline)) void NAME##_distances_rows(                        \
        f64 *const *out, const f64 *const *a, const f64 *b, ptrdiff_t k, int rows) {                           \
        enum { WIDTH = BYTES / 8 };                                                                        \
        NAME##_vector sum[4][VECTORS];                                                                     \
        const f64 *from[4];                                                                                \
        _Pragma("GCC unroll 4") for (int r = 0; r < rows; r++) {                                           \
            from[r] = a[r];                                                                                \
            _Pragma("GCC unroll 2") for (int v = 0; v < VECTORS; v++)                                      \
                sum[r][v] = *(const NAME##_vector *) (out[r] + v * WIDTH);                                 \
        }                                                                                                  \
        for (ptrdiff_t j = 0; j < k; j++) {                                                                    \
            _Pragma("GCC unroll 4") for (int r = 0; r < rows; r++) {                                       \
                f64 value = from[r][j];                                                                    \
                _Pragma("GCC unroll 2") for (int v = 0; v < VECTORS; v++) {                                \
                    NAME##_vector d = value - *(const NAME##_vector *) (b + (j * VECTORS + v) * WIDTH);    \
                    sum[r][v] += d * d;                                                                    \
                }                                                                                          \
            }                                                                                              \
        }                                                                                                  \
        _Pragma("GCC unroll 4") for (int r = 0; r < rows; r++)                                             \
            _Pragma("GCC unroll 2") for (int v = 0; v < VECTORS; v++)                                      \
                *(NAME##_vector *) (out[r] + v * WIDTH) = sum[r][v];                                       \
    }                                                                                                      \
    TARGET static void NAME##_distances(f64 *const *out, const f64 *const *a, const f64 *b, ptrdiff_t k, ptrdiff_t rows) { \
        ptrdiff_t r = 0;                                                                                       \
        for (; r + 4 <= rows; r += 4) NAME##_distances_rows(out + r, a + r, b, k, 4);                      \
        for (; r < rows; r++) NAME##_distances_rows(out + r, a + r, b, k, 1);                              \
    }

#define STRIP(NAME, WIDTH) {WIDTH, NAME##_multiply, NAME##_distances}

STRIP_KERNELS(strip1, , 8, 1, 8)
STRIP_KERNELS(strip2, , 16, 1, 8)
STRIP_KERNELS(strip4, , 16, 2, 4)
/* From wide to narrow. The last columns of a matrix take the narrow ones. */
static const Strip strips_16[] = {STRIP(strip4, 4), STRIP(strip2, 2), STRIP(strip1, 1)};

#ifdef __x86_64__
#define AVX2 __attribute__((target("avx2")))
#define AVX512 __attribute__((target("avx512f")))
STRIP_KERNELS(avx4, AVX2, 32, 1, 8)
STRIP_KERNELS(avx8, AVX2, 32, 2, 4)
STRIP_KERNELS(avx512_8, AVX512, 64, 1, 8)
STRIP_KERNELS(avx512_16, AVX512, 64, 2, 8)
static const Strip strips_32[] = {STRIP(avx8, 8), STRIP(avx4, 4), STRIP(strip2, 2), STRIP(strip1, 1)};
static const Strip strips_64[] = {
    STRIP(avx512_16, 16), STRIP(avx512_8, 8), STRIP(avx4, 4), STRIP(strip2, 2), STRIP(strip1, 1),
};
#endif

static const Strip *strips(void) {
#ifdef __x86_64__
    static const Strip *best; /* threads that come at the same time all find the same */
    const Strip *known = __atomic_load_n(&best, __ATOMIC_RELAXED);
    if (known) return known;
    __builtin_cpu_init();
    known = __builtin_cpu_supports("avx512f") ? strips_64 : __builtin_cpu_supports("avx2") ? strips_32 : strips_16;
    __atomic_store_n(&best, known, __ATOMIC_RELAXED);
    return known;
#else
    return strips_16;
#endif
}

/* out += a * b, where a is n x k and b is k x m. Every matrix begins at a position of an array, and
 * tells how far apart its rows are; with a_column, a can also be read as its transpose. */
void eer_matrix_multiply(void *out, i32 out_at, i32 out_row, const void *a, i32 a_at, i32 a_row, i32 a_column,
                         const void *b, i32 b_at, i32 b_row, i32 n, i32 k, i32 m) {
    f64 copy[STRIP_ROWS * STRIP_MAX] __attribute__((aligned(64)));
    f64 *to = (f64 *) EER_DATA(out) + out_at;
    const f64 *left = (const f64 *) EER_DATA(a) + a_at, *right = (const f64 *) EER_DATA(b) + b_at;
    for (ptrdiff_t first = 0; first < k; first += STRIP_ROWS) {
        ptrdiff_t rows = k - first < STRIP_ROWS ? k - first : STRIP_ROWS;
        const Strip *strip = strips();
        for (ptrdiff_t c = 0; c < m; c += strip->width) {
            while (strip->width > m - c) strip++;
            const f64 *from = right + first * b_row + c;
            ptrdiff_t step = b_row;
            /* Side by side in memory, the rows of the strip are faster to read. */
            if (n >= 16 && b_row != strip->width) {
                for (ptrdiff_t j = 0; j < rows; j++) memcpy(copy + j * strip->width, from + j * b_row, strip->width * sizeof(f64));
                from = copy;
                step = strip->width;
            }
            strip->multiply(to + c, out_row, left + first * a_column, a_row, a_column, from, step, rows, n);
        }
    }
}

/* The squared distances of n rows of a to m rows of b: out[r * m + c] for row r of a and row c of b.
 * If there are limits, one for each row of a, distances above them may be too small, but not so small
 * that they are not above the limit any more. */
void eer_matrix_distances(void *out, const void *a, i32 a_at, const void *b, i32 b_at, i32 n, i32 m, i32 k,
                          const void *limits) {
    const f64 *limit_of = EER_LENGTH(limits) ? EER_DATA(limits) : NULL;
    enum { FEATURES = 64, ROWS = 64 };
    f64 copy[FEATURES * STRIP_MAX] __attribute__((aligned(64)));
    const f64 *left = (const f64 *) EER_DATA(a) + a_at, *right = (const f64 *) EER_DATA(b) + b_at;
    memset(EER_DATA(out), 0, (size_t) n * m * sizeof(f64));
    for (ptrdiff_t r = 0; r < n; r += ROWS) {
        ptrdiff_t rows = n - r < ROWS ? n - r : ROWS;
        const Strip *strip = strips();
        for (ptrdiff_t c = 0; c < m; c += strip->width) {
            while (strip->width > m - c) strip++;
            /* The rows of a that are not yet too far away from all rows of the strip. */
            f64 *to[ROWS];
            const f64 *from[ROWS];
            f64 limit[ROWS];
            ptrdiff_t left_over = rows;
            for (ptrdiff_t i = 0; i < rows; i++) {
                to[i] = (f64 *) EER_DATA(out) + (r + i) * m + c;
                from[i] = left + (r + i) * k;
                if (limit_of) limit[i] = limit_of[r + i];
            }
            for (ptrdiff_t first = 0; first < k && left_over > 0; first += FEATURES) {
                ptrdiff_t features = k - first < FEATURES ? k - first : FEATURES;
                for (ptrdiff_t i = 0; i < strip->width; i++) {
                    const f64 *row = right + (c + i) * k + first;
                    for (ptrdiff_t j = 0; j < features; j++) copy[j * strip->width + i] = row[j];
                }
                strip->distances(to, from, copy, features, left_over);
                ptrdiff_t kept = 0;
                for (ptrdiff_t i = 0; i < left_over; i++) {
                    bool is_near = !limit_of;
                    for (i32 j = 0; j < strip->width && !is_near; j++) is_near = !(to[i][j] > limit[i]);
                    if (!is_near) continue;
                    to[kept] = to[i];
                    from[kept] = from[i] + features;
                    limit[kept++] = limit[i];
                }
                left_over = kept;
            }
        }
    }
}

/* ----- the best border of a tree ----- */

/* For all borders between the bins of a feature, how much better two leaves are than one. g and h are
 * the sums of the gradients and hessians on one side of each border, and all_g and all_h those of both
 * sides. This has to round like splitGain and leafScore of XGBoost (which is why there are floats) and
 * of TreeModel in std/ml_trees.eer. Writes whole vectors, so gains needs room up to a multiple of 8. */
#define GAIN_KERNELS(NAME, TARGET, BYTES)                                                                  \
    typedef f64 NAME##_vector __attribute__((vector_size(BYTES), aligned(8), may_alias));                  \
    typedef f32 NAME##_half __attribute__((vector_size(BYTES / 2)));                                       \
    typedef i64 NAME##_mask __attribute__((vector_size(BYTES)));                                           \
    TARGET static inline __attribute__((always_inline)) NAME##_vector NAME##_rounded(NAME##_vector v) {    \
        return __builtin_convertvector(__builtin_convertvector(v, NAME##_half), NAME##_vector);            \
    }                                                                                                      \
    TARGET static inline __attribute__((always_inline)) NAME##_vector NAME##_score(                        \
        NAME##_vector g, NAME##_vector h, f64 lambda) {                                                    \
        NAME##_vector size = h + lambda, w = NAME##_rounded(-g / size);                                    \
        return NAME##_rounded(-(2 * g * w + size * NAME##_rounded(w * w)));                                \
    }                                                                                                      \
    TARGET static f64 NAME##_gains(f64 *gains, const f64 *g, const f64 *h, i32 n, f64 all_g, f64 all_h,    \
                                   f64 lambda, f64 parent, bool is_xgboost) {                              \
        enum { WIDTH = BYTES / 8 };                                                                        \
        for (i32 i = 0; i < n; i += WIDTH) {                                                               \
            NAME##_vector near_g = *(const NAME##_vector *) (g + i), near_h = *(const NAME##_vector *) (h + i); \
            NAME##_vector far_g = all_g - near_g, far_h = all_h - near_h, gain;                            \
            if (is_xgboost) {                                                                              \
                gain = NAME##_score(near_g, near_h, lambda) + NAME##_score(far_g, far_h, lambda);          \
                gain = NAME##_rounded(NAME##_rounded(gain) - parent);                                      \
            } else {                                                                                       \
                gain = near_g * near_g / near_h + far_g * far_g / far_h - parent;                          \
                gain = (NAME##_vector) ((NAME##_mask) gain & (gain > 0));                                  \
            }                                                                                              \
            *(NAME##_vector *) (gains + i) = gain;                                                         \
        }                                                                                                  \
        for (i32 i = n; i % 8 != 0; i++) gains[i] = -__builtin_inf();                                     \
        NAME##_vector best = (NAME##_vector) {} - __builtin_inf(); /* no NaN gets in here */                \
        for (i32 i = 0; i < n; i += WIDTH) {                                                           \
            NAME##_vector gain = *(const NAME##_vector *) (gains + i);                                     \
            NAME##_mask more = gain > best;                                                                \
            best = (NAME##_vector) (((NAME##_mask) gain & more) | ((NAME##_mask) best & ~more));           \
        }                                                                                                  \
        f64 most = best[0];                                                                                \
        for (i32 i = 1; i < WIDTH; i++) if (best[i] > most) most = best[i];                                \
        return most;                                                                                       \
    }

GAIN_KERNELS(gain16, , 16)
#ifdef __x86_64__
GAIN_KERNELS(gain32, AVX2, 32)
GAIN_KERNELS(gain64, AVX512, 64)
#endif

/* Finds the first one of the best borders. Returns its number, or -1 if none gains more than `least`.
 * The numbers of border i are at position `first` + i of the arrays, and its gain ends up in gains[i]. */
i32 eer_tree_best_border(void *gains, const void *g, const void *h, i32 first, i32 n, f64 all_g, f64 all_h,
                         f64 lambda, f64 parent, bool is_xgboost, f64 least) {
    f64 *to = EER_DATA(gains);
    const f64 *from_g = (const f64 *) EER_DATA(g) + first, *from_h = (const f64 *) EER_DATA(h) + first;
    f64 (*find)(f64 *, const f64 *, const f64 *, i32, f64, f64, f64, f64, bool) = gain16_gains;
#ifdef __x86_64__
    const Strip *known = strips();
    if (known == strips_64) find = gain64_gains;
    else if (known == strips_32) find = gain32_gains;
#endif
    if (n <= 0) return -1;
    f64 most = find(to, from_g, from_h, n, all_g, all_h, lambda, parent, is_xgboost);
    if (!(most > least)) return -1;
    i32 i = 0;
    while (to[i] != most) i++;
    return i;
}

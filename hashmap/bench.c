/*
 * benchmarks for the hashmap implementation.
 *
 * each benchmark prints a line or block of its own; the intent is that
 * the literal stdout of this program is what appears in the article.
 *
 * build: make
 * run:   ./bench
 */

#include "hashmap.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

/* monotonic nanoseconds. CLOCK_MONOTONIC_RAW on darwin is backed by
 * mach_absolute_time and is not subject to NTP slew. */
static uint64_t now_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC_RAW, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

/* uint64 comparator for qsort over uint64 latency samples. */
static int cmp_u64(const void *a, const void *b) {
    uint64_t x = *(const uint64_t *)a;
    uint64_t y = *(const uint64_t *)b;
    return (x > y) - (x < y);
}

/* ---- bench 1: amortized O(1) --------------------------------------------
 *
 * insert N random-keyed entries. the table grows through ~log2(N) resizes
 * along the way. divide total wall time by N and you should see a value
 * that stays roughly constant as N grows — that is what "amortized O(1)"
 * means in practice.
 */
static void bench_amortized(void) {
    printf("--- bench 1: amortized ---\n");
    printf("%10s %14s %12s\n", "N", "total_ns", "ns_per_op");

    size_t sizes[] = {100000, 500000, 1000000, 5000000};
    for (size_t si = 0; si < sizeof(sizes) / sizeof(sizes[0]); si++) {
        size_t N = sizes[si];
        HashMap *m = hm_new(16);

        char key[32];
        uint64_t t0 = now_ns();
        for (size_t i = 0; i < N; i++) {
            snprintf(key, sizeof(key), "k_%zu", i);
            hm_put(m, key, (int64_t)i);
        }
        uint64_t t1 = now_ns();

        uint64_t total = t1 - t0;
        double per_op = (double)total / (double)N;
        printf("%10zu %14llu %12.2f\n",
               N, (unsigned long long)total, per_op);

        hm_free(m);
    }
    printf("\n");
}

/* ---- bench 2: the resize spike ------------------------------------------
 *
 * measure per-insert latency for N inserts. most are a few hundred
 * nanoseconds. the ones that trigger a rehash are 100-1000x slower.
 * amortized analysis averages these together and reports "O(1)."
 * a p99 or max tail tells a different story.
 */
static void bench_resize_spike(void) {
    printf("--- bench 2: resize spike ---\n");

    size_t N = 1000000;
    uint64_t *latencies = malloc(N * sizeof(uint64_t));
    HashMap *m = hm_new(16);

    char key[32];
    uint64_t max_lat = 0;
    size_t max_idx = 0;
    size_t buckets_at_max = 0;
    size_t entries_at_max = 0;

    for (size_t i = 0; i < N; i++) {
        snprintf(key, sizeof(key), "k_%zu", i);
        size_t buckets_before = hm_buckets(m);
        uint64_t t0 = now_ns();
        hm_put(m, key, (int64_t)i);
        uint64_t t1 = now_ns();
        uint64_t dt = t1 - t0;
        latencies[i] = dt;
        if (dt > max_lat) {
            max_lat = dt;
            max_idx = i;
            buckets_at_max = buckets_before;
            entries_at_max = hm_size(m) - 1; /* entries before this insert */
        }
    }

    /* sort for percentiles. */
    qsort(latencies, N, sizeof(uint64_t), cmp_u64);
    uint64_t p50 = latencies[N / 2];
    uint64_t p99 = latencies[(size_t)(N * 0.99)];
    uint64_t p999 = latencies[(size_t)(N * 0.999)];
    uint64_t p9999 = latencies[(size_t)(N * 0.9999)];

    printf("N = %zu inserts, final buckets = %zu\n", N, hm_buckets(m));
    printf("p50    (median)           = %llu ns\n", (unsigned long long)p50);
    printf("p99                        = %llu ns\n", (unsigned long long)p99);
    printf("p99.9                      = %llu ns\n", (unsigned long long)p999);
    printf("p99.99                     = %llu ns\n", (unsigned long long)p9999);
    printf("max                        = %llu ns  (insert #%zu, growing from %zu -> %zu buckets with %zu entries)\n",
           (unsigned long long)max_lat,
           max_idx,
           buckets_at_max,
           buckets_at_max * 2,
           entries_at_max);
    printf("max / p50                  = %.1fx\n",
           (double)max_lat / (double)p50);

    free(latencies);
    hm_free(m);
    printf("\n");
}

/* ---- bench 3: adversarial worst case ------------------------------------
 *
 * generate keys that all hash to bucket 0 given a fixed table size.
 * insert them with resize disabled, then measure lookup time as the
 * chain grows. lookup degrades to O(n) — a linear scan of a linked list
 * inside a single bucket. this is the shape of a hash-DoS attack.
 */
static void bench_adversarial(void) {
    printf("--- bench 3: adversarial (all keys collide) ---\n");
    const size_t nbuckets = 1024;
    const size_t target_bucket = 0;

    /* find enough colliding keys. FNV-1a is deterministic, so we can
     * brute-force until we have as many as we need. */
    size_t max_keys = 10000;
    char **keys = malloc(max_keys * sizeof(char *));
    size_t found = 0;
    size_t tried = 0;
    while (found < max_keys) {
        char buf[32];
        snprintf(buf, sizeof(buf), "adv_%zu", tried++);
        if ((fnv1a(buf) & (nbuckets - 1)) == target_bucket) {
            keys[found++] = strdup(buf);
        }
    }
    printf("generated %zu colliding keys (tried %zu candidates, all hash to bucket %zu mod %zu)\n",
           found, tried, target_bucket, nbuckets);

    /* insert them into a pinned-size table, then measure lookup time
     * as a function of chain length. */
    printf("%10s %18s %16s\n", "chain_len", "lookup_ns_avg", "lookup_ns_total");
    size_t chain_sizes[] = {10, 100, 500, 1000, 5000, 10000};
    for (size_t ci = 0; ci < sizeof(chain_sizes) / sizeof(chain_sizes[0]); ci++) {
        size_t n = chain_sizes[ci];
        HashMap *m = hm_new(nbuckets);
        m->resize_enabled = 0;
        for (size_t i = 0; i < n; i++) {
            hm_put(m, keys[i], (int64_t)i);
        }

        /* lookup the last-inserted key, which lives at the tail of the
         * bucket's chain (hm_put prepends, so the newest is at head,
         * and the oldest is at the tail — to reach worst case, lookup
         * the oldest one). */
        const char *worst_key = keys[0];

        const size_t REPS = 1000;
        uint64_t t0 = now_ns();
        volatile int64_t sink = 0;
        for (size_t r = 0; r < REPS; r++) {
            int64_t out;
            hm_get(m, worst_key, &out);
            sink += out;
        }
        uint64_t t1 = now_ns();
        (void)sink;

        double avg = (double)(t1 - t0) / (double)REPS;
        printf("%10zu %18.2f %16llu\n",
               n, avg, (unsigned long long)(t1 - t0));
        hm_free(m);
    }

    for (size_t i = 0; i < found; i++) free(keys[i]);
    free(keys);
    printf("\n");
}

/* ---- bench 4: hashmap vs direct array lookup ----------------------------
 *
 * even in the "good" average-case regime, a hashmap lookup costs several
 * times more than an array index because the latter is a single address
 * arithmetic + load, and the former is a hash + modulo + bucket load +
 * string compare. this bench measures that gap for int keys bounded to
 * the array size.
 */
static void bench_array_vs_hashmap(void) {
    printf("--- bench 4: array[] vs hashmap ---\n");
    const size_t N = 1000000;
    const size_t REPS = 10;

    /* populate an array and a hashmap with the same int->int pairs. */
    int64_t *arr = malloc(N * sizeof(int64_t));
    for (size_t i = 0; i < N; i++) arr[i] = (int64_t)(i * 3 + 7);

    HashMap *m = hm_new(1 << 21); /* 2M buckets — keeps load factor low */
    char key[32];
    for (size_t i = 0; i < N; i++) {
        snprintf(key, sizeof(key), "k_%zu", i);
        hm_put(m, key, (int64_t)(i * 3 + 7));
    }

    /* array lookups: sequential index access — prefetcher-friendly. */
    volatile int64_t sink = 0;
    uint64_t t0 = now_ns();
    for (size_t r = 0; r < REPS; r++) {
        for (size_t i = 0; i < N; i++) sink += arr[i];
    }
    uint64_t t1 = now_ns();
    uint64_t arr_total = t1 - t0;

    /* hashmap lookups: the same N keys, same order, but each one goes
     * through hash + modulo + bucket load + strcmp. */
    t0 = now_ns();
    for (size_t r = 0; r < REPS; r++) {
        for (size_t i = 0; i < N; i++) {
            snprintf(key, sizeof(key), "k_%zu", i);
            int64_t out;
            hm_get(m, key, &out);
            sink += out;
        }
    }
    t1 = now_ns();
    uint64_t hm_total = t1 - t0;
    (void)sink;

    double arr_per = (double)arr_total / (double)(N * REPS);
    double hm_per = (double)hm_total / (double)(N * REPS);
    printf("%-28s %14s %12s\n", "op", "total_ns", "ns_per_op");
    printf("%-28s %14llu %12.2f\n", "array index",
           (unsigned long long)arr_total, arr_per);
    printf("%-28s %14llu %12.2f\n", "hashmap get (string key)",
           (unsigned long long)hm_total, hm_per);
    printf("ratio                        = %.1fx\n", hm_per / arr_per);

    free(arr);
    hm_free(m);
    printf("\n");
}

int main(void) {
    printf("hashmap benchmarks (darwin / arm64 / Apple M3 Pro)\n\n");
    bench_amortized();
    bench_resize_spike();
    bench_adversarial();
    bench_array_vs_hashmap();
    return 0;
}

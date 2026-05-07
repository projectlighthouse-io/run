#ifndef HASHMAP_H
#define HASHMAP_H

#include <stddef.h>
#include <stdint.h>

/*
 * a minimal string-keyed hashmap with separate chaining.
 *
 * collisions are resolved by linking entries into a singly-linked list
 * rooted at each bucket. on growth past the load-factor threshold, the
 * table doubles and every entry is re-inserted into the new buckets.
 *
 * this is the textbook implementation — not what a production runtime
 * ships. go's runtime uses cache-line-sized bucket blocks and randomized
 * hash seeds. java's HashMap upgrades long chains into red-black trees.
 * the intent here is to make every step of the tradeoff visible.
 */

typedef struct Entry {
    char *key;
    int64_t value;
    struct Entry *next;
} Entry;

typedef struct HashMap {
    Entry **buckets;
    size_t nbuckets;
    size_t nentries;
    int resize_enabled; /* set to 0 to pin size (used in adversarial bench) */
} HashMap;

/* initial_buckets must be a power of two. */
HashMap *hm_new(size_t initial_buckets);
void hm_free(HashMap *m);

/* returns 0 on success, -1 on allocation failure. */
int hm_put(HashMap *m, const char *key, int64_t value);

/* returns 1 on hit, 0 on miss. */
int hm_get(const HashMap *m, const char *key, int64_t *out);

size_t hm_size(const HashMap *m);
size_t hm_buckets(const HashMap *m);
size_t hm_bucket_chain_len(const HashMap *m, size_t bucket_idx);

/* 64-bit FNV-1a. deterministic, no randomization — which is exactly the
 * property the adversarial benchmark exploits. a production hash table
 * randomizes the seed per-process to prevent this. */
uint64_t fnv1a(const char *s);

#endif

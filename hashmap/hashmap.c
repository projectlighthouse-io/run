#include "hashmap.h"

#include <stdlib.h>
#include <string.h>

/* grow when nentries / nbuckets exceeds this ratio. 0.75 matches Java's
 * default. Go uses 6.5 entries per bucket (denser). Rust's hashbrown
 * uses ~0.875. the exact choice is a speed/memory tradeoff. */
static const double LOAD_FACTOR_MAX = 0.75;

uint64_t fnv1a(const char *s) {
    uint64_t h = 0xcbf29ce484222325ULL;
    while (*s) {
        h ^= (unsigned char)*s++;
        h *= 0x100000001b3ULL;
    }
    return h;
}

HashMap *hm_new(size_t initial_buckets) {
    HashMap *m = calloc(1, sizeof(HashMap));
    if (!m) return NULL;
    m->buckets = calloc(initial_buckets, sizeof(Entry *));
    if (!m->buckets) {
        free(m);
        return NULL;
    }
    m->nbuckets = initial_buckets;
    m->nentries = 0;
    m->resize_enabled = 1;
    return m;
}

void hm_free(HashMap *m) {
    if (!m) return;
    for (size_t i = 0; i < m->nbuckets; i++) {
        Entry *e = m->buckets[i];
        while (e) {
            Entry *next = e->next;
            free(e->key);
            free(e);
            e = next;
        }
    }
    free(m->buckets);
    free(m);
}

static int hm_resize(HashMap *m, size_t new_nbuckets) {
    Entry **new_buckets = calloc(new_nbuckets, sizeof(Entry *));
    if (!new_buckets) return -1;

    for (size_t i = 0; i < m->nbuckets; i++) {
        Entry *e = m->buckets[i];
        while (e) {
            Entry *next = e->next;
            uint64_t h = fnv1a(e->key);
            size_t idx = h & (new_nbuckets - 1);
            e->next = new_buckets[idx];
            new_buckets[idx] = e;
            e = next;
        }
    }
    free(m->buckets);
    m->buckets = new_buckets;
    m->nbuckets = new_nbuckets;
    return 0;
}

int hm_put(HashMap *m, const char *key, int64_t value) {
    uint64_t h = fnv1a(key);
    size_t idx = h & (m->nbuckets - 1);

    /* update if key exists */
    for (Entry *e = m->buckets[idx]; e; e = e->next) {
        if (strcmp(e->key, key) == 0) {
            e->value = value;
            return 0;
        }
    }

    Entry *e = malloc(sizeof(Entry));
    if (!e) return -1;
    e->key = strdup(key);
    if (!e->key) {
        free(e);
        return -1;
    }
    e->value = value;
    e->next = m->buckets[idx];
    m->buckets[idx] = e;
    m->nentries++;

    if (m->resize_enabled &&
        (double)m->nentries / (double)m->nbuckets > LOAD_FACTOR_MAX) {
        if (hm_resize(m, m->nbuckets * 2) != 0) return -1;
    }

    return 0;
}

int hm_get(const HashMap *m, const char *key, int64_t *out) {
    uint64_t h = fnv1a(key);
    size_t idx = h & (m->nbuckets - 1);
    for (Entry *e = m->buckets[idx]; e; e = e->next) {
        if (strcmp(e->key, key) == 0) {
            if (out) *out = e->value;
            return 1;
        }
    }
    return 0;
}

size_t hm_size(const HashMap *m) { return m->nentries; }
size_t hm_buckets(const HashMap *m) { return m->nbuckets; }

size_t hm_bucket_chain_len(const HashMap *m, size_t bucket_idx) {
    size_t n = 0;
    for (Entry *e = m->buckets[bucket_idx]; e; e = e->next) n++;
    return n;
}

#include <stdio.h>
#include <stdlib.h>

typedef struct { int start; int end; } Interval;

int cmp_iv(const void* a, const void* b) {
    int x = ((Interval*)a)->start, y = ((Interval*)b)->start;
    return (x > y) - (x < y);
}

/* a fixed-capacity binary min-heap of end times */
typedef struct { int* data; int size; } MinHeap;

static void heap_push(MinHeap* h, int v) {
    int i = h->size++;
    h->data[i] = v;
    while (i > 0) {
        int parent = (i - 1) / 2;
        if (h->data[parent] <= h->data[i]) break;
        int tmp = h->data[parent]; h->data[parent] = h->data[i]; h->data[i] = tmp;
        i = parent;
    }
}

static void heap_pop(MinHeap* h) {
    h->data[0] = h->data[--h->size];
    int i = 0;
    while (1) {
        int l = 2*i + 1, r = 2*i + 2, smallest = i;
        if (l < h->size && h->data[l] < h->data[smallest]) smallest = l;
        if (r < h->size && h->data[r] < h->data[smallest]) smallest = r;
        if (smallest == i) break;
        int tmp = h->data[smallest]; h->data[smallest] = h->data[i]; h->data[i] = tmp;
        i = smallest;
    }
}

int min_meeting_rooms_heap(Interval intervals[], int n) {
    if (n == 0) return 0;
    qsort(intervals, n, sizeof(Interval), cmp_iv);

    MinHeap h = { malloc(n * sizeof(int)), 0 };
    int max_rooms = 0;

    for (int i = 0; i < n; i++) {
        while (h.size > 0 && h.data[0] <= intervals[i].start) {
            heap_pop(&h);
        }
        heap_push(&h, intervals[i].end);
        if (h.size > max_rooms) max_rooms = h.size;
    }

    free(h.data);
    return max_rooms;
}

int main(void) {
    Interval t1[] = {{1,100},{2,3},{50,60},{200,300}};
    Interval t2[] = {{1,2},{3,4},{5,6}};
    Interval t3[] = {{0,30},{5,10},{15,20}};
    printf("%d %d %d\n",
        min_meeting_rooms_heap(t1, 4),
        min_meeting_rooms_heap(t2, 3),
        min_meeting_rooms_heap(t3, 3));
    return 0;
}

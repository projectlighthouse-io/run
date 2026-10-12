#include <stdio.h>
#include <stdlib.h>

struct ListNode {
    int val;
    struct ListNode* next;
};

struct ListNode* reverse_alternate_k(struct ListNode* head, int k) {
    if (head == NULL) return NULL;

    /* only reverse if a full group of k nodes remains; otherwise leave as-is */
    struct ListNode* check = head;
    int count = 0;
    while (check != NULL && count < k) {
        check = check->next;
        count++;
    }
    if (count < k) {
        return head;
    }

    struct ListNode* prev = NULL;
    struct ListNode* current = head;
    for (int i = 0; i < k; i++) {
        struct ListNode* next = current->next;
        current->next = prev;
        prev = current;
        current = next;
    }

    /* head is now tail of the reversed group — connect to the skipped region */
    head->next = current;

    /* skip k nodes */
    count = 0;
    while (current != NULL && count < k - 1) {
        current = current->next;
        count++;
    }

    /* recurse for the rest */
    if (current != NULL) {
        current->next = reverse_alternate_k(current->next, k);
    }

    return prev;
}

struct ListNode* node(int v) {
    struct ListNode* n = malloc(sizeof(struct ListNode));
    n->val = v; n->next = NULL; return n;
}
struct ListNode* build(int* a, int n) {
    struct ListNode d = {0, NULL}; struct ListNode* c = &d;
    for (int i = 0; i < n; i++) { c->next = node(a[i]); c = c->next; }
    return d.next;
}
void show(struct ListNode* h) {
    while (h) { printf("%d ", h->val); h = h->next; } printf("\n");
}

int main() {
    int a[] = {1,2,3,4,5,6,7,8};
    int b[] = {1,2,3,4,5,6,7,8,9,10};
    int c[] = {1};
    show(reverse_alternate_k(build(a, 8), 2));
    show(reverse_alternate_k(build(b, 10), 2));
    show(reverse_alternate_k(build(a, 8), 3));
    show(reverse_alternate_k(build(c, 1), 2));
    show(reverse_alternate_k(NULL, 2));
    return 0;
}

/*
 * Lab 14-01 — Partial failure batch
 *
 * WHY: One bad item must not erase successes — settle per-item outcomes.
 *
 * WORKED EXAMPLE: process_batch records ok/err per index.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef enum { ITEM_OK, ITEM_ERR } ItemStatus;

typedef struct {
    ItemStatus status;
    int value; /* doubled on ok; 0 on err */
} ItemResult;

/* items[i] fails if negative. */
size_t process_batch(const int *items, size_t n, ItemResult *out) {
    size_t failures = 0;
    for (size_t i = 0; i < n; i++) {
        if (items[i] < 0) {
            out[i].status = ITEM_ERR;
            out[i].value = 0;
            failures++;
        } else {
            out[i].status = ITEM_OK;
            out[i].value = items[i] * 2;
        }
    }
    return failures;
}

int main(void) {
    int items[] = {1, -2, 3, -4, 5};
    ItemResult out[5];
    size_t fails = process_batch(items, 5, out);
    assert(fails == 2);
    assert(out[0].status == ITEM_OK && out[0].value == 2);
    assert(out[1].status == ITEM_ERR);
    assert(out[2].value == 6);
    assert(out[4].value == 10);

    puts("14-01 OK");
    return 0;
}

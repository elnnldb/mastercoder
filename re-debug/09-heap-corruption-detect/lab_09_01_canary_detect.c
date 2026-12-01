/*
 * Lab 09-01 — Heap canary detect
 *
 * WHY: Detect overflow by checking canaries around a buffer (your code).
 *
 * WORKED EXAMPLE: Flag corrupted canary.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define CANARY 0xA5A5A5A5u

typedef struct {
    uint32_t pre;
    unsigned char data[8];
    uint32_t post;
} blk_t;

void blk_init(blk_t *b) {
    b->pre = CANARY;
    b->post = CANARY;
    memset(b->data, 0, sizeof b->data);
}

int blk_ok(const blk_t *b) {
    return b->pre == CANARY && b->post == CANARY;
}

int main(void) {
    blk_t b;
    blk_init(&b);
    assert(blk_ok(&b));
    b.data[0] = 1;
    assert(blk_ok(&b));
    b.post = 0;
    assert(!blk_ok(&b));
    puts("09-01 OK");
    return 0;
}

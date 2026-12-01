/*
 * Lab 13-01 — Defensive mental model of a stack canary slot
 *
 * WHY: Understand where protectors sit relative to locals — not how to bypass.
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint64_t local;
    uint64_t canary;
    uint64_t saved_fp;
    uint64_t saved_lr;
} frame_model_t;

#define CANARY_MAGIC 0xA5A5A5A5A5A5A5A5ULL

void frame_init(frame_model_t *f, uint64_t local) {
    f->local = local;
    f->canary = CANARY_MAGIC;
    f->saved_fp = 0;
    f->saved_lr = 0;
}

int frame_check(const frame_model_t *f) {
    return f && f->canary == CANARY_MAGIC ? 0 : -1;
}

int main(void) {
    frame_model_t f;
    frame_init(&f, 7);
    assert(frame_check(&f) == 0);
    f.canary ^= 1; /* simulate corruption detected by epilogue */
    assert(frame_check(&f) != 0);
    puts("13-01 OK");
    return 0;
}

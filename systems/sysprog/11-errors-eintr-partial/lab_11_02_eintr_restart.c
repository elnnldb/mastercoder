/*
 * Lab 11-02 — EINTR restart wrapper
 *
 * WHY: Without SA_RESTART, blocking calls return EINTR when signals arrive.
 * Libraries should loop or document interruption. This lab simulates EINTR by
 * wrapping a function pointer that fails once with EINTR then succeeds.
 *
 * WORKED EXAMPLE: retry_on_eintr calls op until success or non-EINTR error.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <stdio.h>

typedef int (*io_op_fn)(void *ctx);

typedef struct {
    int fails_left;
    int result;
} flaky_t;

static int flaky_op(void *ctx) {
    flaky_t *f = ctx;
    if (f->fails_left > 0) {
        f->fails_left--;
        errno = EINTR;
        return -1;
    }
    errno = 0;
    return f->result;
}

int retry_on_eintr(io_op_fn op, void *ctx, int max_retries) {
    for (int i = 0; i <= max_retries; i++) {
        int r = op(ctx);
        if (r >= 0) return r;
        if (errno != EINTR) return -1;
    }
    errno = EINTR;
    return -1;
}

int main(void) {
    flaky_t f = {.fails_left = 3, .result = 7};
    assert(retry_on_eintr(flaky_op, &f, 5) == 7);
    flaky_t f2 = {.fails_left = 10, .result = 1};
    assert(retry_on_eintr(flaky_op, &f2, 2) == -1);
    puts("11-02 OK");
    return 0;
}

/*
 * Lab 14-01 — Partial frame assemble
 *
 * WHY: TCP delivers byte streams — buffer until a full frame exists.
 *
 * WORKED EXAMPLE: append chunks until 4+len bytes available.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint8_t buf[64];
    size_t len;
} accum_t;

static void accum_reset(accum_t *a) { a->len = 0; }

static int accum_append(accum_t *a, const uint8_t *p, size_t n) {
    if (a->len + n > sizeof a->buf) return -1;
    memcpy(a->buf + a->len, p, n);
    a->len += n;
    return 0;
}

static int frame_ready(const accum_t *a) {
    if (a->len < 4) return 0;
    uint32_t need = ((uint32_t)a->buf[0] << 24) | ((uint32_t)a->buf[1] << 16) |
                    ((uint32_t)a->buf[2] << 8) | a->buf[3];
    return a->len >= 4 + need;
}

int main(void) {
    accum_t a;
    accum_reset(&a);
    uint8_t c1[] = {0, 0, 0, 2};
    uint8_t c2[] = {'x'};
    uint8_t c3[] = {'y'};
    assert(accum_append(&a, c1, 4) == 0);
    assert(!frame_ready(&a));
    assert(accum_append(&a, c2, 1) == 0);
    assert(!frame_ready(&a));
    assert(accum_append(&a, c3, 1) == 0);
    assert(frame_ready(&a));
    puts("14-01 OK");
    return 0;
}

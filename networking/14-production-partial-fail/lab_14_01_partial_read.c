/*
 * Lab 14-01 — Partial read reassembly
 *
 * WHY: Production sockets deliver partial reads — assemble to a length.
 *
 * WORKED EXAMPLE: Append chunks until complete.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    unsigned char buf[64];
    size_t have;
    size_t need;
} asm_t;

void asm_init(asm_t *a, size_t need) {
    a->have = 0;
    a->need = need;
}

int asm_feed(asm_t *a, const unsigned char *p, size_t n) {
    if (a->have + n > sizeof a->buf) return -1;
    memcpy(a->buf + a->have, p, n);
    a->have += n;
    if (a->have < a->need) return 0; /* need more */
    if (a->have > a->need) return -1;
    return 1; /* complete */
}

int main(void) {
    asm_t a;
    asm_init(&a, 5);
    assert(asm_feed(&a, (const unsigned char *)"ab", 2) == 0);
    assert(asm_feed(&a, (const unsigned char *)"cde", 3) == 1);
    assert(memcmp(a.buf, "abcde", 5) == 0);
    puts("14-01 OK");
    return 0;
}

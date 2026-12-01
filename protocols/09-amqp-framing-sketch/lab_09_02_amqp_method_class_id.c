/*
 * Lab 09-02 — AMQP method class/id
 *
 * WHY: Method payload starts with class-id(2) + method-id(2).
 *
 * WORKED EXAMPLE: Connection.Start = class 10 method 10.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

static int parse_method_ids(const uint8_t *p, size_t n, uint16_t *cls, uint16_t *meth) {
    if (n < 4) return -1;
    *cls = (uint16_t)((p[0] << 8) | p[1]);
    *meth = (uint16_t)((p[2] << 8) | p[3]);
    return 0;
}

int main(void) {
    uint8_t pl[] = {0, 10, 0, 10};
    uint16_t c = 0, m = 0;
    assert(parse_method_ids(pl, 4, &c, &m) == 0);
    assert(c == 10 && m == 10);
    assert(parse_method_ids(pl, 3, &c, &m) < 0);
    puts("09-02 OK");
    return 0;
}

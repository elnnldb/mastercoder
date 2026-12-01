/*
 * Lab 02-02 — HTTP/2 SETTINGS payload sketch
 *
 * WHY: SETTINGS is type=0x04; payload is (id:16, value:32) pairs.
 *
 * WORKED EXAMPLE: one setting MAX_CONCURRENT_STREAMS=100.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

enum { H2_SETTINGS = 0x04, SET_MAX_CONCURRENT = 0x3 };

static int parse_setting(const uint8_t *p, size_t n, uint16_t *id, uint32_t *val) {
    if (n < 6) return -1;
    *id = (uint16_t)((p[0] << 8) | p[1]);
    *val = ((uint32_t)p[2] << 24) | ((uint32_t)p[3] << 16) |
           ((uint32_t)p[4] << 8) | p[5];
    return 0;
}

int main(void) {
    uint8_t pl[6] = {0, SET_MAX_CONCURRENT, 0, 0, 0, 100};
    uint16_t id = 0;
    uint32_t val = 0;
    assert(parse_setting(pl, 6, &id, &val) == 0);
    assert(id == SET_MAX_CONCURRENT && val == 100);
    assert(H2_SETTINGS == 0x04);
    assert(parse_setting(pl, 5, &id, &val) < 0);
    puts("02-02 OK");
    return 0;
}

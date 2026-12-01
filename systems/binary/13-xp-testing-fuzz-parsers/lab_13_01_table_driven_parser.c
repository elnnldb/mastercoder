/*
 * Lab 13-01 — Table-driven parser tests
 *
 * WHY: Parser XP starts with tables of (input → expect).
 *
 * WORKED EXAMPLE: TLV length validator cases.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

int tlv_ok(const uint8_t *p, size_t n) {
    size_t i = 0;
    while (i + 2 <= n) {
        uint8_t l = p[i + 1];
        if (i + 2 + l > n) return 0;
        i += 2u + l;
    }
    return i == n;
}

int main(void) {
    static const struct { uint8_t b[8]; size_t n; int ok; } cases[] = {
        {{0x01, 0x01, 0xAA}, 3, 1},
        {{0x01, 0x02, 0xAA}, 3, 0},
        {{0}, 0, 1},
    };
    for (unsigned i = 0; i < sizeof cases / sizeof cases[0]; i++)
        assert(tlv_ok(cases[i].b, cases[i].n) == cases[i].ok);
    puts("13-01 OK");
    return 0;
}

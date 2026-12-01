/*
 * Lab 02-01 — Struct padding offsets
 *
 * WHY: ABI padding surprises sizeof and on-wire layouts.
 *
 * WORKED EXAMPLE: measure offsets of a classic padded struct.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    uint8_t a;
    uint32_t b;
    uint8_t c;
} padded_t;

typedef struct {
    uint8_t a;
    uint8_t c;
    uint32_t b;
} packedish_t;

int main(void) {
    assert(offsetof(padded_t, b) == 4);
    assert(sizeof(padded_t) >= 12);
    assert(offsetof(packedish_t, b) == 4);
    assert(sizeof(packedish_t) == 8);
    puts("02-01 OK");
    return 0;
}

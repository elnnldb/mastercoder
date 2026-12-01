/*
 * Lab 00-01 — Types, sizeof, promotions
 *
 * WHY: Production bugs often come from silent promotions and wrong size assumptions — not from "hard" algorithms.
 *
 * WORKED EXAMPLE: sizeof(char)==1; u8+u8 promotes; int32_t add with checked range.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <limits.h>
#include <stdint.h>
#include <stdio.h>

/* Return byte size of a type via a typed expression — never hardcode. */
size_t size_of_u32(void) {
    /* sizeof yields size_t; for uint32_t it must be 4 on every conforming host we care about. */
    return sizeof(uint32_t);
}

/* Add two uint8_t values as wider arithmetic, return uint16_t sum. */
uint16_t add_u8(uint8_t a, uint8_t b) {
    /* WHY: a + b promotes both operands to int before add — then we narrow intentionally. */
    return (uint16_t)((unsigned)a + (unsigned)b);
}

/* Saturating add for int32_t — avoid signed overflow UB. */
int32_t sat_add_i32(int32_t a, int32_t b) {
    /* Signed overflow is UB. Check before adding. */
    if (b > 0 && a > INT32_MAX - b) {
        return INT32_MAX;
    }
    if (b < 0 && a < INT32_MIN - b) {
        return INT32_MIN;
    }
    return a + b;
}

int is_char_byte(void) {
    /* C standard: sizeof(char) == 1 by definition (a "byte" may be >8 bits on exotic platforms). */
    return sizeof(char) == 1;
}

int main(void) {
    assert(size_of_u32() == 4);
    assert(add_u8(200, 100) == 300);
    assert(sat_add_i32(INT32_MAX, 1) == INT32_MAX);
    assert(sat_add_i32(INT32_MIN, -1) == INT32_MIN);
    assert(sat_add_i32(10, 20) == 30);
    assert(is_char_byte());
    puts("00-01 OK");
    return 0;
}

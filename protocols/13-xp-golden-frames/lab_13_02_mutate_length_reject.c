/*
 * Lab 13-02 — Mutate length → reject
 *
 * WHY: Fuzz mindset — corrupt length field must fail closed.
 *
 * WORKED EXAMPLE: length-prefix frame; bump length → decode fails.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static int decode(const uint8_t *b, size_t n) {
    if (n < 4) return -1;
    uint32_t len = ((uint32_t)b[0] << 24) | ((uint32_t)b[1] << 16) |
                   ((uint32_t)b[2] << 8) | b[3];
    if (len > 32) return -1;
    if (n < 4 + len) return -1;
    return (int)len;
}

int main(void) {
    uint8_t frame[8] = {0, 0, 0, 4, 'a', 'b', 'c', 'd'};
    assert(decode(frame, 8) == 4);
    frame[3] = 20; /* mutate length beyond buffer */
    assert(decode(frame, 8) < 0);
    puts("13-02 OK");
    return 0;
}

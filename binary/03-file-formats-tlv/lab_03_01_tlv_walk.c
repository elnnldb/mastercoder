/*
 * Lab 03-01 — TLV walk
 *
 * WHY: TLV is the universal container — bounds first.
 *
 * WORKED EXAMPLE: sum values of type 0x01.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

int tlv_sum_type(const uint8_t *p, size_t n, uint8_t want, uint32_t *sum) {
    size_t i = 0;
    *sum = 0;
    while (i + 2 <= n) {
        uint8_t t = p[i], l = p[i + 1];
        if (i + 2 + l > n) return -1;
        if (t == want) {
            for (uint8_t k = 0; k < l; k++) *sum += p[i + 2 + k];
        }
        i += 2u + l;
    }
    return i == n ? 0 : -1;
}

int main(void) {
    uint8_t buf[] = {0x01, 0x02, 0x03, 0x04, 0x02, 0x01, 0xFF, 0x01, 0x01, 0x05};
    uint32_t sum = 0;
    assert(tlv_sum_type(buf, sizeof buf, 0x01, &sum) == 0);
    assert(sum == 0x03 + 0x04 + 0x05);
    puts("03-01 OK");
    return 0;
}

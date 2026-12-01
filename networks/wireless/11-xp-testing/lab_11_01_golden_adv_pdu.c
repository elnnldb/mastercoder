/*
 * Lab 11-01 — Golden advertising PDU
 *
 * WHY: Freeze hex vectors for GAP parsers.
 *
 * WORKED EXAMPLE: encode AD flags; match golden.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

size_t encode_flags_ad(uint8_t flags, uint8_t *out, size_t max) {
    if (max < 3) return 0;
    out[0] = 0x02; out[1] = 0x01; out[2] = flags;
    return 3;
}

int main(void) {
    sim_reset_all();
    uint8_t out[8];
    size_t n = encode_flags_ad(0x06, out, sizeof out);
    static const uint8_t golden[] = {0x02, 0x01, 0x06};
    assert(n == 3 && memcmp(out, golden, 3) == 0);
    sim_ble_load_adv(out, n);
    assert(sim_ble_adv_len() == 3);
    puts("11-01 OK");
    return 0;
}

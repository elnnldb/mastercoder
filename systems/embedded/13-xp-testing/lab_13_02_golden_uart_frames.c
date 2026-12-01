/*
 * Lab 13-02 — Golden UART frames
 *
 * WHY: Protocol bugs show up as wrong bytes; freeze golden vectors in tests.
 *
 * WORKED EXAMPLE: encode a tiny frame; compare to golden hex.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

size_t frame_encode(uint8_t cmd, const uint8_t *payload, size_t n, uint8_t *out, size_t max) {
    /* SOF | CMD | LEN | PAYLOAD | XOR checksum */
    if (max < n + 4) {
        return 0;
    }
    out[0] = 0xAA;
    out[1] = cmd;
    out[2] = (uint8_t)n;
    memcpy(out + 3, payload, n);
    uint8_t x = 0;
    for (size_t i = 0; i < n + 3; i++) {
        x ^= out[i];
    }
    out[n + 3] = x;
    return n + 4;
}

int main(void) {
    sim_reset_all();
    uint8_t payload[] = {0x01, 0x02};
    uint8_t out[16];
    size_t n = frame_encode(0x10, payload, 2, out, sizeof(out));
    assert(n == 6);
    static const uint8_t golden[] = {0xAA, 0x10, 0x02, 0x01, 0x02, 0xBB};
    /* checksum: AA^10^02^01^02 = 0xBB */
    assert(memcmp(out, golden, 6) == 0);
    assert(sim_uart_write(out, n) == n);
    uint8_t tx[16];
    assert(sim_uart_capture_tx(tx, sizeof(tx)) == n);
    assert(memcmp(tx, golden, 6) == 0);
    puts("13-02 OK");
    return 0;
}

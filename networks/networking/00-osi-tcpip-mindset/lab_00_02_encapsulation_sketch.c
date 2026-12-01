/*
 * Lab 00-02 — Encapsulation sketch
 *
 * WHY: Each layer wraps the upper PDU — lengths must nest.
 *
 * WORKED EXAMPLE: Compute total frame size from payload + headers.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stddef.h>
#include <stdio.h>

size_t frame_size(size_t payload, size_t eth, size_t ip, size_t l4) {
    return eth + ip + l4 + payload;
}

int main(void) {
    /* 14 eth + 20 ipv4 + 8 udp + 12 dns-ish */
    assert(frame_size(12, 14, 20, 8) == 54);
    assert(frame_size(0, 14, 40, 20) == 74); /* IPv6 + TCP */
    puts("00-02 OK");
    return 0;
}

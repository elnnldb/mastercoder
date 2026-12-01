/*
 * Lab 13-02 — Length mutation reject
 *
 * WHY: Defensive parsers reject truncated/overstated lengths.
 *
 * WORKED EXAMPLE: Flip length field and expect failure.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

int ipv4_ok(const uint8_t *p, size_t n) {
    if (n < 20) return 0;
    uint8_t ihl = p[0] & 0x0F;
    if ((p[0] >> 4) != 4 || ihl < 5) return 0;
    uint16_t total = (uint16_t)((p[2] << 8) | p[3]);
    if (total < (uint16_t)(ihl * 4) || total > n) return 0;
    return 1;
}

int main(void) {
    uint8_t pkt[20];
    memset(pkt, 0, sizeof pkt);
    pkt[0] = 0x45;
    pkt[2] = 0; pkt[3] = 20;
    assert(ipv4_ok(pkt, 20));
    pkt[3] = 40; /* claims 40 but buffer 20 */
    assert(!ipv4_ok(pkt, 20));
    puts("13-02 OK");
    return 0;
}

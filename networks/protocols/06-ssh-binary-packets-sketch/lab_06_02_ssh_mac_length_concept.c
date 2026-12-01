/*
 * Lab 06-02 — SSH MAC length accounting (concept)
 *
 * WHY: On the wire: packet || MAC. Readers must reserve mac_len bytes —
 * this lab only sizes buffers, it does NOT verify or forge MACs.
 *
 * WORKED EXAMPLE: packet_length=16, mac_len=16 → total read = 4+16+16.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

static size_t total_on_wire(uint32_t packet_length, size_t mac_len) {
    /* 4-byte length field + packet_length bytes + MAC */
    return 4u + (size_t)packet_length + mac_len;
}

static int mac_fits(size_t buf_n, uint32_t packet_length, size_t mac_len) {
    size_t need = total_on_wire(packet_length, mac_len);
    return buf_n >= need ? 0 : -1;
}

int main(void) {
    assert(total_on_wire(16, 16) == 36);
    assert(mac_fits(36, 16, 16) == 0);
    assert(mac_fits(35, 16, 16) < 0);
    puts("06-02 OK");
    return 0;
}

/*
 * Lab 09-01 — Tiny PCAP global header writer
 *
 * WHY: Write a self-made pcap file header into a buffer (no live capture).
 *
 * WORKED EXAMPLE: Emit magic/version/snaplen/network.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

/* little-endian classic pcap */
void put_u32_le(uint8_t *p, uint32_t v) {
    p[0]=(uint8_t)v; p[1]=(uint8_t)(v>>8); p[2]=(uint8_t)(v>>16); p[3]=(uint8_t)(v>>24);
}
void put_u16_le(uint8_t *p, uint16_t v) {
    p[0]=(uint8_t)v; p[1]=(uint8_t)(v>>8);
}

int write_pcap_ghdr(uint8_t *out, size_t n, uint32_t snaplen, uint32_t network) {
    if (n < 24) return -1;
    memset(out, 0, 24);
    put_u32_le(out, 0xA1B2C3D4u);
    put_u16_le(out + 4, 2);
    put_u16_le(out + 6, 4);
    put_u32_le(out + 16, snaplen);
    put_u32_le(out + 20, network); /* 1 = Ethernet */
    return 24;
}

int main(void) {
    uint8_t buf[24];
    assert(write_pcap_ghdr(buf, sizeof buf, 65535, 1) == 24);
    assert(buf[0] == 0xD4 && buf[1] == 0xC3 && buf[2] == 0xB2 && buf[3] == 0xA1);
    assert(buf[20] == 1);
    puts("09-01 OK");
    return 0;
}

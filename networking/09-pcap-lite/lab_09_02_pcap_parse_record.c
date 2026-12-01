/*
 * Lab 09-02 — PCAP record parse
 *
 * WHY: Parse a self-written packet record (ts + incl_len + packet bytes).
 *
 * WORKED EXAMPLE: Round-trip one eth frame inside pcap.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

uint32_t u32_le(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1]<<8) | ((uint32_t)p[2]<<16) | ((uint32_t)p[3]<<24);
}
void put_u32_le(uint8_t *p, uint32_t v) {
    p[0]=(uint8_t)v; p[1]=(uint8_t)(v>>8); p[2]=(uint8_t)(v>>16); p[3]=(uint8_t)(v>>24);
}

int write_rec(uint8_t *out, size_t n, const uint8_t *pkt, uint32_t plen) {
    if (n < 16 + plen) return -1;
    put_u32_le(out, 0); put_u32_le(out+4, 0);
    put_u32_le(out+8, plen); put_u32_le(out+12, plen);
    memcpy(out + 16, pkt, plen);
    return (int)(16 + plen);
}

int parse_rec(const uint8_t *p, size_t n, uint32_t *incl, const uint8_t **pkt) {
    if (n < 16) return -1;
    *incl = u32_le(p + 8);
    if (n < 16 + *incl) return -1;
    *pkt = p + 16;
    return (int)(16 + *incl);
}

int main(void) {
    uint8_t eth[14] = {
        0xff,0xff,0xff,0xff,0xff,0xff,
        0x02,0,0,0,0,1, 0x08,0x00
    };
    uint8_t buf[64];
    int w = write_rec(buf, sizeof buf, eth, 14);
    assert(w == 30);
    uint32_t incl = 0; const uint8_t *pkt = NULL;
    assert(parse_rec(buf, (size_t)w, &incl, &pkt) == 30);
    assert(incl == 14 && pkt[12] == 0x08);
    puts("09-02 OK");
    return 0;
}

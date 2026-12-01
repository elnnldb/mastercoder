/*
 * Lab 05-01 — ARP request parse
 *
 * WHY: ARP maps IPv4↔MAC — parse a self-made ARP request.
 *
 * WORKED EXAMPLE: Validate opcode and extract SPA/TPA.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint16_t op;
    uint32_t spa, tpa;
    uint8_t sha[6], tha[6];
} arp_view_t;

uint16_t be16(const uint8_t *p) { return (uint16_t)((p[0] << 8) | p[1]); }
uint32_t be32(const uint8_t *p) {
    return ((uint32_t)p[0] << 24) | ((uint32_t)p[1] << 16) |
           ((uint32_t)p[2] << 8) | p[3];
}

/* Ethernet ARP: 28 bytes after eth */
int parse_arp(const uint8_t *p, size_t n, arp_view_t *o) {
    if (n < 28) return -1;
    if (be16(p) != 1 || be16(p + 2) != 0x0800) return -1; /* htype/ptype */
    if (p[4] != 6 || p[5] != 4) return -1;
    o->op = be16(p + 6);
    memcpy(o->sha, p + 8, 6);
    o->spa = be32(p + 14);
    memcpy(o->tha, p + 18, 6);
    o->tpa = be32(p + 24);
    return 0;
}

int main(void) {
    uint8_t a[28];
    memset(a, 0, sizeof a);
    a[0]=0; a[1]=1; a[2]=0x08; a[3]=0x00; a[4]=6; a[5]=4;
    a[6]=0; a[7]=1; /* request */
    a[8]=0x02; a[13]=0x01;
    a[14]=10; a[15]=0; a[16]=0; a[17]=1;
    a[24]=10; a[25]=0; a[26]=0; a[27]=2;
    arp_view_t v;
    assert(parse_arp(a, sizeof a, &v) == 0);
    assert(v.op == 1 && v.spa == 0x0A000001u && v.tpa == 0x0A000002u);
    puts("05-01 OK");
    return 0;
}

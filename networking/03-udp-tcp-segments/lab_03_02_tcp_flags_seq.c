/*
 * Lab 03-02 — TCP flags and sequence
 *
 * WHY: TCP headers carry seq/ack and flags — parse from bytes.
 *
 * WORKED EXAMPLE: Extract SYN/ACK bits and sequence number.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint16_t sport, dport;
    uint32_t seq, ack;
    uint8_t flags;
    uint8_t data_off; /* words */
} tcp_view_t;

uint16_t be16(const uint8_t *p) { return (uint16_t)((p[0] << 8) | p[1]); }
uint32_t be32(const uint8_t *p) {
    return ((uint32_t)p[0] << 24) | ((uint32_t)p[1] << 16) |
           ((uint32_t)p[2] << 8) | p[3];
}

#define TH_FIN 0x01
#define TH_SYN 0x02
#define TH_RST 0x04
#define TH_ACK 0x10

int parse_tcp(const uint8_t *p, size_t n, tcp_view_t *o) {
    if (n < 20) return -1;
    o->sport = be16(p);
    o->dport = be16(p + 2);
    o->seq = be32(p + 4);
    o->ack = be32(p + 8);
    o->data_off = p[12] >> 4;
    o->flags = p[13];
    if (o->data_off < 5) return -1;
    return 0;
}

int main(void) {
    uint8_t t[20];
    memset(t, 0, sizeof t);
    t[0]=0x04; t[1]=0xd2; /* 1234 */
    t[2]=0x00; t[3]=0x50; /* 80 */
    t[4]=0x00; t[5]=0x00; t[6]=0x00; t[7]=0x64; /* seq 100 */
    t[8]=0x00; t[9]=0x00; t[10]=0x00; t[11]=0xc8; /* ack 200 */
    t[12]=0x50; /* data_off=5 */
    t[13]=TH_SYN|TH_ACK;
    tcp_view_t v;
    assert(parse_tcp(t, sizeof t, &v) == 0);
    assert(v.sport == 1234 && v.dport == 80);
    assert(v.seq == 100 && v.ack == 200);
    assert((v.flags & TH_SYN) && (v.flags & TH_ACK));
    puts("03-02 OK");
    return 0;
}

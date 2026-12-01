/*
 * Lab 10-02 — Run filter on packet list
 *
 * WHY: Count matches for a compiled predicate over self-made packets.
 *
 * WORKED EXAMPLE: Filter UDP/53 from a tiny table.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct { uint8_t proto; uint16_t dport; } pkt_t;

int match_udp53(const pkt_t *p) {
    return p->proto == 17 && p->dport == 53;
}

int count_match(const pkt_t *a, int n, int (*pred)(const pkt_t *)) {
    int c = 0;
    for (int i = 0; i < n; i++) if (pred(&a[i])) c++;
    return c;
}

int main(void) {
    pkt_t pkts[] = {{17,53},{6,80},{17,53},{17,123}};
    assert(count_match(pkts, 4, match_udp53) == 2);
    puts("10-02 OK");
    return 0;
}

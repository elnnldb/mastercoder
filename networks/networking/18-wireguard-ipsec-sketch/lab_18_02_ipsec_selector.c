/*
 * Lab 18-02 — IPsec SA selector / SPI lookup sketch
 * WHY: Wrong SPI or selector = blackhole or plaintext leak risk.
 * WORKED EXAMPLE: SPI match + proto + port range.
 * HARD MODE: Wipe; overlapping selector precedence.
 */
#include <assert.h>
#include <stdio.h>

typedef struct {
    unsigned spi;
    int proto; /* 6 tcp */
    unsigned sport_min, sport_max;
} sa_t;

typedef struct {
    unsigned spi;
    int proto;
    unsigned sport;
} pkt_t;

static int sa_match(sa_t sa, pkt_t p) {
    if (sa.spi != p.spi) return 0;
    if (sa.proto != p.proto) return 0;
    if (p.sport < sa.sport_min || p.sport > sa.sport_max) return 0;
    return 1;
}

int main(void) {
    sa_t sa = {0x11111111u, 6, 1000, 2000};
    pkt_t ok = {0x11111111u, 6, 1500};
    pkt_t bad_port = {0x11111111u, 6, 2500};
    pkt_t bad_spi = {0x22222222u, 6, 1500};
    assert(sa_match(sa, ok));
    assert(!sa_match(sa, bad_port));
    assert(!sa_match(sa, bad_spi));
    puts("18-02 OK");
    return 0;
}

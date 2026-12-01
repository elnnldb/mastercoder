/*
 * Lab 18-01 — WireGuard allowed-IP match (IPv4 /32 or /24 sketch)
 * WHY: AllowedIPs is the crypto routing table.
 * WORKED EXAMPLE: peer allows 10.0.0.0/24; 10.0.0.9 matches.
 * HARD MODE: Wipe; longest-prefix among peers.
 */
#include <assert.h>
#include <stdio.h>
#include <stdint.h>

static uint32_t ip4(unsigned a, unsigned b, unsigned c, unsigned d) {
    return (a<<24) | (b<<16) | (c<<8) | d;
}

static int match_prefix(uint32_t addr, uint32_t net, int prefix) {
    if (prefix <= 0) return 1;
    if (prefix > 32) return 0;
    uint32_t mask = prefix == 32 ? 0xffffffffu : ~((1u << (32 - prefix)) - 1u);
    return (addr & mask) == (net & mask);
}

int main(void) {
    uint32_t net = ip4(10,0,0,0);
    assert(match_prefix(ip4(10,0,0,9), net, 24));
    assert(!match_prefix(ip4(10,1,0,9), net, 24));
    assert(match_prefix(ip4(10,0,0,9), ip4(10,0,0,9), 32));
    puts("18-01 OK");
    return 0;
}

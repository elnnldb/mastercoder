/*
 * Lab 06-02 — NAT port map sketch
 *
 * WHY: SNAT remaps (src_ip,src_port) → public port — table lookup.
 *
 * WORKED EXAMPLE: Allocate and reverse-map ports.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    uint32_t priv_ip;
    uint16_t priv_port;
    uint16_t pub_port;
    int used;
} nat_ent_t;

int nat_alloc(nat_ent_t *t, int n, uint32_t ip, uint16_t port, uint16_t *out) {
    for (int i = 0; i < n; i++) {
        if (t[i].used && t[i].priv_ip == ip && t[i].priv_port == port) {
            *out = t[i].pub_port;
            return 0;
        }
    }
    for (int i = 0; i < n; i++) {
        if (!t[i].used) {
            t[i].used = 1;
            t[i].priv_ip = ip;
            t[i].priv_port = port;
            t[i].pub_port = (uint16_t)(40000 + i);
            *out = t[i].pub_port;
            return 0;
        }
    }
    return -1;
}

int nat_rev(const nat_ent_t *t, int n, uint16_t pub, uint32_t *ip, uint16_t *port) {
    for (int i = 0; i < n; i++) {
        if (t[i].used && t[i].pub_port == pub) {
            *ip = t[i].priv_ip;
            *port = t[i].priv_port;
            return 0;
        }
    }
    return -1;
}

int main(void) {
    nat_ent_t t[4] = {{0}};
    uint16_t pub = 0;
    assert(nat_alloc(t, 4, 0x0A000001u, 1234, &pub) == 0);
    assert(pub == 40000);
    uint16_t pub2 = 0;
    assert(nat_alloc(t, 4, 0x0A000001u, 1234, &pub2) == 0 && pub2 == pub);
    uint32_t ip; uint16_t port;
    assert(nat_rev(t, 4, pub, &ip, &port) == 0);
    assert(ip == 0x0A000001u && port == 1234);
    puts("06-02 OK");
    return 0;
}

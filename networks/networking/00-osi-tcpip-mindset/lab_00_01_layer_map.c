/*
 * Lab 00-01 — OSI/TCP-IP layer map
 *
 * WHY: Networking starts with naming the plane that owns each field.
 *
 * WORKED EXAMPLE: Map Ethernet/IP/UDP/TCP to layers.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef enum {
    L_PHYS = 1, L_LINK = 2, L_NET = 3, L_TRANS = 4, L_APP = 7
} layer_t;

layer_t layer_of(const char *proto) {
    if (!strcmp(proto, "ethernet") || !strcmp(proto, "arp")) return L_LINK;
    if (!strcmp(proto, "ipv4") || !strcmp(proto, "ipv6") || !strcmp(proto, "icmp")) return L_NET;
    if (!strcmp(proto, "udp") || !strcmp(proto, "tcp")) return L_TRANS;
    if (!strcmp(proto, "dns") || !strcmp(proto, "tls") || !strcmp(proto, "http")) return L_APP;
    return 0;
}

int main(void) {
    assert(layer_of("ethernet") == L_LINK);
    assert(layer_of("ipv4") == L_NET);
    assert(layer_of("tcp") == L_TRANS);
    assert(layer_of("dns") == L_APP);
    assert(layer_of("nope") == 0);
    puts("00-01 OK");
    return 0;
}

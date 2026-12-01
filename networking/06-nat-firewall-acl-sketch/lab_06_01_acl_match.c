/*
 * Lab 06-01 — Firewall ACL match
 *
 * WHY: ACLs are ordered allow/deny rules — first match wins.
 *
 * WORKED EXAMPLE: Match 5-tuple against rules.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef enum { ACT_DENY = 0, ACT_ALLOW = 1 } act_t;
typedef struct {
    uint32_t sip, smask, dip, dmask;
    uint16_t sport_lo, sport_hi, dport_lo, dport_hi;
    uint8_t proto; /* 0 = any */
    act_t act;
} acl_t;

typedef struct {
    uint32_t sip, dip;
    uint16_t sport, dport;
    uint8_t proto;
} pkt_t;

static int ip_match(uint32_t a, uint32_t net, uint32_t mask) {
    return (a & mask) == (net & mask);
}

act_t acl_eval(const acl_t *r, int n, const pkt_t *p, act_t def) {
    for (int i = 0; i < n; i++) {
        if (r[i].proto && r[i].proto != p->proto) continue;
        if (!ip_match(p->sip, r[i].sip, r[i].smask)) continue;
        if (!ip_match(p->dip, r[i].dip, r[i].dmask)) continue;
        if (p->sport < r[i].sport_lo || p->sport > r[i].sport_hi) continue;
        if (p->dport < r[i].dport_lo || p->dport > r[i].dport_hi) continue;
        return r[i].act;
    }
    return def;
}

int main(void) {
    acl_t rules[] = {
        {0x0A000000u, 0xFF000000u, 0, 0, 0, 65535, 80, 80, 6, ACT_ALLOW},
        {0, 0, 0, 0, 0, 65535, 0, 65535, 0, ACT_DENY},
    };
    pkt_t ok = {0x0A000001u, 0xC0A80001u, 40000, 80, 6};
    pkt_t no = {0x0A000001u, 0xC0A80001u, 40000, 22, 6};
    assert(acl_eval(rules, 2, &ok, ACT_DENY) == ACT_ALLOW);
    assert(acl_eval(rules, 2, &no, ACT_DENY) == ACT_DENY);
    puts("06-01 OK");
    return 0;
}

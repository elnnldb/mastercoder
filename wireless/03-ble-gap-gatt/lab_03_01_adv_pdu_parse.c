/*
 * Lab 03-01 — Advertising PDU parse
 *
 * WHY: GAP starts with AdvA + AD structures; bad lengths break scanners.
 *
 * WORKED EXAMPLE: parse Adv flags + local name.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef struct {
    uint8_t addr[6];
    uint8_t flags;
    char name[32];
} adv_info_t;

int parse_adv_payload(const uint8_t *p, size_t n, adv_info_t *out) {
    if (n < 6) return -1;
    memcpy(out->addr, p, 6);
    out->flags = 0;
    out->name[0] = 0;
    size_t i = 6;
    while (i < n) {
        uint8_t len = p[i];
        if (len == 0 || i + 1 + len > n) return -1;
        uint8_t type = p[i + 1];
        const uint8_t *data = p + i + 2;
        uint8_t dlen = (uint8_t)(len - 1);
        if (type == 0x01 && dlen >= 1) out->flags = data[0];
        if ((type == 0x09 || type == 0x08) && dlen < sizeof out->name) {
            memcpy(out->name, data, dlen);
            out->name[dlen] = 0;
        }
        i += 1u + len;
    }
    return 0;
}

int main(void) {
    sim_reset_all();
    /* addr + AD(flags) + AD(complete name "MC") */
    static const uint8_t pdu[] = {
        0x11,0x22,0x33,0x44,0x55,0x66,
        0x02, 0x01, 0x06,
        0x03, 0x09, 'M', 'C'
    };
    sim_ble_load_adv(pdu, sizeof pdu);
    adv_info_t info;
    assert(parse_adv_payload(sim_ble_adv(), sim_ble_adv_len(), &info) == 0);
    assert(info.flags == 0x06);
    assert(strcmp(info.name, "MC") == 0);
    assert(info.addr[0] == 0x11);
    puts("03-01 OK");
    return 0;
}

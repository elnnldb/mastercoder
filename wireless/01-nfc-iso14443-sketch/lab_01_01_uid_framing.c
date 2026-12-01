/*
 * Lab 01-01 — ISO14443-A UID framing sketch
 *
 * WHY: Contactless stacks start with cascade levels and UID length.
 *
 * WORKED EXAMPLE: parse Type A ATQA/UID sketch bytes.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

/* Sketch: [ATQA0 ATQA1][SAK][UID...] — not full anticollision. */
typedef struct {
    uint8_t atqa[2];
    uint8_t sak;
    uint8_t uid[10];
    uint8_t uid_len;
} nfc_a_id_t;

int parse_type_a(const uint8_t *p, size_t n, nfc_a_id_t *out) {
    if (n < 4) return -1;
    out->atqa[0] = p[0]; out->atqa[1] = p[1];
    out->sak = p[2];
    uint8_t ulen = p[3];
    if (ulen < 4 || ulen > 10 || 4u + ulen > n) return -1;
    memcpy(out->uid, p + 4, ulen);
    out->uid_len = ulen;
    return 0;
}

int main(void) {
    sim_reset_all();
    static const uint8_t raw[] = {0x04, 0x00, 0x08, 0x04, 0xDE, 0xAD, 0xBE, 0xEF};
    sim_nfc_load_rx(raw, sizeof raw);
    nfc_a_id_t id;
    assert(parse_type_a(sim_nfc_rx(), sim_nfc_rx_len(), &id) == 0);
    assert(id.uid_len == 4);
    assert(id.uid[0] == 0xDE && id.uid[3] == 0xEF);
    assert(id.sak == 0x08);
    puts("01-01 OK");
    return 0;
}

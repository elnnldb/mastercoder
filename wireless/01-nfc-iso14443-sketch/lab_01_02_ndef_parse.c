/*
 * Lab 01-02 — NDEF text record parse
 *
 * WHY: Payloads are TLV/NDEF — mis-sized lengths brick UX.
 *
 * WORKED EXAMPLE: parse a short NDEF Text record.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

/* TNF=0x01 Well-known, type "T", status + lang + text */
int ndef_parse_text(const uint8_t *rec, size_t n, char *out, size_t out_max) {
    if (n < 5) return -1;
    uint8_t hdr = rec[0];
    uint8_t tnf = hdr & 0x07;
    if (tnf != 0x01) return -1;
    uint8_t type_len = rec[1];
    uint8_t payload_len = rec[2]; /* SR form */
    if (1u + 1 + 1 + type_len + payload_len > n) return -1;
    if (type_len != 1 || rec[3] != 'T') return -1;
    const uint8_t *pl = rec + 4;
    uint8_t status = pl[0];
    uint8_t lang_len = status & 0x3F;
    if (1u + lang_len >= payload_len) return -1;
    size_t text_len = payload_len - 1 - lang_len;
    if (text_len + 1 > out_max) return -1;
    memcpy(out, pl + 1 + lang_len, text_len);
    out[text_len] = 0;
    return (int)text_len;
}

int main(void) {
    sim_reset_all();
    /* MB/ME/SR/TNF=1 | type_len=1 | payload_len=6 | 'T' | status=0x02 'e''n' | 'O''K''!' */
    static const uint8_t rec[] = {
        0xD1, 0x01, 0x06, 'T', 0x02, 'e', 'n', 'O', 'K', '!'
    };
    char text[16];
    assert(ndef_parse_text(rec, sizeof rec, text, sizeof text) == 3);
    assert(strcmp(text, "OK!") == 0);
    puts("01-02 OK");
    return 0;
}

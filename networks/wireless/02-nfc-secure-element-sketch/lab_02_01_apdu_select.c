/*
 * Lab 02-01 — Applet SELECT APDU
 *
 * WHY: SE traffic is APDU — wrong CLA/INS/Lc is a silent fail.
 *
 * WORKED EXAMPLE: SELECT AID → 90 00.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

size_t build_select_aid(const uint8_t *aid, uint8_t aid_len, uint8_t *out, size_t max) {
    if (max < (size_t)5 + aid_len) return 0;
    out[0] = 0x00; out[1] = 0xA4; out[2] = 0x04; out[3] = 0x00;
    out[4] = aid_len;
    memcpy(out + 5, aid, aid_len);
    return 5u + aid_len;
}

int main(void) {
    sim_reset_all();
    static const uint8_t aid[] = {0xA0, 0x00, 0x00, 0x01};
    uint8_t cmd[16], rsp[32];
    size_t rn = 0;
    size_t cn = build_select_aid(aid, sizeof aid, cmd, sizeof cmd);
    assert(cn == 9);
    assert(sim_nfc_apdu_exchange(cmd, cn, rsp, sizeof rsp, &rn) == 0);
    assert(rn == 2 && rsp[0] == 0x90 && rsp[1] == 0x00);
    puts("02-01 OK");
    return 0;
}

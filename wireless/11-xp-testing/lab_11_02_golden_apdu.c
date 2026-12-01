/*
 * Lab 11-02 — Golden APDU vectors
 *
 * WHY: SE integration needs golden SELECT/GET DATA pairs.
 *
 * WORKED EXAMPLE: SELECT then GET DATA round-trip.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

int main(void) {
    sim_reset_all();
    static const uint8_t aid[] = {0xF0, 0x01};
    uint8_t sel[] = {0x00, 0xA4, 0x04, 0x00, 0x02, 0xF0, 0x01};
    uint8_t rsp[16]; size_t rn = 0;
    assert(sim_nfc_apdu_exchange(sel, sizeof sel, rsp, sizeof rsp, &rn) == 0);
    assert(rn == 2 && rsp[0] == 0x90);
    uint8_t get[] = {0x00, 0xCA, 0x00, 0x00};
    assert(sim_nfc_apdu_exchange(get, sizeof get, rsp, sizeof rsp, &rn) == 0);
    assert(rn == 4 && rsp[0] == 0xF0 && rsp[1] == 0x01 && rsp[2] == 0x90);
    (void)aid;
    puts("11-02 OK");
    return 0;
}

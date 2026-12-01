/*
 * Lab 02-02 — Status word table
 *
 * WHY: SW1-SW2 is the contract — map common words before debugging SE firmware.
 *
 * WORKED EXAMPLE: classify 9000 / 6A80 / 6D00.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

typedef enum { SW_OK, SW_WRONG_LEN, SW_INS_NOT_SUPPORTED, SW_OTHER } sw_class_t;

sw_class_t classify_sw(uint8_t sw1, uint8_t sw2) {
    if (sw1 == 0x90 && sw2 == 0x00) return SW_OK;
    if (sw1 == 0x6A && sw2 == 0x80) return SW_WRONG_LEN;
    if (sw1 == 0x6D && sw2 == 0x00) return SW_INS_NOT_SUPPORTED;
    return SW_OTHER;
}

int main(void) {
    sim_reset_all();
    uint8_t rsp[8]; size_t rn = 0;
    uint8_t bad[] = {0x00, 0xA4, 0x04, 0x00, 0x20}; /* Lc too large vs body */
    assert(sim_nfc_apdu_exchange(bad, sizeof bad, rsp, sizeof rsp, &rn) == 0);
    assert(classify_sw(rsp[0], rsp[1]) == SW_WRONG_LEN);
    uint8_t unk[] = {0x00, 0xEE, 0x00, 0x00};
    assert(sim_nfc_apdu_exchange(unk, sizeof unk, rsp, sizeof rsp, &rn) == 0);
    assert(classify_sw(rsp[0], rsp[1]) == SW_INS_NOT_SUPPORTED);
    assert(classify_sw(0x90, 0x00) == SW_OK);
    puts("02-02 OK");
    return 0;
}

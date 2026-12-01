/*
 * Lab 05-02 — Open vs WPA2 headers only
 *
 * WHY: Detect RSN IE presence — do not implement crypto attacks.
 *
 * WORKED EXAMPLE: beacon with RSN vs without.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

int has_rsn_ie(const uint8_t *f, size_t n) {
    if (n < 36) return 0;
    size_t i = 36;
    while (i + 2 <= n) {
        uint8_t id = f[i], len = f[i + 1];
        if (i + 2 + len > n) return 0;
        if (id == 48) return 1;
        i += 2u + len;
    }
    return 0;
}

int main(void) {
    sim_reset_all();
    uint8_t openf[48]; memset(openf, 0, sizeof openf); openf[0] = 0x80;
    openf[36] = 0; openf[37] = 1; openf[38] = 'x';
    assert(has_rsn_ie(openf, 39) == 0);
    uint8_t sec[56]; memset(sec, 0, sizeof sec); sec[0] = 0x80;
    sec[36] = 0; sec[37] = 1; sec[38] = 'x';
    sec[39] = 48; sec[40] = 2; sec[41] = 0x01; sec[42] = 0x00; /* stub RSN */
    assert(has_rsn_ie(sec, 43) == 1);
    puts("05-02 OK");
    return 0;
}

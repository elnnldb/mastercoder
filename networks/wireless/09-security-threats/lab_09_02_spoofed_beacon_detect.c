/*
 * Lab 09-02 — Spoofed beacon heuristics
 *
 * WHY: Defensive: same SSID + strange BSSID / missing RSN vs known profile.
 *
 * WORKED EXAMPLE: detect mismatch vs pinned profile.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef struct { char ssid[16]; uint8_t bssid[6]; int expects_rsn; } pinned_t;

int spoof_suspect(const pinned_t *pin, const char *ssid, const uint8_t *bssid, int has_rsn) {
    if (strcmp(pin->ssid, ssid) != 0) return 0;
    if (memcmp(pin->bssid, bssid, 6) != 0) return 1;
    if (pin->expects_rsn && !has_rsn) return 1;
    return 0;
}

int main(void) {
    sim_reset_all();
    pinned_t pin = {"corp", {1,2,3,4,5,6}, 1};
    uint8_t good[6] = {1,2,3,4,5,6};
    uint8_t bad[6] = {9,9,9,9,9,9};
    assert(spoof_suspect(&pin, "corp", good, 1) == 0);
    assert(spoof_suspect(&pin, "corp", bad, 1) == 1);
    assert(spoof_suspect(&pin, "corp", good, 0) == 1);
    puts("09-02 OK");
    return 0;
}

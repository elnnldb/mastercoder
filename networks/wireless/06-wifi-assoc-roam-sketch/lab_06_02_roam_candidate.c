/*
 * Lab 06-02 — Roam candidate pick
 *
 * WHY: Roaming is RSSI + same SSID policy — not random reconnect storms.
 *
 * WORKED EXAMPLE: pick strongest same-SSID BSS.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef struct { char ssid[16]; int8_t rssi; uint8_t bssid[6]; } bss_t;

int pick_roam(const bss_t *list, int n, const char *ssid, const uint8_t *cur, int8_t margin) {
    int best = -1;
    int8_t best_rssi = -127;
    int8_t cur_rssi = -127;
    for (int i = 0; i < n; i++) {
        if (strcmp(list[i].ssid, ssid) != 0) continue;
        if (memcmp(list[i].bssid, cur, 6) == 0) cur_rssi = list[i].rssi;
        if (list[i].rssi > best_rssi) { best_rssi = list[i].rssi; best = i; }
    }
    if (best < 0) return -1;
    if (best_rssi < cur_rssi + margin) return -1; /* not worth roaming */
    if (memcmp(list[best].bssid, cur, 6) == 0) return -1;
    return best;
}

int main(void) {
    sim_reset_all();
    uint8_t cur[6] = {1,2,3,4,5,6};
    bss_t list[] = {
        {"home", -70, {1,2,3,4,5,6}},
        {"home", -50, {9,9,9,9,9,9}},
        {"other", -30, {8,8,8,8,8,8}},
    };
    assert(pick_roam(list, 3, "home", cur, 10) == 1);
    assert(pick_roam(list, 3, "home", cur, 40) == -1);
    puts("06-02 OK");
    return 0;
}

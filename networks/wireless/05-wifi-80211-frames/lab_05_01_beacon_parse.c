/*
 * Lab 05-01 — Beacon / probe header parse
 *
 * WHY: Association starts with management frames — parse headers before crypto myths.
 *
 * WORKED EXAMPLE: extract BSSID + SSID from beacon sketch.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

/* Sketch frame: FC(2) DUR(2) DA(6) SA(6) BSSID(6) SEQ(2) | fixed(12) | tagged IEs */
typedef struct {
    uint8_t bssid[6];
    char ssid[33];
    uint8_t open_network; /* 1 if no RSN IE */
} beacon_info_t;

int parse_beacon(const uint8_t *f, size_t n, beacon_info_t *out) {
    if (n < 36) return -1;
    memcpy(out->bssid, f + 16, 6);
    out->ssid[0] = 0;
    out->open_network = 1;
    size_t i = 24 + 12; /* hdr + fixed params */
    while (i + 2 <= n) {
        uint8_t id = f[i], len = f[i + 1];
        if (i + 2 + len > n) return -1;
        if (id == 0 && len < sizeof out->ssid) {
            memcpy(out->ssid, f + i + 2, len);
            out->ssid[len] = 0;
        }
        if (id == 48) out->open_network = 0; /* RSN */
        i += 2u + len;
    }
    return 0;
}

int main(void) {
    sim_reset_all();
    uint8_t frame[64];
    memset(frame, 0, sizeof frame);
    frame[0] = 0x80; /* beacon */
    memset(frame + 16, 0xAB, 6);
    size_t i = 36;
    frame[i++] = 0; frame[i++] = 3; frame[i++] = 'a'; frame[i++] = 'p'; frame[i++] = '1';
    sim_wifi_load_frame(frame, i);
    beacon_info_t b;
    assert(parse_beacon(sim_wifi_frame(), sim_wifi_frame_len(), &b) == 0);
    assert(strcmp(b.ssid, "ap1") == 0);
    assert(b.bssid[0] == 0xAB);
    assert(b.open_network == 1);
    puts("05-01 OK");
    return 0;
}

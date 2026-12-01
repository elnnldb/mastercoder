/*
 * Lab 06-01 — Association state machine
 *
 * WHY: Scan→auth→assoc→connected; retries need explicit states.
 *
 * WORKED EXAMPLE: drive SM to CONNECTED.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

typedef enum { WIFI_IDLE, WIFI_SCAN, WIFI_AUTH, WIFI_ASSOC, WIFI_CONNECTED, WIFI_FAIL } wifi_st_t;
typedef enum { WEV_SCAN_DONE, WEV_AUTH_OK, WEV_ASSOC_OK, WEV_TIMEOUT, WEV_START } wifi_ev_t;

wifi_st_t wifi_step(wifi_st_t s, wifi_ev_t e) {
    if (e == WEV_TIMEOUT) return WIFI_FAIL;
    switch (s) {
    case WIFI_IDLE: return e == WEV_START ? WIFI_SCAN : s;
    case WIFI_SCAN: return e == WEV_SCAN_DONE ? WIFI_AUTH : s;
    case WIFI_AUTH: return e == WEV_AUTH_OK ? WIFI_ASSOC : s;
    case WIFI_ASSOC: return e == WEV_ASSOC_OK ? WIFI_CONNECTED : s;
    default: return s;
    }
}

int main(void) {
    sim_reset_all();
    wifi_st_t s = WIFI_IDLE;
    s = wifi_step(s, WEV_START);
    s = wifi_step(s, WEV_SCAN_DONE);
    s = wifi_step(s, WEV_AUTH_OK);
    s = wifi_step(s, WEV_ASSOC_OK);
    assert(s == WIFI_CONNECTED);
    assert(wifi_step(WIFI_AUTH, WEV_TIMEOUT) == WIFI_FAIL);
    puts("06-01 OK");
    return 0;
}

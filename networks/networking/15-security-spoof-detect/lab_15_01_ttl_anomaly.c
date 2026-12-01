/*
 * Lab 15-01 — TTL anomaly detect (defensive)
 *
 * WHY: Spoofed packets often show impossible TTL jumps — flag anomalies.
 *
 * WORKED EXAMPLE: Detect TTL far from expected baseline.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

int ttl_anomaly(uint8_t ttl, uint8_t expect, uint8_t slack) {
    int d = (int)ttl - (int)expect;
    if (d < 0) d = -d;
    return d > (int)slack;
}

int main(void) {
    assert(!ttl_anomaly(64, 64, 4));
    assert(!ttl_anomaly(60, 64, 4));
    assert(ttl_anomaly(255, 64, 4));
    puts("15-01 OK");
    return 0;
}

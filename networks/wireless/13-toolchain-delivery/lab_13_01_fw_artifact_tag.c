/*
 * Lab 13-01 — Firmware artifact tags
 *
 * WHY: Radio firmware needs named artifacts — version + protocol family.
 *
 * WORKED EXAMPLE: format tag string.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

int format_fw_tag(char *out, size_t max, const char *family, unsigned major, unsigned minor, unsigned patch) {
    int n = snprintf(out, max, "%s-fw-%u.%u.%u", family, major, minor, patch);
    return (n > 0 && (size_t)n < max) ? 0 : -1;
}

int main(void) {
    sim_reset_all();
    char tag[64];
    assert(format_fw_tag(tag, sizeof tag, "ble", 1, 2, 3) == 0);
    assert(strcmp(tag, "ble-fw-1.2.3") == 0);
    puts("13-01 OK");
    return 0;
}

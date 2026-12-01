/*
 * Lab 16-01 — Parse a simple linker map sketch
 *
 * WHY: "Is .bss overflowing RAM?" is answered by the map file, not hope.
 *
 * WORKED EXAMPLE: parse lines "SECTION ORIGIN LENGTH"; sum RAM usage.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "sim/sim.h"

typedef struct {
    char name[16];
    uint32_t origin;
    uint32_t length;
} map_sec_t;

int parse_map_line(const char *line, map_sec_t *out) {
    /* Format: NAME ORIGIN LENGTH  (hex) */
    unsigned o = 0, l = 0;
    char name[16];
    if (sscanf(line, "%15s %x %x", name, &o, &l) != 3) {
        return -1;
    }
    memset(out, 0, sizeof(*out));
    strncpy(out->name, name, sizeof(out->name) - 1);
    out->origin = o;
    out->length = l;
    return 0;
}

uint32_t ram_used(const map_sec_t *secs, size_t n) {
    uint32_t sum = 0;
    for (size_t i = 0; i < n; i++) {
        if (strcmp(secs[i].name, ".data") == 0 || strcmp(secs[i].name, ".bss") == 0) {
            sum += secs[i].length;
        }
    }
    return sum;
}

int main(void) {
    sim_reset_all();
    const char *map =
        ".text 8000000 1200\n"
        ".data 20000000 40\n"
        ".bss 20000040 200\n";
    map_sec_t secs[8];
    size_t n = 0;
    char buf[64];
    const char *p = map;
    while (*p && n < 8) {
        size_t i = 0;
        while (*p && *p != '\n' && i + 1 < sizeof(buf)) {
            buf[i++] = *p++;
        }
        buf[i] = 0;
        if (*p == '\n') {
            p++;
        }
        if (parse_map_line(buf, &secs[n]) == 0) {
            n++;
        }
    }
    assert(n == 3);
    assert(secs[0].origin == 0x8000000u);
    assert(ram_used(secs, n) == 0x40 + 0x200);
    puts("16-01 OK");
    return 0;
}

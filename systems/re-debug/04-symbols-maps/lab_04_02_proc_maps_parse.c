/*
 * Lab 04-02 — Synthetic /proc/maps parse
 *
 * WHY: Parse address ranges from a fake maps line (your process).
 *
 * WORKED EXAMPLE: Extract start/end/perms.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint64_t start, end;
    char perms[5];
} map_t;

int parse_maps_line(const char *line, map_t *o) {
    unsigned long long a, b;
    char p[8];
    if (sscanf(line, "%llx-%llx %4s", &a, &b, p) != 3) return -1;
    o->start = (uint64_t)a;
    o->end = (uint64_t)b;
    strncpy(o->perms, p, 4);
    o->perms[4] = '\0';
    return 0;
}

int contains(const map_t *m, uint64_t addr) {
    return addr >= m->start && addr < m->end;
}

int main(void) {
    map_t m;
    assert(parse_maps_line("00400000-00401000 r-xp", &m) == 0);
    assert(m.start == 0x400000ull && m.end == 0x401000ull);
    assert(strcmp(m.perms, "r-xp") == 0);
    assert(contains(&m, 0x400100));
    assert(!contains(&m, 0x401000));
    puts("04-02 OK");
    return 0;
}

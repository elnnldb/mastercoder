/*
 * Lab 11-01 — Memory segment map
 *
 * WHY: Core images are segment lists — find which maps an address.
 *
 * WORKED EXAMPLE: lookup VA → segment.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct { uint64_t start, end; const char *name; } seg_t;

const seg_t *find_seg(const seg_t *segs, int n, uint64_t va) {
    for (int i = 0; i < n; i++)
        if (va >= segs[i].start && va < segs[i].end) return &segs[i];
    return NULL;
}

int main(void) {
    seg_t segs[] = {
        {0x1000, 0x2000, "text"},
        {0x2000, 0x3000, "data"},
        {0x7fff0000ull, 0x7fff1000ull, "stack"},
    };
    assert(find_seg(segs, 3, 0x1500)->name[0] == 't');
    assert(find_seg(segs, 3, 0x2500)->name[0] == 'd');
    assert(find_seg(segs, 3, 0x4000) == NULL);
    puts("11-01 OK");
    return 0;
}

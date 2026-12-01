/*
 * Lab 14-01 — Symbol strip check
 *
 * WHY: Release artifacts should not ship debug symbol noise — detect .symtab presence sketch.
 *
 * WORKED EXAMPLE: flag if symtab section type present.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

#define SHT_SYMTAB 2

int has_symtab(const uint32_t *sh_types, int n) {
    for (int i = 0; i < n; i++) if (sh_types[i] == SHT_SYMTAB) return 1;
    return 0;
}

int release_ok(const uint32_t *sh_types, int n) {
    return !has_symtab(sh_types, n);
}

int main(void) {
    uint32_t dbg[] = {1, 2, 3};
    uint32_t rel[] = {1, 3, 8};
    assert(!release_ok(dbg, 3));
    assert(release_ok(rel, 3));
    puts("14-01 OK");
    return 0;
}

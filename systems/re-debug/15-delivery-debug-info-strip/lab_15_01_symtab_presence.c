/*
 * Lab 15-01 — Symbol table presence check
 *
 * WHY: Release builds often strip symbols — detect marker section names.
 *
 * WORKED EXAMPLE: Scan synthetic section list for .symtab.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

int has_symtab(const char **secs, int n) {
    for (int i = 0; i < n; i++)
        if (secs[i] && strcmp(secs[i], ".symtab") == 0) return 1;
    return 0;
}

int main(void) {
    const char *dev[] = {".text", ".data", ".symtab", ".strtab"};
    const char *rel[] = {".text", ".data", ".rodata"};
    assert(has_symtab(dev, 4));
    assert(!has_symtab(rel, 3));
    puts("15-01 OK");
    return 0;
}

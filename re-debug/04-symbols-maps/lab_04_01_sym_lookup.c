/*
 * Lab 04-01 — Symbol table lookup
 *
 * WHY: Map address → nearest symbol for readable backtraces.
 *
 * WORKED EXAMPLE: Find greatest symbol ≤ PC.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct { uint64_t addr; const char *name; } sym_t;

const char *lookup(const sym_t *s, int n, uint64_t pc) {
    const char *best = NULL;
    uint64_t best_a = 0;
    for (int i = 0; i < n; i++) {
        if (s[i].addr <= pc && (best == NULL || s[i].addr >= best_a)) {
            best = s[i].name;
            best_a = s[i].addr;
        }
    }
    return best;
}

int main(void) {
    sym_t s[] = {{0x1000, "main"}, {0x1100, "foo"}, {0x1200, "bar"}};
    assert(lookup(s, 3, 0x1104) && !strcmp(lookup(s, 3, 0x1104), "foo"));
    assert(!strcmp(lookup(s, 3, 0x1000), "main"));
    assert(lookup(s, 3, 0x0fff) == NULL);
    puts("04-01 OK");
    return 0;
}

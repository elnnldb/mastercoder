/*
 * Lab 08-02 — Syscall name histogram
 *
 * WHY: Aggregate counts from a fake trace.
 *
 * WORKED EXAMPLE: Count open/read/write.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct { const char *name; int count; } hist_t;

int hist_add(hist_t *h, int n, const char *name) {
    for (int i = 0; i < n; i++) {
        if (h[i].name && strcmp(h[i].name, name) == 0) {
            h[i].count++;
            return 0;
        }
    }
    for (int i = 0; i < n; i++) {
        if (!h[i].name) {
            h[i].name = name;
            h[i].count = 1;
            return 0;
        }
    }
    return -1;
}

int hist_get(const hist_t *h, int n, const char *name) {
    for (int i = 0; i < n; i++)
        if (h[i].name && strcmp(h[i].name, name) == 0) return h[i].count;
    return 0;
}

int main(void) {
    hist_t h[8] = {{0}};
    const char *log[] = {"open", "read", "read", "write", "open"};
    for (int i = 0; i < 5; i++) assert(hist_add(h, 8, log[i]) == 0);
    assert(hist_get(h, 8, "read") == 2);
    assert(hist_get(h, 8, "open") == 2);
    assert(hist_get(h, 8, "write") == 1);
    puts("08-02 OK");
    return 0;
}

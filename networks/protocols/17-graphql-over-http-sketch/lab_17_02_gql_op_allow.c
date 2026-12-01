/*
 * Lab 17-02 — operation name allowlist
 * WHY: Public graphs should not expose arbitrary ops.
 * WORKED EXAMPLE: GetUser allowed; DeleteAll denied.
 * HARD MODE: Wipe; method+op matrix.
 */
#include <assert.h>
#include <stdio.h>
#include <string.h>

static int allowed(const char *op, const char **allow, int n) {
    for (int i=0;i<n;i++) if (strcmp(op, allow[i])==0) return 1;
    return 0;
}

int main(void) {
    const char *a[] = {"GetUser", "ListOrders"};
    assert(allowed("GetUser", a, 2));
    assert(!allowed("DeleteAll", a, 2));
    puts("17-02 OK");
    return 0;
}

/*
 * Lab 12-01 — Bearer token shape check (defensive)
 *
 * WHY: Validate Authorization header *shape* before accepting — not cracking.
 *
 * WORKED EXAMPLE: "Bearer abc.def" OK; missing/empty/wrong scheme rejected.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <ctype.h>
#include <stdio.h>
#include <string.h>

static int bearer_ok(const char *hdr) {
    const char *pfx = "Bearer ";
    size_t n = strlen(pfx);
    if (strncmp(hdr, pfx, n) != 0) return 0;
    const char *tok = hdr + n;
    if (*tok == 0) return 0;
    for (const char *p = tok; *p; p++) {
        if (!(isalnum((unsigned char)*p) || *p == '.' || *p == '_' || *p == '-'))
            return 0;
    }
    return 1;
}

int main(void) {
    assert(bearer_ok("Bearer abc.def"));
    assert(!bearer_ok("Bearer "));
    assert(!bearer_ok("Basic abc"));
    assert(!bearer_ok("Bearer a b"));
    puts("12-01 OK");
    return 0;
}

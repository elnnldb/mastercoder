/*
 * Lab 12-02 — Auth challenge format sketch (defensive)
 *
 * WHY: Servers emit challenges (realm/nonce *format*); clients must parse —
 * this lab does not compute password responses or attack credentials.
 *
 * WORKED EXAMPLE: parse realm="api" from WWW-Authenticate-like string.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

static int extract_realm(const char *chal, char *out, size_t outsz) {
    const char *p = strstr(chal, "realm=\"");
    if (!p) return -1;
    p += 7;
    size_t i = 0;
    while (p[i] && p[i] != '"' && i + 1 < outsz) {
        out[i] = p[i];
        i++;
    }
    if (!i || p[i] != '"') return -1;
    out[i] = 0;
    return 0;
}

int main(void) {
    char realm[32];
    assert(extract_realm("Bearer realm=\"api\", charset=\"UTF-8\"", realm, sizeof realm) == 0);
    assert(strcmp(realm, "api") == 0);
    assert(extract_realm("Bearer", realm, sizeof realm) < 0);
    puts("12-02 OK");
    return 0;
}

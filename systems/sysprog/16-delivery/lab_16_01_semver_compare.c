/*
 * Lab 16-01 — semver compare
 *
 * WHY: Shared libraries need MAJOR.MINOR.PATCH discipline. Compat checks
 * decide whether a .so satisfies a dependency.
 *
 * WORKED EXAMPLE: 1.2.3 vs 1.2.0 → greater; major mismatch → incompatible.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct { int major, minor, patch; } semver_t;

int semver_parse(const char *s, semver_t *out) {
    if (!s || !out) return -1;
    int a = 0, b = 0, c = 0;
    if (sscanf(s, "%d.%d.%d", &a, &b, &c) != 3) return -1;
    if (a < 0 || b < 0 || c < 0) return -1;
    out->major = a;
    out->minor = b;
    out->patch = c;
    return 0;
}

/* -1 if a<b, 0 if equal, 1 if a>b */
int semver_cmp(semver_t a, semver_t b) {
    if (a.major != b.major) return a.major < b.major ? -1 : 1;
    if (a.minor != b.minor) return a.minor < b.minor ? -1 : 1;
    if (a.patch != b.patch) return a.patch < b.patch ? -1 : 1;
    return 0;
}

/* Same major and provided >= required. */
int semver_satisfies(semver_t provided, semver_t required) {
    if (provided.major != required.major) return 0;
    return semver_cmp(provided, required) >= 0;
}

int main(void) {
    semver_t a, b;
    assert(semver_parse("1.2.3", &a) == 0);
    assert(semver_parse("1.2.0", &b) == 0);
    assert(semver_cmp(a, b) == 1);
    assert(semver_satisfies(a, b));
    assert(semver_parse("2.0.0", &b) == 0);
    assert(!semver_satisfies(a, b));
    assert(semver_parse("nope", &a) != 0);
    puts("16-01 OK");
    return 0;
}

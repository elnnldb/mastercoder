/*
 * Lab 17-01 — API versioning
 *
 * WHY: Callers need compile-time and runtime version checks before using new symbols.
 *
 * WORKED EXAMPLE: MCLIB_VERSION_*; version_at_least helper.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

#define MCLIB_VERSION_MAJOR 1
#define MCLIB_VERSION_MINOR 4
#define MCLIB_VERSION_PATCH 2

#define MCLIB_VERSION_ENCODE(maj, min, pat) \
    (((maj)*10000) + ((min)*100) + (pat))

#define MCLIB_VERSION \
    MCLIB_VERSION_ENCODE(MCLIB_VERSION_MAJOR, MCLIB_VERSION_MINOR, MCLIB_VERSION_PATCH)

int mclib_version_code(void) {
    return MCLIB_VERSION;
}

const char *mclib_version_string(void) {
    return "1.4.2";
}

int mclib_version_at_least(int maj, int min, int pat) {
    return mclib_version_code() >= MCLIB_VERSION_ENCODE(maj, min, pat);
}

int main(void) {
    assert(mclib_version_code() == 10402);
    assert(mclib_version_at_least(1, 4, 0));
    assert(mclib_version_at_least(1, 4, 2));
    assert(!mclib_version_at_least(1, 5, 0));
    assert(mclib_version_string()[0] == '1');

    puts("17-01 OK");
    return 0;
}

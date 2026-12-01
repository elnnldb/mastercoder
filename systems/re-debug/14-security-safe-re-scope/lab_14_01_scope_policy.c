/*
 * Lab 14-01 — Safe RE scope policy
 *
 * WHY: Only RE your code, OSS you may audit, or explicitly authorized targets.
 *
 * WORKED EXAMPLE: Policy decision table.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef enum { SCOPE_DENY=0, SCOPE_ALLOW=1 } scope_t;

scope_t allowed(const char *kind) {
    if (!strcmp(kind, "own_code")) return SCOPE_ALLOW;
    if (!strcmp(kind, "oss_license_ok")) return SCOPE_ALLOW;
    if (!strcmp(kind, "written_auth")) return SCOPE_ALLOW;
    if (!strcmp(kind, "commercial_crack")) return SCOPE_DENY;
    if (!strcmp(kind, "malware_write")) return SCOPE_DENY;
    if (!strcmp(kind, "third_party_no_auth")) return SCOPE_DENY;
    return SCOPE_DENY;
}

int main(void) {
    assert(allowed("own_code") == SCOPE_ALLOW);
    assert(allowed("oss_license_ok") == SCOPE_ALLOW);
    assert(allowed("written_auth") == SCOPE_ALLOW);
    assert(allowed("commercial_crack") == SCOPE_DENY);
    assert(allowed("malware_write") == SCOPE_DENY);
    puts("14-01 OK");
    return 0;
}

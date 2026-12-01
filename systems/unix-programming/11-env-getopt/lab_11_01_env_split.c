/*
 * Lab 11-01 — env split
 *
 * WHY: Environment entries are KEY=VALUE strings.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <time.h>
#include <unistd.h>
#include <stdint.h>

static int env_key_eq(const char *entry, const char *key) {
    size_t n = strlen(key);
    return strncmp(entry, key, n) == 0 && entry[n] == '=';
}
int main(void) {
    assert(env_key_eq("PATH=/bin", "PATH"));
    assert(!env_key_eq("PATH=/bin", "HOME"));
    puts("11-01 OK");
    return 0;
}

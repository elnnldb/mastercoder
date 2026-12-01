/*
 * Lab 11-01 — environment KEY=VALUE split
 *
 * WHY: environ entries are "KEY=VALUE". Parsers must find the first '=' and
 * reject malformed lines. getenv is the usual API; this lab reimplements split.
 *
 * FAILURE MODES:
 *   - missing_equals: no '=' in entry
 *   - empty_key: entry starts with '='
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

typedef struct {
    char key[64];
    char val[128];
} env_pair_t;

static int env_key_eq(const char *entry, const char *key) {
    size_t n = strlen(key);
    return strncmp(entry, key, n) == 0 && entry[n] == '=';
}

static int split_env(const char *entry, env_pair_t *out) {
    if (!entry || !out)
        return -1;
    const char *eq = strchr(entry, '=');
    if (!eq)
        return -1; /* FAILURE: missing_equals */
    size_t klen = (size_t)(eq - entry);
    if (klen == 0 || klen >= sizeof out->key)
        return -1; /* FAILURE: empty_key or key_too_long */
    size_t vlen = strlen(eq + 1);
    if (vlen >= sizeof out->val)
        return -1;
    memcpy(out->key, entry, klen);
    out->key[klen] = '\0';
    memcpy(out->val, eq + 1, vlen + 1);
    return 0;
}

int main(void) {
    assert(env_key_eq("PATH=/bin", "PATH"));
    assert(!env_key_eq("PATH=/bin", "HOME"));

    env_pair_t p;
    assert(split_env("PATH=/usr/bin:/bin", &p) == 0);
    assert(strcmp(p.key, "PATH") == 0);
    assert(strcmp(p.val, "/usr/bin:/bin") == 0);

    assert(split_env("EMPTY=", &p) == 0);
    assert(strcmp(p.key, "EMPTY") == 0);
    assert(p.val[0] == '\0');

    assert(split_env("NOEQUALS", &p) == -1);
    assert(split_env("=novaluekey", &p) == -1);

    /* Live environ: set and getenv round-trip */
    assert(setenv("MC_UNIX_11", "hello-env", 1) == 0);
    const char *g = getenv("MC_UNIX_11");
    assert(g && strcmp(g, "hello-env") == 0);
    assert(unsetenv("MC_UNIX_11") == 0);
    assert(getenv("MC_UNIX_11") == NULL);

    puts("11-01 OK");
    return 0;
}

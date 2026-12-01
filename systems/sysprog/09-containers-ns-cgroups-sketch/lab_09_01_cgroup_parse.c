/*
 * Lab 09-01 — cgroup-ish key/value parse
 *
 * WHY: You will read cgroup files in ops tooling. Parsing must be strict and
 * allocation-safe. This is a sketch — not a container runtime.
 *
 * WORKED EXAMPLE: parse "memory.max=1048576" style lines into name/value.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    char key[64];
    char value[64];
} cg_kv_t;

/* Parse "key=value" (no spaces). Returns 0 on success. */
int parse_cg_kv(const char *line, cg_kv_t *out) {
    if (!line || !out) return -1;
    const char *eq = strchr(line, '=');
    if (!eq) return -1;
    size_t klen = (size_t)(eq - line);
    size_t vlen = strlen(eq + 1);
    if (klen == 0 || klen >= sizeof out->key) return -1;
    if (vlen >= sizeof out->value) return -1;
    memcpy(out->key, line, klen);
    out->key[klen] = '\0';
    memcpy(out->value, eq + 1, vlen + 1);
    return 0;
}

long parse_mem_max(const char *v) {
    if (!v) return -1;
    if (strcmp(v, "max") == 0) return -2; /* unlimited sentinel */
    char *end = NULL;
    long x = strtol(v, &end, 10);
    if (end == v || *end != '\0') return -1;
    return x;
}

int main(void) {
    cg_kv_t kv;
    assert(parse_cg_kv("memory.max=1048576", &kv) == 0);
    assert(strcmp(kv.key, "memory.max") == 0);
    assert(parse_mem_max(kv.value) == 1048576);
    assert(parse_mem_max("max") == -2);
    assert(parse_cg_kv("nope", &kv) != 0);
    puts("09-01 OK");
    return 0;
}

/*
 * Lab 09-02 — namespace type map
 *
 * WHY: Engineers must know which namespace isolates what (pid, net, mnt, uts,
 * ipc, user, cgroup). macOS has no Linux namespaces — teach the map anyway.
 *
 * WORKED EXAMPLE: lookup by name → isolation description token.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    const char *name;
    const char *isolates;
} ns_entry_t;

static const ns_entry_t NS_TABLE[] = {
    {"pid", "processes"},
    {"net", "network"},
    {"mnt", "mounts"},
    {"uts", "hostname"},
    {"ipc", "sysv_ipc"},
    {"user", "uids"},
    {"cgroup", "cgroup_root"},
    {NULL, NULL},
};

const char *ns_isolates(const char *name) {
    if (!name) return NULL;
    for (const ns_entry_t *e = NS_TABLE; e->name; e++) {
        if (strcmp(e->name, name) == 0) return e->isolates;
    }
    return NULL;
}

int ns_known_count(void) {
    int n = 0;
    for (const ns_entry_t *e = NS_TABLE; e->name; e++) n++;
    return n;
}

int main(void) {
    assert(strcmp(ns_isolates("pid"), "processes") == 0);
    assert(strcmp(ns_isolates("net"), "network") == 0);
    assert(ns_isolates("nope") == NULL);
    assert(ns_known_count() == 7);
    puts("09-02 OK");
    return 0;
}

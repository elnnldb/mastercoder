/*
 * Lab 08-01 — Parse fake strace line
 *
 * WHY: Parse a synthetic syscall log line (not live attach).
 *
 * WORKED EXAMPLE: Extract name and return value.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct { char name[32]; long ret; int err; } scall_t;

int parse_scall(const char *line, scall_t *o) {
    /* forms: open("x",0) = 3  OR  open("x",0) = -1 ENOENT */
    char name[32];
    long ret;
    char err[32];
    int n = sscanf(line, "%31[^(](%*[^)]) = %ld %31s", name, &ret, err);
    if (n >= 2) {
        strncpy(o->name, name, sizeof o->name - 1);
        o->name[sizeof o->name - 1] = '\0';
        o->ret = ret;
        o->err = (n == 3);
        return 0;
    }
    n = sscanf(line, "%31[^(](%*[^)]) = %ld", name, &ret);
    if (n == 2) {
        strncpy(o->name, name, sizeof o->name - 1);
        o->name[sizeof o->name - 1] = '\0';
        o->ret = ret;
        o->err = 0;
        return 0;
    }
    return -1;
}

int main(void) {
    scall_t s;
    assert(parse_scall("open(\"f\",0) = 3", &s) == 0);
    assert(strcmp(s.name, "open") == 0 && s.ret == 3 && !s.err);
    assert(parse_scall("open(\"f\",0) = -1 ENOENT", &s) == 0);
    assert(s.ret == -1 && s.err);
    puts("08-01 OK");
    return 0;
}

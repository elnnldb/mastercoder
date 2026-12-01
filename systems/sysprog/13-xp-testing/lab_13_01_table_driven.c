/*
 * Lab 13-01 — table-driven status codes
 *
 * WHY: Syscall wrappers return many errno paths. Table-driven tests keep
 * contracts honest and make new cases cheap to add.
 *
 * WORKED EXAMPLE: map wait-status-like codes to strings.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef enum {
    SP_OK = 0,
    SP_EAGAIN = 1,
    SP_EINTR = 2,
    SP_EPIPE = 3,
    SP_UNKNOWN = 99
} sp_err_t;

const char *sp_err_str(sp_err_t e) {
    switch (e) {
    case SP_OK: return "ok";
    case SP_EAGAIN: return "eagain";
    case SP_EINTR: return "eintr";
    case SP_EPIPE: return "epipe";
    default: return "unknown";
    }
}

int main(void) {
    struct { sp_err_t e; const char *s; } table[] = {
        {SP_OK, "ok"},
        {SP_EAGAIN, "eagain"},
        {SP_EINTR, "eintr"},
        {SP_EPIPE, "epipe"},
        {SP_UNKNOWN, "unknown"},
        {(sp_err_t)123, "unknown"},
    };
    for (size_t i = 0; i < sizeof table / sizeof table[0]; i++) {
        assert(strcmp(sp_err_str(table[i].e), table[i].s) == 0);
    }
    puts("13-01 OK");
    return 0;
}

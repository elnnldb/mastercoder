/*
 * Lab 13-01 — Error codes & context
 *
 * WHY: Callers need distinguishable failures — a single -1 erases root cause at the boundary.
 *
 * WORKED EXAMPLE: parse_u32 returns Err enum; messages via err_str.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <ctype.h>
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef enum {
    ERR_OK = 0,
    ERR_EMPTY,
    ERR_RANGE,
    ERR_FORMAT
} Err;

const char *err_str(Err e) {
    switch (e) {
    case ERR_OK:
        return "ok";
    case ERR_EMPTY:
        return "empty";
    case ERR_RANGE:
        return "range";
    case ERR_FORMAT:
        return "format";
    }
    return "unknown";
}

Err parse_u32(const char *s, unsigned long *out) {
    if (!s || !*s) {
        return ERR_EMPTY;
    }
    for (const char *p = s; *p; p++) {
        if (!isdigit((unsigned char)*p)) {
            return ERR_FORMAT;
        }
    }
    errno = 0;
    char *end = NULL;
    unsigned long v = strtoul(s, &end, 10);
    if (errno == ERANGE) {
        return ERR_RANGE;
    }
    if (end == s || *end != '\0') {
        return ERR_FORMAT;
    }
    *out = v;
    return ERR_OK;
}

int main(void) {
    unsigned long v = 0;
    assert(parse_u32("42", &v) == ERR_OK && v == 42);
    assert(parse_u32("", &v) == ERR_EMPTY);
    assert(parse_u32("12x", &v) == ERR_FORMAT);
    assert(strcmp(err_str(ERR_RANGE), "range") == 0);

    puts("13-01 OK");
    return 0;
}

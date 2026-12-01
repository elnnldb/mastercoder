/*
 * Lab 03-02 — Tagged unions
 *
 * WHY: Sum types (Ok/Err, Int/Str) need a discriminant — forgetting to check the tag is a classic bug.
 *
 * WORKED EXAMPLE: Value holds int or string pointer; match helpers.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef enum { VAL_INT, VAL_STR } ValKind;

typedef struct {
    ValKind kind;
    union {
        int i;
        const char *s;
    } as;
} Value;

Value val_int(int i) {
    return (Value){.kind = VAL_INT, .as.i = i};
}

Value val_str(const char *s) {
    return (Value){.kind = VAL_STR, .as.s = s};
}

/* Return 1 if both same kind and equal payload. */
int val_eq(Value a, Value b) {
    if (a.kind != b.kind) {
        return 0;
    }
    if (a.kind == VAL_INT) {
        return a.as.i == b.as.i;
    }
    return strcmp(a.as.s, b.as.s) == 0;
}

/* Format into buf; return bytes written excluding NUL, or -1 on overflow/bad kind. */
int val_format(Value v, char *buf, size_t cap) {
    int n;
    if (v.kind == VAL_INT) {
        n = snprintf(buf, cap, "%d", v.as.i);
    } else if (v.kind == VAL_STR) {
        n = snprintf(buf, cap, "%s", v.as.s);
    } else {
        return -1;
    }
    if (n < 0 || (size_t)n >= cap) {
        return -1;
    }
    return n;
}

int main(void) {
    assert(val_eq(val_int(7), val_int(7)));
    assert(!val_eq(val_int(7), val_str("7")));
    assert(val_eq(val_str("hi"), val_str("hi")));

    char buf[32];
    assert(val_format(val_int(42), buf, sizeof buf) == 2);
    assert(strcmp(buf, "42") == 0);
    assert(val_format(val_str("ok"), buf, sizeof buf) == 2);

    puts("03-02 OK");
    return 0;
}

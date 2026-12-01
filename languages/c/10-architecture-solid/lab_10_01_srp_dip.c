/*
 * Lab 10-01 — SRP + DIP with opaque ports
 *
 * WHY: Domain logic should not hard-code I/O — inject ports so tests stay pure and modules stay swappable.
 *
 * WORKED EXAMPLE: Greeter uses Writer port; test writer captures output.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    int (*write)(void *ctx, const char *s);
    void *ctx;
} Writer;

typedef struct {
    char buf[128];
    size_t len;
} MemWriter;

static int mem_write(void *ctx, const char *s) {
    MemWriter *m = ctx;
    size_t n = strlen(s);
    if (m->len + n >= sizeof m->buf) {
        return -1;
    }
    memcpy(m->buf + m->len, s, n);
    m->len += n;
    m->buf[m->len] = '\0';
    return 0;
}

/* Domain: only depends on Writer — not on stdio. */
int greet(Writer *w, const char *name) {
    char line[96];
    snprintf(line, sizeof line, "hello, %s", name);
    return w->write(w->ctx, line);
}

int main(void) {
    MemWriter mw = {.buf = {0}, .len = 0};
    Writer w = {.write = mem_write, .ctx = &mw};
    assert(greet(&w, "Ada") == 0);
    assert(strcmp(mw.buf, "hello, Ada") == 0);

    puts("10-01 OK");
    return 0;
}

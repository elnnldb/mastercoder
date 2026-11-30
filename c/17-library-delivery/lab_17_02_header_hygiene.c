/*
 * Lab 17-02 — Header hygiene / ABI surface
 *
 * WHY: Only export what callers need — static helpers and private structs stay in the .c.
 *
 * WORKED EXAMPLE: public create/destroy; private hash not callable from outside TU (simulated).
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* === public header surface (simulated) === */
typedef struct McBuf McBuf;
McBuf *mcbuf_create(void);
int mcbuf_append(McBuf *b, const char *s);
const char *mcbuf_cstr(const McBuf *b);
void mcbuf_destroy(McBuf *b);

/* === private implementation === */
struct McBuf {
    char *data;
    size_t len;
    size_t cap;
};

static int grow(McBuf *b, size_t need) {
    if (need <= b->cap) {
        return 0;
    }
    size_t ncap = b->cap ? b->cap * 2 : 16;
    while (ncap < need) {
        ncap *= 2;
    }
    char *nd = realloc(b->data, ncap);
    if (!nd) {
        return -1;
    }
    b->data = nd;
    b->cap = ncap;
    return 0;
}

/* Private: not declared in the public header. */
static unsigned simple_hash(const char *s) {
    unsigned h = 2166136261u;
    while (*s) {
        h ^= (unsigned char)(*s++);
        h *= 16777619u;
    }
    return h;
}

McBuf *mcbuf_create(void) {
    McBuf *b = calloc(1, sizeof *b);
    return b;
}

int mcbuf_append(McBuf *b, const char *s) {
    size_t n = strlen(s);
    if (grow(b, b->len + n + 1) != 0) {
        return -1;
    }
    memcpy(b->data + b->len, s, n + 1);
    b->len += n;
    return 0;
}

const char *mcbuf_cstr(const McBuf *b) {
    return b->data ? b->data : "";
}

void mcbuf_destroy(McBuf *b) {
    if (!b) {
        return;
    }
    free(b->data);
    free(b);
}

int main(void) {
    McBuf *b = mcbuf_create();
    assert(b);
    assert(mcbuf_append(b, "ab") == 0);
    assert(mcbuf_append(b, "cd") == 0);
    assert(strcmp(mcbuf_cstr(b), "abcd") == 0);
    assert(simple_hash("abcd") != 0);
    mcbuf_destroy(b);

    puts("17-02 OK");
    return 0;
}

/*
 * Lab 12-01 — Parse a synthetic otool -tv line
 * Example: "0000000000000000\tmov\tx0, #0x2a"
 */
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    char addr[32];
    char mnem[16];
    char rest[64];
} dump_line_t;

int parse_otool_tv(const char *line, dump_line_t *o) {
    if (!line || !o) return -1;
    o->addr[0] = o->mnem[0] = o->rest[0] = 0;
    const char *tab = strchr(line, '\t');
    if (!tab) return -1;
    size_t alen = (size_t)(tab - line);
    if (alen >= sizeof o->addr) return -1;
    memcpy(o->addr, line, alen);
    o->addr[alen] = 0;
    const char *p = tab + 1;
    const char *tab2 = strchr(p, '\t');
    if (!tab2) {
        snprintf(o->mnem, sizeof o->mnem, "%s", p);
        return 0;
    }
    size_t mlen = (size_t)(tab2 - p);
    if (mlen >= sizeof o->mnem) return -1;
    memcpy(o->mnem, p, mlen);
    o->mnem[mlen] = 0;
    snprintf(o->rest, sizeof o->rest, "%s", tab2 + 1);
    return 0;
}

int main(void) {
    dump_line_t d;
    assert(parse_otool_tv("0000000000000000\tmov\tx0, #0x2a", &d) == 0);
    assert(strcmp(d.addr, "0000000000000000") == 0);
    assert(strcmp(d.mnem, "mov") == 0);
    assert(strcmp(d.rest, "x0, #0x2a") == 0);
    assert(parse_otool_tv("no-tabs-here", &d) != 0);
    puts("12-01 OK");
    return 0;
}

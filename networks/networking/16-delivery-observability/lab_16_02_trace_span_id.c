/*
 * Lab 16-02 — Trace/span id sketch
 *
 * WHY: Observability correlates packets with span IDs in logs.
 *
 * WORKED EXAMPLE: Format hex span and parse back.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

void span_hex(uint64_t id, char out[17]) {
    static const char *h = "0123456789abcdef";
    for (int i = 15; i >= 0; i--) {
        out[i] = h[id & 0xF];
        id >>= 4;
    }
    out[16] = '\0';
}

int span_parse(const char *s, uint64_t *out) {
    uint64_t v = 0;
    for (int i = 0; i < 16; i++) {
        char c = s[i];
        unsigned d;
        if (c >= '0' && c <= '9') d = (unsigned)(c - '0');
        else if (c >= 'a' && c <= 'f') d = (unsigned)(c - 'a' + 10);
        else return -1;
        v = (v << 4) | d;
    }
    *out = v;
    return 0;
}

int main(void) {
    char buf[17];
    span_hex(0xdeadbeefcafebabeull, buf);
    assert(strcmp(buf, "deadbeefcafebabe") == 0);
    uint64_t v = 0;
    assert(span_parse(buf, &v) == 0 && v == 0xdeadbeefcafebabeull);
    puts("16-02 OK");
    return 0;
}

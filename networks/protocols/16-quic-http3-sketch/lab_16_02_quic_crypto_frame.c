/*
 * Lab 16-02 — CRYPTO frame tag sketch
 * WHY: Handshake bytes are framed, not raw TLS records on the wire alone.
 * WORKED EXAMPLE: type=0x06 offset len payload.
 * HARD MODE: Wipe; reject oversize CRYPTO.
 */
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    unsigned char type;
    unsigned long offset;
    unsigned long len;
} crypto_hdr_t;

static int parse_crypto(const unsigned char *buf, unsigned n, crypto_hdr_t *out) {
    if (n < 3) return 0;
    if (buf[0] != 0x06) return 0;
    out->type = buf[0];
    out->offset = buf[1];
    out->len = buf[2];
    if (3 + out->len > n) return 0;
    return 1;
}

int main(void) {
    unsigned char ok[] = {0x06, 0x00, 0x03, 'a', 'b', 'c'};
    crypto_hdr_t h;
    assert(parse_crypto(ok, sizeof ok, &h));
    assert(h.len == 3);
    unsigned char bad[] = {0x06, 0x00, 0x05, 'a'};
    assert(!parse_crypto(bad, sizeof bad, &h));
    puts("16-02 OK");
    return 0;
}

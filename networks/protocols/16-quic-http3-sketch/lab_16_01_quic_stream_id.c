/*
 * Lab 16-01 — QUIC stream ID type bits
 * WHY: Wrong initiator/dir assumptions break HTTP/3 stream allocation.
 * WORKED EXAMPLE: id=0 client-bidi; id=3 server-uni.
 * HARD MODE: Wipe; classify push streams.
 */
#include <assert.h>
#include <stdio.h>

typedef struct {
    int client_initiated;
    int unidirectional;
} stream_type_t;

static stream_type_t classify(unsigned long id) {
    stream_type_t t;
    t.client_initiated = ((id & 1UL) == 0UL);
    t.unidirectional = ((id & 2UL) != 0UL);
    return t;
}

int main(void) {
    stream_type_t a = classify(0);
    assert(a.client_initiated && !a.unidirectional);
    stream_type_t b = classify(3);
    assert(!b.client_initiated && b.unidirectional);
    puts("16-01 OK");
    return 0;
}

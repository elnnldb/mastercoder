/*
 * Lab 08-01 — gRPC length-prefaced message
 *
 * WHY: gRPC over HTTP/2: 1 byte compressed-flag + 4 byte BE length + message.
 *
 * WORKED EXAMPLE: uncompressed, length=3, payload "abc".
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    int compressed;
    uint32_t length;
    const uint8_t *msg;
} grpc_msg_t;

static int parse_grpc(const uint8_t *p, size_t n, grpc_msg_t *o) {
    if (n < 5) return -1;
    o->compressed = p[0] != 0;
    o->length = ((uint32_t)p[1] << 24) | ((uint32_t)p[2] << 16) |
                ((uint32_t)p[3] << 8) | p[4];
    if (n < 5 + o->length) return -1;
    o->msg = p + 5;
    return 0;
}

int main(void) {
    uint8_t buf[8] = {0, 0, 0, 0, 3, 'a', 'b', 'c'};
    grpc_msg_t m;
    assert(parse_grpc(buf, 8, &m) == 0);
    assert(!m.compressed && m.length == 3);
    assert(memcmp(m.msg, "abc", 3) == 0);
    assert(parse_grpc(buf, 7, &m) < 0);
    puts("08-01 OK");
    return 0;
}

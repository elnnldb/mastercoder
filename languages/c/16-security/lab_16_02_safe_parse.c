/*
 * Lab 16-02 — Safe untrusted parse
 *
 * WHY: Length-prefixed frames from the network must enforce max size before allocating or copying.
 *
 * WORKED EXAMPLE: parse_frame rejects truncated and oversize.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define FRAME_MAX 64

typedef struct {
    const unsigned char *payload;
    size_t len;
} FrameView;

typedef enum { PARSE_OK, PARSE_TRUNC, PARSE_OVERSIZE } ParseErr;

/* Frame: [u32be length][payload bytes]. View into input — no alloc. */
ParseErr parse_frame(const unsigned char *buf, size_t buflen, FrameView *out) {
    if (buflen < 4) {
        return PARSE_TRUNC;
    }
    uint32_t len = ((uint32_t)buf[0] << 24) | ((uint32_t)buf[1] << 16) |
                   ((uint32_t)buf[2] << 8) | (uint32_t)buf[3];
    if (len > FRAME_MAX) {
        return PARSE_OVERSIZE;
    }
    if (buflen < 4u + len) {
        return PARSE_TRUNC;
    }
    out->payload = buf + 4;
    out->len = len;
    return PARSE_OK;
}

int main(void) {
    unsigned char ok[] = {0, 0, 0, 3, 'a', 'b', 'c'};
    FrameView fv;
    assert(parse_frame(ok, sizeof ok, &fv) == PARSE_OK);
    assert(fv.len == 3 && fv.payload[0] == 'a');

    unsigned char trunc[] = {0, 0, 0, 5, 'x'};
    assert(parse_frame(trunc, sizeof trunc, &fv) == PARSE_TRUNC);

    unsigned char big[] = {0, 0, 1, 0}; /* length 256 > FRAME_MAX */
    assert(parse_frame(big, sizeof big, &fv) == PARSE_OVERSIZE);

    puts("16-02 OK");
    return 0;
}

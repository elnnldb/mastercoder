/*
 * Lab 14-01 — partial TS assemble
 *
 * WHY: Media pipeline literacy without requiring the ffmpeg binary for core labs.
 * WORKED EXAMPLE: Host-testable bitstream/container sketch in portable C11.
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 * OPTIONAL: If `ffprobe` is installed, compare probe fields with lab_16 summaries.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>

typedef struct { uint8_t buf[188]; size_t filled; } ts_acc_t;
int ts_feed(ts_acc_t *a, const uint8_t *p, size_t n) {
    size_t need = 188 - a->filled;
    size_t take = n < need ? n : need;
    memcpy(a->buf + a->filled, p, take);
    a->filled += take;
    return a->filled == 188 ? 1 : 0;
}
int main(void) {
    ts_acc_t a; memset(&a, 0, sizeof a);
    uint8_t chunk[100]; memset(chunk, 0x47, sizeof chunk);
    assert(ts_feed(&a, chunk, 100) == 0);
    assert(ts_feed(&a, chunk, 88) == 1);
    assert(a.filled == 188);
    puts("14-01 OK");
    return 0;
}

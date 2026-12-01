/*
 * Lab 05-01 — AVCC extradata sketch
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

/* Minimal AVCC: configurationVersion=1, then profile/compat/level, lengthSizeMinusOne. */
typedef struct { uint8_t profile; uint8_t level; uint8_t nal_length_size; } avcc_t;
int parse_avcc_head(const uint8_t *p, size_t n, avcc_t *o) {
    if (n < 5 || p[0] != 1) return -1;
    o->profile = p[1];
    o->level = p[3];
    o->nal_length_size = (uint8_t)((p[4] & 0x03) + 1);
    return 0;
}
int main(void) {
    uint8_t avcc[] = {0x01, 0x42, 0x00, 0x1e, 0xff}; /* lengthSizeMinusOne=3 → 4 */
    avcc_t a;
    assert(parse_avcc_head(avcc, sizeof avcc, &a) == 0);
    assert(a.profile == 0x42 && a.level == 0x1e && a.nal_length_size == 4);
    puts("05-01 OK");
    return 0;
}

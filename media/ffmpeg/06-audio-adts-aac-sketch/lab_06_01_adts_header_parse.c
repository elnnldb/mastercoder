/*
 * Lab 06-01 — ADTS header parse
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

/* ADTS fixed header bits: sync 0xFFF, profile, sampling_freq_index, channel_config. */
typedef struct { int profile; int sfi; int channels; } adts_t;
int parse_adts(const uint8_t *p, size_t n, adts_t *o) {
    if (n < 7) return -1;
    if (p[0] != 0xff || (p[1] & 0xf0) != 0xf0) return -1;
    o->profile = (p[2] >> 6) & 0x03;
    o->sfi = (p[2] >> 2) & 0x0f;
    o->channels = ((p[2] & 0x01) << 2) | ((p[3] >> 6) & 0x03);
    return 0;
}
int main(void) {
    /* sync, MPEG-4, AAC-LC (1), 44.1kHz (4), stereo (2) — constructed bits */
    uint8_t h[7] = {0xff, 0xf1, 0x50, 0x80, 0x00, 0x1f, 0xfc};
    adts_t a;
    assert(parse_adts(h, sizeof h, &a) == 0);
    assert(a.profile == 1); /* AAC-LC */
    assert(a.sfi == 4);     /* 44100 */
    assert(a.channels == 2);
    puts("06-01 OK");
    return 0;
}

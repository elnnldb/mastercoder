/*
 * Lab 01-02 — codec id table lookup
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

typedef enum { CODEC_UNKNOWN=0, CODEC_H264, CODEC_H265, CODEC_AAC, CODEC_OPUS } codec_id_t;
codec_id_t codec_from_name(const char *n) {
    if (!n) return CODEC_UNKNOWN;
    if (strcmp(n, "h264")==0 || strcmp(n, "avc1")==0) return CODEC_H264;
    if (strcmp(n, "h265")==0 || strcmp(n, "hev1")==0 || strcmp(n, "hvc1")==0) return CODEC_H265;
    if (strcmp(n, "aac")==0 || strcmp(n, "mp4a")==0) return CODEC_AAC;
    if (strcmp(n, "opus")==0) return CODEC_OPUS;
    return CODEC_UNKNOWN;
}
int main(void) {
    assert(codec_from_name("avc1") == CODEC_H264);
    assert(codec_from_name("hev1") == CODEC_H265);
    assert(codec_from_name("mp4a") == CODEC_AAC);
    assert(codec_from_name("nope") == CODEC_UNKNOWN);
    puts("01-02 OK");
    return 0;
}

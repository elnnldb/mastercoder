/*
 * Lab 08-01 — BSF name map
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

typedef enum { BSF_NONE=0, BSF_H264_MP4TOANNEXB, BSF_HEVC_MP4TOANNEXB, BSF_AAC_ADTSTOASC } bsf_t;
bsf_t bsf_from_name(const char *n) {
    if (!n) return BSF_NONE;
    if (strcmp(n, "h264_mp4toannexb")==0) return BSF_H264_MP4TOANNEXB;
    if (strcmp(n, "hevc_mp4toannexb")==0) return BSF_HEVC_MP4TOANNEXB;
    if (strcmp(n, "aac_adtstoasc")==0) return BSF_AAC_ADTSTOASC;
    return BSF_NONE;
}
int main(void) {
    assert(bsf_from_name("h264_mp4toannexb") == BSF_H264_MP4TOANNEXB);
    assert(bsf_from_name("aac_adtstoasc") == BSF_AAC_ADTSTOASC);
    assert(bsf_from_name("nope") == BSF_NONE);
    puts("08-01 OK");
    return 0;
}

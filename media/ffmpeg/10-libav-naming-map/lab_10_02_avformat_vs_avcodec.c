/*
 * Lab 10-02 — format vs codec roles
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

typedef enum { LAYER_FORMAT, LAYER_CODEC, LAYER_UNKNOWN } layer_t;
layer_t classify_symbol(const char *sym) {
    if (!sym) return LAYER_UNKNOWN;
    if (strncmp(sym, "avformat_", 9)==0 || strncmp(sym, "AVFormat", 8)==0) return LAYER_FORMAT;
    if (strncmp(sym, "avcodec_", 8)==0 || strncmp(sym, "AVCodec", 7)==0) return LAYER_CODEC;
    return LAYER_UNKNOWN;
}
int main(void) {
    assert(classify_symbol("avformat_open_input") == LAYER_FORMAT);
    assert(classify_symbol("avcodec_send_packet") == LAYER_CODEC);
    assert(classify_symbol("printf") == LAYER_UNKNOWN);
    puts("10-02 OK");
    return 0;
}

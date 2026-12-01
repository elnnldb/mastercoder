/*
 * Lab 00-01 — demux vs decode roles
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

typedef enum { ROLE_DEMUX = 1, ROLE_DECODE = 2, ROLE_ENCODE = 4, ROLE_MUX = 8 } role_t;
int stage_roles(const char *stage) {
    if (!stage) return -1;
    if (strcmp(stage, "demux") == 0) return ROLE_DEMUX;
    if (strcmp(stage, "decode") == 0) return ROLE_DECODE;
    if (strcmp(stage, "encode") == 0) return ROLE_ENCODE;
    if (strcmp(stage, "mux") == 0) return ROLE_MUX;
    return -1;
}
int main(void) {
    assert(stage_roles("demux") == ROLE_DEMUX);
    assert(stage_roles("decode") == ROLE_DECODE);
    assert(stage_roles("encode") == ROLE_ENCODE);
    assert(stage_roles("mux") == ROLE_MUX);
    assert(stage_roles("bogus") < 0);
    puts("00-01 OK");
    return 0;
}

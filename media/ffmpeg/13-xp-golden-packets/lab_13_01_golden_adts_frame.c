/*
 * Lab 13-01 — golden ADTS frame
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

/* Golden: known ADTS sync + length field. */
int adts_ok(const uint8_t *p, size_t n) {
    if (n < 7) return 0;
    return p[0]==0xff && (p[1]&0xf0)==0xf0;
}
int main(void) {
    uint8_t g[] = {0xff,0xf1,0x50,0x80,0x00,0x1f,0xfc};
    assert(adts_ok(g, sizeof g));
    g[0]=0x00; assert(!adts_ok(g, sizeof g));
    puts("13-01 OK");
    return 0;
}

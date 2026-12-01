/*
 * Lab 06-02 — AAC frame length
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

int adts_frame_length(const uint8_t *p, size_t n) {
    if (n < 7) return -1;
    if (p[0] != 0xff || (p[1] & 0xf0) != 0xf0) return -1;
    int len = ((p[3] & 0x03) << 11) | (p[4] << 3) | ((p[5] >> 5) & 0x07);
    if (len < 7) return -1;
    return len;
}
int main(void) {
    uint8_t h[7] = {0xff, 0xf1, 0x50, 0x80, 0x01, 0xbf, 0xfc}; /* length = 13 sketch */
    int L = adts_frame_length(h, sizeof h);
    assert(L == 13);
    assert(adts_frame_length(h, 3) < 0);
    puts("06-02 OK");
    return 0;
}

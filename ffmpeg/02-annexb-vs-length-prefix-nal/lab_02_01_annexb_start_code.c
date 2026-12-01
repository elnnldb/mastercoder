/*
 * Lab 02-01 — Annex-B start codes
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

/* Find Annex-B start code (00 00 01 or 00 00 00 01). Returns offset or -1. */
int find_start_code(const uint8_t *p, size_t n, size_t *sc_len) {
    for (size_t i = 0; i + 3 < n; i++) {
        if (p[i]==0 && p[i+1]==0 && p[i+2]==1) { if (sc_len) *sc_len=3; return (int)i; }
        if (i+4 < n && p[i]==0 && p[i+1]==0 && p[i+2]==0 && p[i+3]==1) {
            if (sc_len) *sc_len=4; return (int)i;
        }
    }
    return -1;
}
int main(void) {
    uint8_t a[] = {0x00,0x00,0x00,0x01,0x67,0x42};
    size_t sl=0;
    assert(find_start_code(a, sizeof a, &sl) == 0 && sl == 4);
    uint8_t b[] = {0xff,0x00,0x00,0x01,0x65};
    assert(find_start_code(b, sizeof b, &sl) == 1 && sl == 3);
    assert(find_start_code(a, 2, &sl) < 0);
    puts("02-01 OK");
    return 0;
}

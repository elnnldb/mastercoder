/*
 * Lab 13-02 — mutate NAL length reject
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

int accept_len_nal(const uint8_t *p, size_t n) {
    if (n < 4) return 0;
    uint32_t L = ((uint32_t)p[0]<<24)|((uint32_t)p[1]<<16)|((uint32_t)p[2]<<8)|p[3];
    return 4 + L == n;
}
int main(void) {
    uint8_t ok[] = {0,0,0,2, 0x65,0x00};
    assert(accept_len_nal(ok, sizeof ok));
    uint8_t mut[] = {0,0,0,99, 0x65,0x00}; /* length lie */
    assert(!accept_len_nal(mut, sizeof mut));
    puts("13-02 OK");
    return 0;
}

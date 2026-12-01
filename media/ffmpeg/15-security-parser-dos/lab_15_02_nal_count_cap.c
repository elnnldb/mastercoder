/*
 * Lab 15-02 — NAL count cap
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

#define MAX_NALS 64
int accept_nal_count(int count) {
    return count >= 0 && count <= MAX_NALS;
}
int main(void) {
    assert(accept_nal_count(1));
    assert(accept_nal_count(MAX_NALS));
    assert(!accept_nal_count(MAX_NALS + 1));
    assert(!accept_nal_count(-1));
    puts("15-02 OK");
    return 0;
}

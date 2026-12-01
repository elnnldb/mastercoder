/*
 * Lab 15-01 — box size DoS cap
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

#define MAX_BOX (16u * 1024u * 1024u)
int accept_box_size(uint32_t size) {
    if (size < 8) return 0;
    if (size > MAX_BOX) return 0;
    return 1;
}
int main(void) {
    assert(accept_box_size(24));
    assert(!accept_box_size(7));
    assert(!accept_box_size(MAX_BOX + 1));
    puts("15-01 OK");
    return 0;
}

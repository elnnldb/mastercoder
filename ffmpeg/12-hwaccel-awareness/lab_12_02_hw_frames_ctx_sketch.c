/*
 * Lab 12-02 — hw frames ctx sketch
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

typedef struct { int width; int height; const char *pix_fmt; int pool_size; } hw_frames_t;
int validate_hw_frames(const hw_frames_t *h) {
    if (!h || !h->pix_fmt) return -1;
    if (h->width <= 0 || h->height <= 0 || h->pool_size <= 0) return -1;
    return 0;
}
int main(void) {
    hw_frames_t ok = {1920, 1080, "nv12", 20};
    assert(validate_hw_frames(&ok) == 0);
    hw_frames_t bad = {0, 1080, "nv12", 1};
    assert(validate_hw_frames(&bad) < 0);
    puts("12-02 OK");
    return 0;
}
